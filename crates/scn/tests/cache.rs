//! `scn` through a `scion-cache` in front of the server: the same
//! changesets as going direct, a warm cache fetches no object upstream but
//! still asks the server who may read, a restarted cache serves from its
//! disk, and an unreachable server is `UNAVAILABLE` naming it. A node's
//! `scion-daemon` in front of the cache gives the same, and with the cache
//! down it names the cache and sends nothing to the server. A daemon
//! seeded from a manifest serves a clone with nothing fetched past it.

use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use scion_proto::v1::object_service_client::ObjectServiceClient;
use scion_proto::v1::{GetObjectsRequest, GetTreeRequest};
use scion_server::TokenKey;
use scion_store::{Grant, MemoryStore, MetadataStore, Role, SERVER_GRANTS};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tonic::body::Body;
use tonic::codegen::http::Request;
use tonic::transport::server::TcpIncoming;

/// The gRPC method of every request the server was sent.
type Seen = Arc<Mutex<Vec<String>>>;

fn key() -> TokenKey {
    TokenKey::from_hex(&"5c".repeat(32)).unwrap()
}

/// A server on its own runtime, so that stopping it (sending on the
/// returned channel) also closes every connection it accepted.
fn start_server(seen: &Seen) -> (String, oneshot::Sender<()>, std::thread::JoinHandle<()>) {
    let seen = seen.clone();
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
            let routes = scion_server::routes(store.clone(), store, key(), None)
                .await
                .unwrap();
            let record = tower::ServiceBuilder::new().map_request(move |req: Request<Body>| {
                seen.lock().unwrap().push(req.uri().path().to_owned());
                req
            });
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            addr_tx
                .send(format!("http://{}", listener.local_addr().unwrap()))
                .unwrap();
            let serve = tonic::transport::Server::builder()
                .layer(record)
                .add_routes(routes)
                .serve_with_incoming(TcpIncoming::from(listener));
            tokio::select! {
                r = serve => r.unwrap(),
                _ = stop_rx => {}
            }
        });
        // Dropping the runtime cancels the connection tasks too.
        drop(rt);
    });
    (addr_rx.recv().unwrap(), stop_tx, thread)
}

async fn start_cache(upstream: &str) -> String {
    start_cache_in(upstream, None).await
}

async fn start_cache_in(upstream: &str, dir: Option<&Path>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = format!("http://{}", listener.local_addr().unwrap());
    let cache = scion_cache::Cache::new(upstream, dir).unwrap();
    tokio::spawn(scion_cache::serve(listener, cache));
    addr
}

fn token() -> String {
    token_for("sp:test")
}

