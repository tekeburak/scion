//! End to end on the compose stack: `scn` against `scion-server` backed by a
//! real Postgres and a real S3-compatible object store.
//!
//! Requires `--features integration` and the services from
//! `deploy/docker-compose.yml` (bucket created). Override the defaults with
//! `SCION_TEST_DATABASE_URL` and `SCION_TEST_S3_{ENDPOINT,BUCKET,ACCESS_KEY,SECRET_KEY}`.
//! The repository is created with `scn init` and seeded through a working
//! copy, with no git repository involved; two clones then land alternately
//! with `scn update` between, and a `release/1` fix is merged and landed.
//! The snapshot manifest of `main` is read twice and written to S3 once,
//! and a principal without a grant is refused it.
//! Last, the admin grants a second principal a directory with `scn access`,
//! that principal lands under it, and a revoke makes its next land fail.
//! A second test opens every page of the web interface on a repository
//! seeded the same way, then lands from a change request's page a request
//! the land worker rejected, and creates a repository and grants a role in
//! it from the pages.
//! Each run uses its own repository name, so runs never see each other's
//! refs or changesets even though they share the database and bucket.

#![cfg(feature = "integration")]

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use object_store::aws::AmazonS3Builder;
use scion_proto::v1::GetManifestRequest;
use scion_proto::v1::object_service_client::ObjectServiceClient;
use scion_store::{ObjectStorage, PostgresStore};
use scion_types::{BlobId, ChangesetId, Decode, Manifest};
use tokio::net::TcpListener;

/// The key the test server signs tokens with.
fn key() -> scion_server::TokenKey {
    scion_server::TokenKey::from_hex(&"5c".repeat(32)).unwrap()
}

/// A token of [`key`], valid for an hour.
fn token() -> String {
    token_of("sp:test")
}

/// A token of [`key`] for `principal`, valid for an hour.
fn token_of(principal: &str) -> String {
    let hour = std::time::Duration::from_secs(3600);
    scion_server::token(&key(), principal, hour, std::time::SystemTime::now()).unwrap()
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}

/// `scion-server` on the compose stack, holding no repository of its own,
/// with its web interface. Returns the gRPC and the web address.
async fn serve() -> (String, String) {
    let meta = PostgresStore::connect(&env_or(
        "SCION_TEST_DATABASE_URL",
        "postgres://scion:scion@localhost:5432/scion",
    ))
    .await
    .expect("connect to postgres");
    meta.migrate().await.unwrap();
    // `sp:test`, the principal of [`token`], creates the repositories.
    let admin = scion_store::Grant {
        principal: "sp:test".into(),
        path_prefix: String::new(),
        role: scion_store::Role::Admin,
    };
    scion_store::MetadataStore::put_grant(&meta, scion_store::SERVER_GRANTS, &admin)
        .await
        .unwrap();
    let (meta, objects) = (Arc::new(meta), Arc::new(ObjectStorage::new(Arc::new(s3()))));

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let web = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let web_addr = web.local_addr().unwrap();
    tokio::spawn(scion_server::serve_with_web(
        listener,
        web,
        meta,
        objects,
        key(),
        None,
    ));
    (format!("http://{addr}"), format!("http://{web_addr}"))
}

/// The compose stack's bucket.
fn s3() -> object_store::aws::AmazonS3 {
    AmazonS3Builder::new()
        .with_endpoint(env_or("SCION_TEST_S3_ENDPOINT", "http://localhost:9000"))
        .with_bucket_name(env_or("SCION_TEST_S3_BUCKET", "scion-objects"))
        .with_access_key_id(env_or("SCION_TEST_S3_ACCESS_KEY", "scion"))
        .with_secret_access_key(env_or("SCION_TEST_S3_SECRET_KEY", "scionscion"))
        .with_region("us-east-1")
        .with_allow_http(true)
        .build()
        .expect("valid S3 configuration")
}

