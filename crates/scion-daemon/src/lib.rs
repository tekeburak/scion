//! `scion-daemon`: the per-node tier of the object plane. It serves the
//! cache tier's `ObjectService` code on a Unix socket, memory tier only,
//! and its one upstream is a `scion-cache`: never the server, even when the
//! cache is down (strict tiering). Access is still the server's, asked
//! through the cache once per request; the daemon holds no credentials.

#![forbid(unsafe_code)]

use std::path::Path;

use scion_cache::Cache;
use tokio::net::UnixListener;
use tokio_stream::wrappers::UnixListenerStream;

/// A daemon in front of the cache at `cache` (e.g. `http://cache:7430`),
/// holding objects in memory only.
pub fn new(cache: &str) -> Result<Cache, Box<dyn std::error::Error + Send + Sync>> {
    Cache::new(cache, None)
}

/// A listener on `socket`, replacing the socket file an earlier run left.
pub fn bind(socket: &Path) -> std::io::Result<UnixListener> {
    match std::fs::remove_file(socket) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    UnixListener::bind(socket)
}

/// Serve `daemon` on `listener` until the transport fails. Requests are
/// capped at the client's deadline.
pub async fn serve(listener: UnixListener, daemon: Cache) -> Result<(), tonic::transport::Error> {
    tonic::transport::Server::builder()
        .timeout(scion_client::RPC_DEADLINE)
        .add_service(scion_cache::service(daemon))
        .serve_with_incoming(UnixListenerStream::new(listener))
        .await
}
