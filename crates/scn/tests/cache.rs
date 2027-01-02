//! `scn` through a `scion-cache` in front of the server: the same
//! changesets as going direct, and an unreachable server is `UNAVAILABLE`
//! naming it.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use scion_proto::v1::GetTreeRequest;
use scion_proto::v1::object_service_client::ObjectServiceClient;
use scion_server::TokenKey;
use scion_store::{Grant, MemoryStore, MetadataStore, Role, SERVER_GRANTS};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

fn key() -> TokenKey {
    TokenKey::from_hex(&"5c".repeat(32)).unwrap()
}

/// A server on its own runtime, so that stopping it (sending on the
/// returned channel) also closes every connection it accepted.
fn start_server() -> (String, oneshot::Sender<()>, std::thread::JoinHandle<()>) {
    let (addr_tx, addr_rx) = std::sync::mpsc::channel();
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let thread = std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async move {
            let store = Arc::new(MemoryStore::new());
            let admin = Grant {
                principal: "sp:test".into(),
                path_prefix: String::new(),
                role: Role::Admin,
            };
            store.put_grant(SERVER_GRANTS, &admin).await.unwrap();
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            addr_tx
                .send(format!("http://{}", listener.local_addr().unwrap()))
                .unwrap();
            tokio::select! {
                r = scion_server::serve(listener, store.clone(), store, key(), None) => r.unwrap(),
                _ = stop_rx => {}
            }
        });
        // Dropping the runtime cancels the connection tasks too.
        drop(rt);
    });
    (addr_rx.recv().unwrap(), stop_tx, thread)
}

async fn start_cache(upstream: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = format!("http://{}", listener.local_addr().unwrap());
    let cache = scion_cache::Cache::new(upstream).unwrap();
    tokio::spawn(scion_cache::serve(listener, cache));
    addr
}

fn token() -> String {
    key()
        .issue(
            "sp:test",
            std::time::SystemTime::now() + Duration::from_secs(3600),
        )
        .unwrap()
}

/// Run `scn args` in `dir`; panics unless it succeeds. Returns stdout.
fn scn(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_scn"))
        .current_dir(dir)
        .env("SCN_TOKEN", token())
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
async fn clone_commit_and_land_through_the_cache() {
    let (server, stop, thread) = start_server();
    let cache = start_cache(&server).await;
    let dir = tempfile::tempdir().unwrap();
    scn(dir.path(), &["init", &server, "mono"]);

    // Two changesets landed through the cache: one adds, one edits.
    scn(
        dir.path(),
        &["clone", &server, "mono", "wc", "--objects", &cache],
    );
    let wc = dir.path().join("wc");
    std::fs::create_dir_all(wc.join("src")).unwrap();
    std::fs::write(wc.join("src/lib.rs"), b"pub fn one() -> u8 {\n    1\n}\n").unwrap();
    std::fs::write(wc.join("README"), b"mono\n").unwrap();
    scn(&wc, &["add", "."]);
    scn(&wc, &["commit", "-m", "one"]);
    assert!(scn(&wc, &["land"]).starts_with("landed "));
    std::fs::write(wc.join("src/lib.rs"), b"pub fn two() -> u8 {\n    2\n}\n").unwrap();
    scn(&wc, &["add", "."]);
    scn(&wc, &["commit", "-m", "two"]);
    assert!(scn(&wc, &["land"]).starts_with("landed "));

    // A clone through the cache and one straight from the server see the
    // same history and the same files.
    scn(
        dir.path(),
        &["clone", &server, "mono", "cached", "--objects", &cache],
    );
    scn(dir.path(), &["clone", &server, "mono", "direct"]);
    let (cached, direct) = (dir.path().join("cached"), dir.path().join("direct"));
    let log = scn(&direct, &["log"]);
    assert_eq!(scn(&cached, &["log"]), log);
    assert_eq!(scn(&wc, &["log"]), log);
    for file in ["src/lib.rs", "README"] {
        assert_eq!(
            std::fs::read(cached.join(file)).unwrap(),
            std::fs::read(direct.join(file)).unwrap(),
            "{file}"
        );
    }
    assert_eq!(
        std::fs::read(cached.join("src/lib.rs")).unwrap(),
        b"pub fn two() -> u8 {\n    2\n}\n"
    );

    // The server's refusals pass through unchanged.
    let mut client = ObjectServiceClient::connect(cache.clone()).await.unwrap();
    let anonymous = client
        .get_tree(GetTreeRequest {
            id: vec![0; 32],
            repo: "mono".into(),
        })
        .await
        .unwrap_err();
    assert_eq!(
        anonymous.code(),
        tonic::Code::Unauthenticated,
        "{anonymous}"
    );

    // With the server stopped, the cache names it.
    stop.send(()).unwrap();
    thread.join().unwrap();
    let mut req = tonic::Request::new(GetTreeRequest {
        id: vec![0; 32],
        repo: "mono".into(),
    });
    req.metadata_mut().insert(
        "authorization",
        format!("Bearer {}", token()).parse().unwrap(),
    );
    let down = client.get_tree(req).await.unwrap_err();
    assert_eq!(down.code(), tonic::Code::Unavailable, "{down}");
    assert!(down.message().contains(&server), "{down}");
}