/// `GetManifest` of `changeset` as `principal`.
async fn get_manifest(
    server: &str,
    repo: &str,
    changeset: ChangesetId,
    principal: &str,
) -> Result<Vec<u8>, tonic::Status> {
    let mut client = ObjectServiceClient::connect(server.to_owned())
        .await
        .unwrap();
    let mut request = tonic::Request::new(GetManifestRequest {
        repo: repo.to_owned(),
        changeset: changeset.as_bytes().to_vec(),
    });
    let bearer = format!("Bearer {}", token_of(principal)).parse().unwrap();
    request.metadata_mut().insert("authorization", bearer);
    Ok(client.get_manifest(request).await?.into_inner().manifest)
}

/// `main`'s manifest, `head`, read twice: built and written to S3 on the
/// first request only, and the same both times; refused without a grant.
async fn read_a_manifest(server: &str, repo: &str, head: ChangesetId) {
    let first = get_manifest(server, repo, head, "sp:test").await.unwrap();
    let second = get_manifest(server, repo, head, "sp:test").await.unwrap();
    assert_eq!(first, second);
    let manifest = Manifest::decode(&first).unwrap();
    assert_eq!(manifest.changeset, head);
    assert!(manifest.blobs.contains(&BlobId::hash(b"pub fn api() {}\n")));
    let prefix = object_store::path::Path::from(format!("snapshots/{repo}"));
    let written = object_store::ObjectStore::list_with_delimiter(&s3(), Some(&prefix))
        .await
        .unwrap()
        .objects;
    assert_eq!(written.len(), 1, "{written:?}");
    let denied = get_manifest(server, repo, head, "sp:e2e-stranger")
        .await
        .unwrap_err();
    assert_eq!(denied.code(), tonic::Code::PermissionDenied);
}

/// Run `scn args` in `dir`; panics unless it succeeds. Returns stdout.
fn scn(dir: &Path, args: &[&str]) -> String {
    scn_as("sp:test", dir, args)
}

