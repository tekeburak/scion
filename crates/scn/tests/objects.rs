//! A working copy cloned with `--objects` sends every object request there
//! and only control requests to the server's own address.

use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use scion_server::TokenKey;
use scion_store::{Grant, MemoryStore, MetadataStore, Role, SERVER_GRANTS};
use tokio::net::TcpListener;
use tonic::body::Body;
use tonic::codegen::http::Request;
use tonic::transport::server::TcpIncoming;

fn key() -> TokenKey {
    TokenKey::from_hex(&"5c".repeat(32)).unwrap()
}

/// `(listener, gRPC method)` of every request seen.
type Seen = Arc<Mutex<Vec<(&'static str, String)>>>;

/// One server's services on two listeners, each recording what it is sent.
/// Returns the control and the object address.
async fn serve(seen: &Seen) -> (String, String) {
    let store = Arc::new(MemoryStore::new());
    let admin = Grant {
        principal: "sp:test".into(),
        path_prefix: String::new(),
        role: Role::Admin,
    };
    store.put_grant(SERVER_GRANTS, &admin).await.unwrap();
    let routes = scion_server::routes(store.clone(), store, key(), None)
        .await
        .unwrap();
    let mut addrs = Vec::new();
    for name in ["control", "objects"] {
        let seen = seen.clone();
        let record = tower::ServiceBuilder::new().map_request(move |req: Request<Body>| {
            seen.lock()
                .unwrap()
                .push((name, req.uri().path().to_owned()));
            req
        });
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        addrs.push(format!("http://{}", listener.local_addr().unwrap()));
        tokio::spawn(
            tonic::transport::Server::builder()
                .layer(record)
                .add_routes(routes.clone())
                .serve_with_incoming(TcpIncoming::from(listener)),
        );
    }
    (addrs.remove(0), addrs.remove(0))
}

/// Run `scn args` in `dir`; panics unless it succeeds. Returns stdout.
fn scn(dir: &Path, args: &[&str]) -> String {
    let token = key()
        .issue(
            "sp:test",
            std::time::SystemTime::now() + Duration::from_secs(3600),
        )
        .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_scn"))
        .current_dir(dir)
        .env("SCN_TOKEN", token)
        .env("SCN_AUTHOR", "Ada <ada@example.com>")
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "scn {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clone_commit_and_land_with_objects_on_their_own_address() {
    let seen = Seen::default();
    let (server, objects) = serve(&seen).await;
    let dir = tempfile::tempdir().unwrap();
    scn(dir.path(), &["init", &server, "mono"]);
    scn(
        dir.path(),
        &["clone", &server, "mono", "wc", "--objects", &objects],
    );
    let wc = dir.path().join("wc");
    let config = std::fs::read_to_string(wc.join(".scn/config")).unwrap();
    assert!(config.contains(&objects), "{config}");

    std::fs::create_dir_all(wc.join("src")).unwrap();
    std::fs::write(wc.join("src/lib.rs"), b"pub fn one() -> u8 {\n    1\n}\n").unwrap();
    scn(&wc, &["add", "."]);
    scn(&wc, &["commit", "-m", "one"]);
    assert!(scn(&wc, &["land"]).starts_with("landed "));
    // A second clone reads the landed blob back through the object address.
    scn(
        dir.path(),
        &["clone", &server, "mono", "again", "--objects", &objects],
    );
    assert_eq!(
        std::fs::read(dir.path().join("again/src/lib.rs")).unwrap(),
        b"pub fn one() -> u8 {\n    1\n}\n"
    );

    let seen = seen.lock().unwrap();
    let object_rpc = |m: &String| m.starts_with("/scion.v1.ObjectService/");
    let on = |listener: &str| {
        seen.iter()
            .filter(|(l, _)| *l == listener)
            .map(|(_, m)| m)
            .collect::<Vec<_>>()
    };
    let (control, objects) = (on("control"), on("objects"));
    assert!(
        !control.iter().any(|m| object_rpc(m)),
        "object RPCs on the control address: {control:?}"
    );
    assert!(
        objects.iter().all(|m| object_rpc(m)),
        "control RPCs on the object address: {objects:?}"
    );
    assert!(
        objects
            .iter()
            .any(|m| m.ends_with("/PutBlobs") || m.ends_with("/PutBlob")),
        "{objects:?}"
    );
    assert!(
        objects.iter().any(|m| m.ends_with("/GetObjects")),
        "{objects:?}"
    );
}