fn token_for(principal: &str) -> String {
    key()
        .issue(
            principal,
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
    let (server, stop, thread) = start_server(&Seen::default());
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_warm_cache_fetches_no_object_upstream() {
    let seen = Seen::default();
    let (server, _stop, _thread) = start_server(&seen);
    let cache = start_cache(&server).await;
    let dir = tempfile::tempdir().unwrap();
    scn(dir.path(), &["init", &server, "mono"]);
    scn(dir.path(), &["clone", &server, "mono", "wc"]);
    let wc = dir.path().join("wc");
    for d in ["a", "a/b", "a/b/c", "d"] {
        std::fs::create_dir_all(wc.join(d)).unwrap();
        for f in 0..3 {
            std::fs::write(wc.join(format!("{d}/f{f}")), format!("{d} {f}\n")).unwrap();
        }
    }
    scn(&wc, &["add", "."]);
    scn(&wc, &["commit", "-m", "tree"]);
    assert!(scn(&wc, &["land"]).starts_with("landed "));

    scn(
        dir.path(),
        &["clone", &server, "mono", "cold", "--objects", &cache],
    );
    seen.lock().unwrap().clear();
    scn(
        dir.path(),
        &["clone", &server, "mono", "warm", "--objects", &cache],
    );
    let upstream: Vec<String> = seen
        .lock()
        .unwrap()
        .iter()
        .filter(|m| m.starts_with("/scion.v1.ObjectService/"))
        .cloned()
        .collect();
    assert!(
        upstream.iter().any(|m| m.ends_with("/HasBlobs")),
        "no access check: {upstream:?}"
    );
    assert!(
        upstream.iter().all(|m| m.ends_with("/HasBlobs")),
        "object fetches past a warm cache: {upstream:?}"
    );
    for d in ["a", "a/b/c", "d"] {
        assert_eq!(
            std::fs::read(dir.path().join(format!("warm/{d}/f2"))).unwrap(),
            format!("{d} 2\n").into_bytes()
        );
    }

    // A principal with no grant is refused though every object is cached.
    let root = scion_client::Remote::with_token(&server, &token())
        .await
        .unwrap()
        .get_ref("mono", "main")
        .await
        .unwrap()
        .root_tree;
    let mut client = ObjectServiceClient::connect(cache).await.unwrap();
    let stranger = format!("Bearer {}", token_for("sp:stranger"));
    let mut req = tonic::Request::new(GetTreeRequest {
        id: root.as_bytes().to_vec(),
        repo: "mono".into(),
    });
    req.metadata_mut()
        .insert("authorization", stranger.parse().unwrap());
    let refused = client.get_tree(req).await.unwrap_err();
    assert_eq!(refused.code(), tonic::Code::PermissionDenied, "{refused}");
    let mut req = tonic::Request::new(GetObjectsRequest {
        repo: "mono".into(),
        subtrees: vec![root.as_bytes().to_vec()],
        ..GetObjectsRequest::default()
    });
    req.metadata_mut()
        .insert("authorization", stranger.parse().unwrap());
    let refused = client.get_objects(req).await.err().unwrap();
    assert_eq!(refused.code(), tonic::Code::PermissionDenied, "{refused}");
}

/// The object RPCs in `seen` other than the access checks.
fn object_fetches(seen: &Seen) -> Vec<String> {
    seen.lock()
        .unwrap()
        .iter()
        .filter(|m| m.starts_with("/scion.v1.ObjectService/") && !m.ends_with("/HasBlobs"))
        .cloned()
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restarted_cache_serves_from_disk_and_refetches_a_bad_file() {
    let seen = Seen::default();
    let (server, _stop, _thread) = start_server(&seen);
    let dir = tempfile::tempdir().unwrap();
    let disk = dir.path().join("cache");
    scn(dir.path(), &["init", &server, "mono"]);
    scn(dir.path(), &["clone", &server, "mono", "wc"]);
    let wc = dir.path().join("wc");
    for d in ["a", "a/b", "d"] {
        std::fs::create_dir_all(wc.join(d)).unwrap();
        for f in 0..3 {
            std::fs::write(wc.join(format!("{d}/f{f}")), format!("{d} {f}\n")).unwrap();
        }
    }
    scn(&wc, &["add", "."]);
    scn(&wc, &["commit", "-m", "tree"]);
    assert!(scn(&wc, &["land"]).starts_with("landed "));

    let first = start_cache_in(&server, Some(&disk)).await;
    scn(
        dir.path(),
        &["clone", &server, "mono", "cold", "--objects", &first],
    );

    // A new cache on the same directory starts with empty memory: every
    // object comes from disk.
    let restarted = start_cache_in(&server, Some(&disk)).await;
    seen.lock().unwrap().clear();
    scn(
        dir.path(),
        &["clone", &server, "mono", "warm", "--objects", &restarted],
    );
    let fetched = object_fetches(&seen);
    assert!(
        fetched.is_empty(),
        "object fetches past the disk: {fetched:?}"
    );
    assert_eq!(
        std::fs::read(dir.path().join("warm/a/b/f1")).unwrap(),
        b"a/b 1\n"
    );

    // A file that is not what its name says is fetched again, not served,
    // and replaced on disk.
    let bad = disk
        .join("blobs")
        .join(scion_types::BlobId::hash(b"d 2\n").to_hex());
    std::fs::write(&bad, b"d 9\n").unwrap();
    let again = start_cache_in(&server, Some(&disk)).await;
    seen.lock().unwrap().clear();
    scn(
        dir.path(),
        &["clone", &server, "mono", "fixed", "--objects", &again],
    );
    let fetched = object_fetches(&seen);
    assert_eq!(fetched.len(), 1, "{fetched:?}");
    assert_eq!(
        std::fs::read(dir.path().join("fixed/d/f2")).unwrap(),
        b"d 2\n"
    );
    assert_eq!(std::fs::read(&bad).unwrap(), b"d 2\n");
}

/// A cache on its own runtime, so that stopping it (sending on the
/// returned channel) also closes every connection it accepted.
fn start_cache_thread(
    upstream: &str,
) -> (String, oneshot::Sender<()>, std::thread::JoinHandle<()>) {
    let upstream = upstream.to_owned();
    let (addr_tx, addr_rx) = std::sync::mpsc::channel();
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let thread = std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async move {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            addr_tx
                .send(format!("http://{}", listener.local_addr().unwrap()))
                .unwrap();
            let cache = scion_cache::Cache::new(&upstream, None).unwrap();
            tokio::select! {
                r = scion_cache::serve(listener, cache) => r.unwrap(),
                _ = stop_rx => {}
            }
        });
        drop(rt);
    });
    (addr_rx.recv().unwrap(), stop_tx, thread)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clone_and_land_through_daemon_cache_and_server() {
    let seen = Seen::default();
    let (server, _stop, _thread) = start_server(&seen);
    let (cache, stop_cache, cache_thread) = start_cache_thread(&server);
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("daemon.sock");
    let daemon = scion_daemon::new(&cache).unwrap();
    tokio::spawn(scion_daemon::serve(
        scion_daemon::bind(&socket).unwrap(),
        daemon,
    ));
    let objects = format!("unix:{}", socket.display());
    scn(dir.path(), &["init", &server, "mono"]);

    scn(
        dir.path(),
        &["clone", &server, "mono", "wc", "--objects", &objects],
    );
    let wc = dir.path().join("wc");
    std::fs::create_dir_all(wc.join("src")).unwrap();
    std::fs::write(wc.join("src/lib.rs"), b"pub fn one() -> u8 {\n    1\n}\n").unwrap();
    scn(&wc, &["add", "."]);
    scn(&wc, &["commit", "-m", "one"]);
    assert!(scn(&wc, &["land"]).starts_with("landed "));

    scn(
        dir.path(),
        &["clone", &server, "mono", "node", "--objects", &objects],
    );
    scn(dir.path(), &["clone", &server, "mono", "direct"]);
    let (node, direct) = (dir.path().join("node"), dir.path().join("direct"));
    assert_eq!(scn(&node, &["log"]), scn(&direct, &["log"]));
    assert_eq!(
        std::fs::read(node.join("src/lib.rs")).unwrap(),
        b"pub fn one() -> u8 {\n    1\n}\n"
    );

    // With the cache stopped the daemon names it, and never turns to the
    // server instead.
    stop_cache.send(()).unwrap();
    cache_thread.join().unwrap();
    seen.lock().unwrap().clear();
    let out = Command::new(env!("CARGO_BIN_EXE_scn"))
        .current_dir(dir.path())
        .env("SCN_TOKEN", token())
        .args(["clone", &server, "mono", "down", "--objects", &objects])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains(&format!("upstream {cache} is unavailable")),
        "{stderr}"
    );
    let reached: Vec<String> = seen
        .lock()
        .unwrap()
        .iter()
        .filter(|m| m.starts_with("/scion.v1.ObjectService/"))
        .cloned()
        .collect();
    assert!(
        reached.is_empty(),
        "object requests reached the server: {reached:?}"
    );
}