/// [`scn`] as `principal`.
fn scn_as(principal: &str, dir: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_scn"))
        .env("SCN_TOKEN", token_of(principal))
        .current_dir(dir)
        .env("SCN_AUTHOR", "E2E <e2e@example.com>")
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

/// The id in `committed <id>`.
fn committed(out: &str) -> ChangesetId {
    out.trim()
        .strip_prefix("committed ")
        .expect(out)
        .parse()
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn init_clone_commit_land_on_postgres_and_s3() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let repo = format!("e2e-{}-{nanos}", std::process::id());
    let (server, _) = serve().await;
    let dir = tempfile::tempdir().unwrap();

    // A new repository, seeded through a working copy: no git involved.
    let out = scn(dir.path(), &["init", &server, &repo]);
    assert!(
        out.starts_with(&format!("created {repo} on {server}")),
        "{out}"
    );
    let out = scn(dir.path(), &["clone", &server, &repo, "seed"]);
    assert!(out.ends_with("(0 files)\n"), "{out}");
    let seed = dir.path().join("seed");
    for (path, content) in [
        ("README", &b"one\ntwo\n"[..]),
        ("srv/api/main.rs", b"fn main() {}\n"),
        ("srv/web/index.html", b"<html></html>\n"),
    ] {
        std::fs::create_dir_all(seed.join(path).parent().unwrap()).unwrap();
        std::fs::write(seed.join(path), content).unwrap();
    }
    scn(&seed, &["add", "."]);
    let root = committed(&scn(&seed, &["commit", "-m", "seed"]));
    assert!(scn(&seed, &["land"]).starts_with(&format!("landed {root} on main")));

    // A misspelled name reaches no repository, and a second `init` is refused.
    let typo = format!("{repo}x");
    for args in [
        &["clone", &server, &typo, "typo"][..],
        &["init", &server, &repo],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_scn"))
            .env("SCN_TOKEN", token())
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap();
        assert!(!out.status.success(), "scn {args:?} succeeded");
    }

    // Sparse clone: only srv/api and README are fetched.
    let out = scn(
        dir.path(),
        &[
            "clone", &server, &repo, "a", "--sparse", "srv/api", "--sparse", "README",
        ],
    );
    assert!(out.contains(&format!("at {root}")), "{out}");
    let a = dir.path().join("a");
    assert!(!a.join("srv/web").exists());

    // Edit, add, commit, land.
    std::fs::write(a.join("README"), b"one\ntwo\nthree\n").unwrap();
    std::fs::write(a.join("srv/api/lib.rs"), b"pub fn api() {}\n").unwrap();
    scn(&a, &["add", "srv/api/lib.rs"]);
    let head = committed(&scn(&a, &["commit", "-m", "grow the api"]));
    assert_eq!(scn(&a, &["status"]), "");
    assert!(scn(&a, &["land"]).starts_with(&format!("landed {head} on main")));

    // History and blame come from the server's derived data.
    let log = scn(&a, &["log", "-r", "main"]);
    let (first, second) = (
        log.find(&head.to_hex()).expect("head in log"),
        log.find(&root.to_hex()).expect("root in log"),
    );
    assert!(first < second, "{log}");
    assert_eq!(
        scn(&a, &["blame", "README"]),
        format!(
            "{0} one\n{0} two\n{1} three\n",
            &root.to_hex()[..12],
            &head.to_hex()[..12]
        )
    );
    let diff = scn(&a, &["diff", &root.to_hex(), "main"]);
    assert!(
        diff.contains("+three\n") && diff.contains("+++ b/srv/api/lib.rs\n"),
        "{diff}"
    );

    // A fresh full clone sees the landed tree, read back from S3.
    scn(dir.path(), &["clone", &server, &repo, "b"]);
    let b = dir.path().join("b");
    assert_eq!(
        std::fs::read(b.join("README")).unwrap(),
        b"one\ntwo\nthree\n"
    );
    assert_eq!(
        std::fs::read(b.join("srv/api/lib.rs")).unwrap(),
        b"pub fn api() {}\n"
    );
    assert!(b.join("srv/web/index.html").is_file());
    read_a_manifest(&server, &repo, head).await;

    two_clones_land_at_once(&a, &b);
    merge_a_release_fix(&server, &repo, &a, &b).await;
    share_a_directory(&server, &repo, dir.path(), &b);
}

/// The admin working in `b` grants `sp:e2e-dev` `writer` on `srv/web`; that
/// principal clones, lands a change there, and after a revoke cannot land
/// the change it committed before it.
fn share_a_directory(server: &str, repo: &str, dir: &Path, b: &Path) {
    let dev = "sp:e2e-dev";
    let out = scn(b, &["access", "grant", dev, "writer", "--path", "srv/web"]);
    assert_eq!(out, format!("granted {dev} writer on {repo}:srv/web/\n"));
    scn(b, &["access", "grant", dev, "reader"]);
    let list = scn(b, &["access", "list"]);
    assert!(
        list.contains(&format!("{dev} writer on {repo}:srv/web/\n")),
        "{list}"
    );

    scn_as(dev, dir, &["clone", server, repo, "dev"]);
    let wc = dir.join("dev");
    let me = scn_as(dev, &wc, &["whoami"]);
    assert!(
        me.ends_with(&format!("\nreader on {repo}\nwriter on {repo}:srv/web/\n")),
        "{me}"
    );
    std::fs::write(wc.join("srv/web/about.html"), b"<p>about</p>\n").unwrap();
    scn_as(dev, &wc, &["add", "srv/web"]);
    scn_as(dev, &wc, &["commit", "-m", "about page"]);
    assert!(scn_as(dev, &wc, &["land"]).starts_with("landed "));

    std::fs::write(wc.join("srv/web/contact.html"), b"<p>contact</p>\n").unwrap();
    scn_as(dev, &wc, &["add", "srv/web"]);
    scn_as(dev, &wc, &["commit", "-m", "contact page"]);
    scn(b, &["access", "revoke", dev, "--path", "srv/web"]);
    let out = Command::new(env!("CARGO_BIN_EXE_scn"))
        .env("SCN_TOKEN", token_of(dev))
        .current_dir(&wc)
        .arg("land")
        .output()
        .unwrap();
    assert!(!out.status.success(), "land after revoke succeeded");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains(&format!("{dev} is not a writer of")), "{err}");
}

