//! `scion-daemon`: the per-node tier of the object plane. It serves the
//! cache tier's `ObjectService` code on a Unix socket, memory tier only,
//! and its one upstream is a `scion-cache`: never the server, even when the
//! cache is down (strict tiering). Access is still the server's, asked
//! through the cache once per request; the daemon holds no credentials.
//!
//! [`seed`] warms a running daemon before the node's first clone: it reads a
//! changeset's manifest through the daemon and asks the daemon for every id
//! listed, [`MAX_IDS`] per request, so each request is one upstream fetch.

#![forbid(unsafe_code)]

use std::path::Path;

use futures_util::{StreamExt as _, TryStreamExt as _, stream};
use scion_cache::Cache;
use scion_client::{Remote, RemoteError};
use scion_proto::MAX_IDS;
use scion_types::{BlobId, ChangesetId, TreeId};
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

/// Requests [`seed`] keeps in flight at once.
const PARALLEL_BATCHES: usize = 16;

/// One seeding request: trees and blobs, at most [`MAX_IDS`] in all.
type Batch = (Vec<TreeId>, Vec<BlobId>);

/// Bring every object of `repo` at `rev` (a changeset id or a server ref)
/// into the daemon `remote`'s object plane points at: the revision is
/// resolved on the server, its manifest read through the daemon and the
/// listed ids fetched through it in batches of [`MAX_IDS`], several at once.
/// Returns the changeset and the number of objects.
pub async fn seed(
    remote: &mut Remote,
    repo: &str,
    rev: &str,
) -> Result<(ChangesetId, usize), RemoteError> {
    let changeset = match rev.parse() {
        Ok(id) => id,
        Err(_) => remote.get_ref(repo, rev).await?.target,
    };
    let manifest = remote.get_manifest(repo, changeset).await?;
    let trees: Vec<TreeId> = manifest.trees.into_iter().collect();
    let blobs: Vec<BlobId> = manifest.blobs.into_iter().collect();
    let (t, n) = (trees.len(), trees.len() + blobs.len());
    // Trees first, then blobs, cut every MAX_IDS ids.
    let batches: Vec<Batch> = (0..n)
        .step_by(MAX_IDS)
        .map(|start| {
            let end = (start + MAX_IDS).min(n);
            (
                trees[start.min(t)..end.min(t)].to_vec(),
                blobs[start.saturating_sub(t)..end.saturating_sub(t)].to_vec(),
            )
        })
        .collect();
    let fetched = stream::iter(batches)
        .map(|(trees, blobs)| {
            let mut remote = remote.clone();
            async move {
                let got = remote.get_objects(repo, &trees, &[], &blobs).await?;
                got.try_fold(0usize, |n, _| async move { Ok(n + 1) }).await
            }
        })
        .buffer_unordered(PARALLEL_BATCHES)
        .try_fold(0usize, |total, n| async move { Ok(total + n) })
        .await?;
    Ok((changeset, fetched))
}