/// A cache whose every incoming request's gRPC method is pushed to `seen`.
async fn start_recorded_cache(upstream: &str, seen: &Seen) -> String {
    let seen = seen.clone();
    let record = tower::ServiceBuilder::new().map_request(move |req: Request<Body>| {
        seen.lock().unwrap().push(req.uri().path().to_owned());
        req
    });
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = format!("http://{}", listener.local_addr().unwrap());
    let cache = scion_cache::Cache::new(upstream, None).unwrap();
    tokio::spawn(
        tonic::transport::Server::builder()
            .layer(record)
            .add_service(scion_cache::service(cache))
            .serve_with_incoming(TcpIncoming::from(listener)),
    );
    addr
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_seeded_daemon_serves_a_clone_with_nothing_fetched_past_it() {
    let (server, _stop, _thread) = start_server(&Seen::default());
    let at_cache = Seen::default();
    let cache = start_recorded_cache(&server, &at_cache).await;
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("daemon.sock");
    tokio::spawn(scion_daemon::serve(
        scion_daemon::bind(&socket).unwrap(),
        scion_daemon::new(&cache).unwrap(),
    ));
    let objects = format!("unix:{}", socket.display());

    // A 2,330-file slice: 47 directories of 50 files minus 20.
    scn(dir.path(), &["init", &server, "mono"]);
    scn(dir.path(), &["clone", &server, "mono", "wc"]);
    let wc = dir.path().join("wc");
    for i in 0..2330 {
        let d = wc.join(format!("d{:02}", i / 50));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(format!("f{i}")), format!("file {i}\n")).unwrap();
    }
    scn(&wc, &["add", "."]);
    scn(&wc, &["commit", "-m", "slice"]);
    assert!(scn(&wc, &["land"]).starts_with("landed "));

    // The ids the manifest lists, read straight from the server.
    let mut direct = scion_client::Remote::with_token(&server, &token())
        .await
        .unwrap();
    let main = direct.get_ref("mono", "main").await.unwrap().target;
    let manifest = direct.get_manifest("mono", main).await.unwrap();
    assert_eq!(manifest.blobs.len(), 2330);
    let ids = manifest.trees.len() + manifest.blobs.len();

    at_cache.lock().unwrap().clear();
    let mut node = scion_client::Remote::with_token_planes(&server, Some(&objects), &token())
        .await
        .unwrap();
    let (seeded, n) = scion_daemon::seed(&mut node, "mono", "main").await.unwrap();
    assert_eq!((seeded, n), (main, ids));
    // One manifest, then one fetch per batch of MAX_IDS ids.
    let mut fetched = object_fetches(&at_cache);
    fetched.sort();
    let mut want = vec!["/scion.v1.ObjectService/GetManifest".to_owned()];
    want.extend(std::iter::repeat_n(
        "/scion.v1.ObjectService/GetObjects".to_owned(),
        ids.div_ceil(scion_proto::MAX_IDS),
    ));
    assert_eq!(fetched, want);

    // A clone on the seeded node fetches nothing past the daemon.
    at_cache.lock().unwrap().clear();
    scn(
        dir.path(),
        &["clone", &server, "mono", "node", "--objects", &objects],
    );
    let fetched = object_fetches(&at_cache);
    assert!(fetched.is_empty(), "fetched past the daemon: {fetched:?}");
    assert_eq!(
        std::fs::read(dir.path().join("node/d46/f2329")).unwrap(),
        b"file 2329\n"
    );
}