/// `b` commits a fix that becomes `release/1`; `a` merges it into its own
/// change and lands the merge, and blame on `main` attributes the fix's
/// line to the release changeset.
async fn merge_a_release_fix(server: &str, repo: &str, a: &Path, b: &Path) {
    scn(b, &["update"]);
    let mut readme = std::fs::read(b.join("README")).unwrap();
    readme.extend_from_slice(b"fixed\n");
    std::fs::write(b.join("README"), &readme).unwrap();
    let fix = committed(&scn(b, &["commit", "-m", "fix"]));
    scion_client::Remote::with_token(server, &token())
        .await
        .unwrap()
        .create_ref(repo, "release/1", fix)
        .await
        .unwrap();

    std::fs::write(a.join("srv/api/merged.rs"), b"// a\n").unwrap();
    scn(a, &["add", "srv/api/merged.rs"]);
    scn(a, &["commit", "-m", "a before the merge"]);
    let out = scn(a, &["merge", "release/1"]);
    assert!(out.starts_with("merged release/1 into "), "{out}");
    assert_eq!(std::fs::read(a.join("README")).unwrap(), readme);
    assert!(scn(a, &["land"]).starts_with("landed "));

    let blame = scn(a, &["blame", "README", "-r", "main"]);
    assert!(
        blame.ends_with(&format!("{} fixed\n", &fix.to_hex()[..12])),
        "{blame}"
    );
}

/// Two clones commit non-overlapping edits and land at the same time,
/// with no `update` in between: the server rebases whichever comes second.
/// `a` is sparse, so `b`'s files at the root never reach it.
fn two_clones_land_at_once(a: &Path, b: &Path) {
    for round in 0..2 {
        std::fs::write(a.join(format!("srv/api/a{round}.rs")), b"// a\n").unwrap();
        scn(a, &["add", "srv/api"]);
        scn(a, &["commit", "-m", &format!("a {round}")]);
        std::fs::write(b.join(format!("b{round}.txt")), b"b\n").unwrap();
        scn(b, &["add", "."]);
        scn(b, &["commit", "-m", &format!("b {round}")]);

        let (la, lb) = std::thread::scope(|t| {
            let la = t.spawn(|| scn(a, &["land"]));
            let lb = scn(b, &["land"]);
            (la.join().unwrap(), lb)
        });
        assert!(
            la.starts_with("landed ") && lb.starts_with("landed "),
            "{la}{lb}"
        );
        assert!(!a.join(format!("b{round}.txt")).exists());
    }
    let log = scn(b, &["log", "-r", "main", "-n", "1000"]);
    assert!(!log.contains("Parents:"), "main stays linear: {log}");
    for msg in ["a 0", "b 0", "a 1", "b 1"] {
        assert!(log.contains(&format!("    {msg}\n")), "{msg} landed: {log}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn web_pages_on_postgres_and_s3() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let repo = format!("web-{}-{nanos}", std::process::id());
    let (server, web) = serve().await;
    let dir = tempfile::tempdir().unwrap();
    scn(dir.path(), &["init", &server, &repo]);
    scn(dir.path(), &["clone", &server, &repo, "wc"]);
    let wc = dir.path().join("wc");
    std::fs::create_dir_all(wc.join("src")).unwrap();
    std::fs::write(wc.join("README.md"), b"# Web demo\n\nServed from S3.\n").unwrap();
    std::fs::write(wc.join("src/lib.rs"), b"pub fn one() -> u8 {\n    1\n}\n").unwrap();
    scn(&wc, &["add", "."]);
    let root = committed(&scn(&wc, &["commit", "-m", "Seed the web demo"]));
    assert!(scn(&wc, &["land"]).starts_with("landed "));
    std::fs::write(wc.join("src/lib.rs"), b"pub fn one() -> u8 {\n    2\n}\n").unwrap();
    let head = committed(&scn(&wc, &["commit", "-m", "Fix one"]));
    assert!(scn(&wc, &["land"]).starts_with("landed "));

    let (root, head) = (root.to_hex(), head.to_hex());
    let r = &repo;
    let pages = [
        ("/".to_owned(), vec![repo.as_str()]),
        (
            format!("/{r}"),
            vec!["<h1>Web demo</h1>", "Served from S3.", ">src/<"],
        ),
        (format!("/{r}/tree?path=src"), vec![">lib.rs<"]),
        (
            format!("/{r}/tree?path=src%2Flib.rs"),
            vec!["pub fn one() -&gt; u8 {"],
        ),
        (
            format!("/{r}/log"),
            vec!["Fix one", "Seed the web demo", &head[..12]],
        ),
        (
            format!("/{r}/log?path=src%2Flib.rs"),
            vec!["Fix one", "Seed the web demo"],
        ),
        (
            format!("/{r}/blame?path=src%2Flib.rs"),
            vec![&root[..12], &head[..12]],
        ),
        (
            format!("/{r}/changeset/{head}"),
            vec!["Fix one", "src/lib.rs", "-    1", "+    2", &root],
        ),
        (format!("/{r}/requests"), vec!["landed", "sp:test"]),
    ];
    let client = reqwest::Client::new();
    let get = async |path: &str| {
        let response = client
            .get(format!("{web}{path}"))
            .bearer_auth(token())
            .send()
            .await
            .unwrap();
        let status = response.status().as_u16();
        let page = response.text().await.unwrap();
        assert_eq!(status, 200, "{path}: {page}");
        page
    };
    for (path, wants) in pages {
        let page = get(&path).await;
        for want in wants {
            assert!(page.contains(want), "{path} lacks {want:?}: {page}");
        }
    }
    // Request ids are server-wide; the newest, listed first, landed `head`.
    let list = get(&format!("/{r}/requests")).await;
    let newest = format!("/{r}/requests/");
    let id: String = list[list.find(&newest).expect("a request link") + newest.len()..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let page = get(&format!("/{r}/requests/{id}")).await;
    assert!(page.contains("landed") && page.contains(&head), "{page}");
    let response = client.get(format!("{web}/{r}")).send().await.unwrap();
    assert_eq!(response.status().as_u16(), 401);

    session_and_public(&web, r, &id, &wc).await;
    land_from_the_page(&server, &web, r, dir.path()).await;
    create_and_grant_from_the_page(&server, &web, &format!("{r}-new"), dir.path()).await;
}

/// The admin's signed-in browser creates repository `r` and makes
/// `sp:e2e-page` a writer of it from its settings page; that principal
/// then clones it and lands a change with `scn`.
async fn create_and_grant_from_the_page(server: &str, web: &str, r: &str, dir: &Path) {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let session = format!("scion_session={}", token());
    let form = async |path: &str, body: String| {
        let response = client
            .post(format!("{web}{path}"))
            .header("cookie", &session)
            .header("origin", web)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await
            .unwrap();
        let status = response.status().as_u16();
        let to = response.headers()["location"].to_str().unwrap().to_owned();
        (status, to)
    };
    let (status, to) = form("/", format!("repo={r}")).await;
    assert_eq!((status, to.as_str()), (303, format!("/{r}").as_str()));
    let page = "sp:e2e-page";
    let (status, to) = form(
        &format!("/{r}/settings/grant"),
        format!("principal={}&role=writer", page.replace(':', "%3A")),
    )
    .await;
    assert_eq!((status, to), (303, format!("/{r}/settings")));
    let settings = client
        .get(format!("{web}/{r}/settings"))
        .header("cookie", &session)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        settings.contains(page) && settings.contains("writer"),
        "{settings}"
    );

    scn_as(page, dir, &["clone", server, r, "page"]);
    let wc = dir.join("page");
    std::fs::write(wc.join("hello.txt"), b"hello\n").unwrap();
    scn_as(page, &wc, &["add", "hello.txt"]);
    scn_as(page, &wc, &["commit", "-m", "Hello from the page's grant"]);
    assert!(scn_as(page, &wc, &["land"]).starts_with("landed "));
}

/// `sp:e2e-docs` commits a change to `src/` and loses its grant there
/// before landing it, so the land worker rejects the request; the admin's
/// signed-in browser lands it from the request's page, and `main` moves to
/// it.
async fn land_from_the_page(server: &str, web: &str, r: &str, dir: &Path) {
    let docs = "sp:e2e-docs";
    let wc = dir.join("wc");
    scn(&wc, &["access", "grant", docs, "reader"]);
    scn(&wc, &["access", "grant", docs, "writer", "--path", "docs"]);
    scn(&wc, &["access", "grant", docs, "writer", "--path", "src"]);
    scn_as(docs, dir, &["clone", server, r, "docs"]);
    let mine = dir.join("docs");
    std::fs::write(mine.join("src/lib.rs"), b"pub fn one() -> u8 {\n    3\n}\n").unwrap();
    scn_as(docs, &mine, &["add", "src"]);
    let head = committed(&scn_as(docs, &mine, &["commit", "-m", "Three from docs"]));
    scn(&wc, &["access", "revoke", docs, "--path", "src"]);
    let out = scn_as(docs, &mine, &["land", "--no-wait"]);
    let id: u64 = out
        .strip_prefix("submitted request ")
        .and_then(|rest| rest.split(' ').next())
        .expect(&out)
        .parse()
        .unwrap();
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let finished = client
        .get(format!(
            "{web}/api/v1/repos/{r}/change-requests/{id}?wait=true"
        ))
        .bearer_auth(token_of(docs))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(finished.contains(r#""status":"rejected""#), "{finished}");

    let session = format!("scion_session={}", token());
    let page = client
        .get(format!("{web}/{r}/requests/{id}"))
        .header("cookie", &session)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let land = format!("/{r}/requests/{id}/land");
    assert!(page.contains(&format!("action=\"{land}\"")), "{page}");
    let response = client
        .post(format!("{web}{land}"))
        .header("cookie", &session)
        .header("origin", web)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 303);
    let to = response.headers()["location"].to_str().unwrap().to_owned();
    let page = client
        .get(format!("{web}{to}"))
        .header("cookie", &session)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        page.contains("landed") && page.contains("sp:test"),
        "{page}"
    );
    let log = client
        .get(format!("{web}/{r}/log"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let newest = log.find("Three from docs").expect(&log);
    assert!(newest < log.find("Fix one").unwrap(), "{log}");
    scn(&wc, &["update"]);
    assert_eq!(
        std::fs::read(wc.join("src/lib.rs")).unwrap(),
        b"pub fn one() -> u8 {\n    3\n}\n",
        "main moved to {head}"
    );
}

/// A signed-in browser's session lists the change requests of the private
/// repository `r`, the newest being `id`; once `anyone` reads `r`, so does a
/// visitor without one.
async fn session_and_public(web: &str, r: &str, id: &str, wc: &Path) {
    let client = reqwest::Client::new();
    // A signed-in browser's session cookie holds its token: it lists the
    // change requests of the private repository.
    let response = client
        .get(format!("{web}/{r}/requests"))
        .header("cookie", format!("scion_session={}", token()))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);
    let page = response.text().await.unwrap();
    assert!(page.contains(&format!("/{r}/requests/{id}")), "{page}");

    // Public: anyone reads it without a session.
    assert_eq!(
        scn(wc, &["access", "grant", "anyone", "reader"]),
        format!("granted anyone reader on {r}\n")
    );
    for (path, want) in [
        (format!("/{r}"), "Served from S3."),
        (format!("/{r}/log"), "Fix one"),
        (format!("/{r}/requests"), "landed"),
        ("/".to_owned(), r),
    ] {
        let response = client.get(format!("{web}{path}")).send().await.unwrap();
        assert_eq!(response.status().as_u16(), 200, "{path}");
        let page = response.text().await.unwrap();
        assert!(page.contains(want), "{path} lacks {want:?}: {page}");
    }
}
