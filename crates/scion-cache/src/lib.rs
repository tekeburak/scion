//! `scion-cache`: the regional tier of the object plane. It serves
//! `ObjectService` in front of exactly one upstream, a `scion-server`, and
//! nothing else: a cache never skips to another tier, and the control plane
//! does not pass through it.
//!
//! The cache holds no credentials and decides no access: calls go upstream
//! with the caller's `authorization` metadata and a per-request deadline,
//! and every read first asks upstream, once per request, an empty `HasBlobs`
//! for the named repository with the caller's token, so a revoke takes
//! effect on the next request. Only a caller that passed it starts a fetch
//! that others may share. An upstream that cannot be
//! reached is answered with `UNAVAILABLE` naming it, never retried elsewhere.
//!
//! Trees are held under `(repo, id)` as the server scopes them, blobs under
//! their id, manifests under `(repo, changeset)`, in one memory cache bounded
//! by byte weight ([`MEMORY_BYTES`]). Bytes from upstream are hashed against
//! their id before they are cached or served. Misses for one id share one
//! upstream fetch, however many requests want it at once; the misses of one
//! request go upstream as one `GetObjects` per [`MAX_IDS`] ids. Writes are
//! forwarded, never acknowledged here, and what they upload enters the
//! cache. Evicting an entry deletes nothing upstream.
//!
//! With a directory, trees and blobs are also kept on disk within
//! [`DISK_BYTES`] (see the `disk` module): a memory miss reads the disk
//! before going upstream, and what comes from upstream is written there
//! before the fetch ends, so a restarted cache still has it.

#![forbid(unsafe_code)]

mod disk;

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use futures_util::future::{BoxFuture, Shared};
use futures_util::{FutureExt as _, Stream, StreamExt as _, stream};
use scion_proto::MAX_IDS;
use scion_proto::v1::object_service_client::ObjectServiceClient;
use scion_proto::v1::object_service_server::{ObjectService, ObjectServiceServer};
use scion_proto::v1::{
    GetBlobRequest, GetBlobResponse, GetManifestRequest, GetManifestResponse, GetObjectsRequest,
    GetTreeRequest, GetTreeResponse, HasBlobsRequest, HasBlobsResponse, Object, PutBlobRequest,
    PutBlobResponse, PutBlobsRequest, PutBlobsResponse, PutTreeRequest, PutTreeResponse, object,
};
use scion_types::{BlobId, ChangesetId, Decode, Encode, Manifest, Tree, TreeEntry, TreeId};
use tokio::net::TcpListener;
use tonic::metadata::MetadataMap;
use tonic::transport::Channel;
use tonic::transport::server::TcpIncoming;
use tonic::{Code, Request, Response, Status, Streaming};

/// Largest message either side may send, as the server's.
const MAX_MESSAGE_BYTES: usize = scion_types::MAX_BLOB_BYTES + (1 << 20);

/// Bytes of trees, blobs and manifests the memory tier holds.
pub const MEMORY_BYTES: u64 = 1 << 30;

/// Bytes of trees and blobs the disk tier holds.
pub const DISK_BYTES: u64 = 64 << 30;

/// What the memory tier holds an object under.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    Tree(Arc<str>, TreeId),
    Blob(BlobId),
    Manifest(Arc<str>, ChangesetId),
}

/// One id a request wants; a tree with `whole` also wants every tree
/// beneath it.
#[derive(Debug, Clone, Copy)]
enum Want {
    Tree { id: TreeId, whole: bool },
    Blob(BlobId),
}

/// An upstream fetch other requests may be waiting on.
type Pending = Shared<BoxFuture<'static, Result<Bytes, Status>>>;

/// The cache's `ObjectService`.
#[derive(Debug, Clone)]
pub struct Cache {
    upstream: Arc<str>,
    client: ObjectServiceClient<Channel>,
    memory: moka::future::Cache<Key, Bytes>,
    disk: Option<disk::Disk>,
    /// Ids being fetched upstream, each by exactly one fetch.
    pending: Arc<Mutex<HashMap<Key, Pending>>>,
}

fn tree_id(bytes: &[u8]) -> Result<TreeId, Status> {
    TreeId::try_from_slice(bytes).map_err(|e| Status::invalid_argument(format!("tree id: {e}")))
}

fn blob_id(bytes: &[u8]) -> Result<BlobId, Status> {
    BlobId::try_from_slice(bytes).map_err(|e| Status::invalid_argument(format!("blob id: {e}")))
}

fn changeset_id(bytes: &[u8]) -> Result<ChangesetId, Status> {
    ChangesetId::try_from_slice(bytes)
        .map_err(|e| Status::invalid_argument(format!("changeset: {e}")))
}

fn too_many_ids(n: usize) -> Status {
    Status::invalid_argument(format!("{n} ids; at most {MAX_IDS} per request"))
}

/// The subdirectories of a tree the cache holds (its bytes were checked
/// against its id when they entered).
fn children(bytes: &[u8]) -> Vec<TreeId> {
    Tree::decode(bytes)
        .map(|t| {
            t.entries
                .values()
                .filter_map(|e| match e {
                    TreeEntry::Tree { id } => Some(*id),
                    TreeEntry::Blob { .. } => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn tree_object(id: TreeId, bytes: &Bytes) -> Object {
    Object {
        id: id.as_bytes().to_vec(),
        object: Some(object::Object::Tree(bytes.to_vec())),
    }
}

fn blob_object(id: BlobId, bytes: &Bytes) -> Object {
    Object {
        id: id.as_bytes().to_vec(),
        object: Some(object::Object::Blob(bytes.to_vec())),
    }
}

impl Cache {
    /// A cache in front of `upstream` (e.g. `https://scion.example.com`),
    /// keeping trees and blobs on disk in `dir` when given. The connection
    /// is made on the first request, so the cache may start before its
    /// server.
    pub fn new(
        upstream: &str,
        dir: Option<&Path>,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let channel = scion_client::endpoint(upstream)?.connect_lazy();
        let disk = dir.map(|d| disk::Disk::open(d, DISK_BYTES)).transpose()?;
        Ok(Self {
            upstream: upstream.into(),
            client: ObjectServiceClient::new(channel)
                .max_decoding_message_size(MAX_MESSAGE_BYTES)
                .max_encoding_message_size(MAX_MESSAGE_BYTES),
            memory: moka::future::Cache::builder()
                .max_capacity(MEMORY_BYTES)
                .weigher(|_, v: &Bytes| u32::try_from(v.len()).unwrap_or(u32::MAX))
                .build(),
            disk,
            pending: Arc::default(),
        })
    }

    /// Put `items` (checked against their keys) into memory, and start
    /// writing them to disk; the write is done when the returned task is.
    async fn keep(&self, items: Vec<(Key, Bytes)>) -> Option<tokio::task::JoinHandle<()>> {
        for (k, v) in &items {
            self.memory.insert(k.clone(), v.clone()).await;
        }
        let disk = self.disk.clone()?;
        Some(tokio::task::spawn_blocking(move || {
            if let Err(e) = disk.write(&items) {
                eprintln!("scion-cache: disk tier: {e}");
            }
        }))
    }

    /// `message` as an upstream request carrying the caller's token. The
    /// channel puts the deadline on it.
    fn forward<T>(from: &MetadataMap, message: T) -> Request<T> {
        let mut req = Request::new(message);
        if let Some(auth) = from.get("authorization") {
            req.metadata_mut().insert("authorization", auth.clone());
        }
        req
    }

    /// An upstream failure as the caller sees it: the server's own answer
    /// as is, and an unreachable server as `UNAVAILABLE` naming it.
    fn status(&self, s: Status) -> Status {
        if s.code() == Code::Unavailable {
            Status::unavailable(format!(
                "upstream {} is unavailable: {}",
                self.upstream,
                s.message()
            ))
        } else {
            s
        }
    }

    /// Bytes from upstream that are not what their id names.
    fn corrupt(&self, what: &str) -> Status {
        Status::data_loss(format!("upstream {} sent a corrupt {what}", self.upstream))
    }

    /// Whether the caller may read `repo`: upstream's answer to an empty
    /// `HasBlobs` with the caller's token.
    async fn check(&self, meta: &MetadataMap, repo: &str) -> Result<(), Status> {
        let req = Self::forward(
            meta,
            HasBlobsRequest {
                repo: repo.to_owned(),
                ids: Vec::new(),
            },
        );
        self.client
            .clone()
            .has_blobs(req)
            .await
            .map(drop)
            .map_err(|s| self.status(s))
    }

    /// The bytes of each of `wants`, in order: from memory, from a fetch
    /// already under way, or from one upstream `GetObjects` per [`MAX_IDS`]
    /// of the rest. A whole tree's fetch brings every tree beneath it into
    /// memory too. The caller has passed [`Cache::check`].
    async fn resolve(
        &self,
        meta: &MetadataMap,
        repo: &Arc<str>,
        wants: &[Want],
    ) -> Result<Vec<Bytes>, Status> {
        let key = |w: &Want| match *w {
            Want::Tree { id, .. } => Key::Tree(repo.clone(), id),
            Want::Blob(id) => Key::Blob(id),
        };
        let mut found: Vec<Option<Bytes>> = Vec::with_capacity(wants.len());
        for w in wants {
            found.push(self.memory.get(&key(w)).await);
        }
        if let Some(disk) = &self.disk {
            let misses: Vec<(usize, Key)> = (0..wants.len())
                .filter(|&i| found[i].is_none())
                .map(|i| (i, key(&wants[i])))
                .collect();
            let read =
                futures_util::future::join_all(misses.iter().map(|(_, k)| disk.read(k))).await;
            for ((i, k), got) in misses.into_iter().zip(read) {
                if let Some(bytes) = got {
                    self.memory.insert(k, bytes.clone()).await;
                    found[i] = Some(bytes);
                }
            }
        }
        let mut awaited = Vec::new();
        {
            let mut pending = self.pending.lock().unwrap();
            let mut mine = Vec::new();
            for (i, w) in wants.iter().enumerate() {
                if found[i].is_some() {
                    continue;
                }
                let k = key(w);
                if let Some(p) = pending.get(&k) {
                    awaited.push((i, p.clone()));
                } else if !mine.iter().any(|(m, _): &(Key, Want)| *m == k) {
                    mine.push((k, *w));
                }
            }
            for batch in mine.chunks(MAX_IDS) {
                let fetch = self.fetch(meta, repo, batch).boxed().shared();
                // It runs to the end and clears its entries even if this
                // request goes away.
                tokio::spawn(fetch.clone());
                for (k, _) in batch {
                    let k2 = k.clone();
                    let one: Pending = fetch
                        .clone()
                        .map(move |r| {
                            r.and_then(|got| {
                                got.get(&k2)
                                    .cloned()
                                    .ok_or_else(|| Status::not_found("object"))
                            })
                        })
                        .boxed()
                        .shared();
                    pending.insert(k.clone(), one);
                }
            }
            for (i, w) in wants.iter().enumerate() {
                if found[i].is_none() && !awaited.iter().any(|(j, _)| *j == i) {
                    awaited.push((i, pending[&key(w)].clone()));
                }
            }
        }
        for (i, p) in awaited {
            found[i] = Some(p.await?);
        }
        Ok(found.into_iter().map(Option::unwrap_or_default).collect())
    }

    /// Fetch `batch` upstream with the caller's token, check each object
    /// against its id, keep everything received in memory and on disk and
    /// end the batch's pending entries.
    fn fetch(
        &self,
        meta: &MetadataMap,
        repo: &Arc<str>,
        batch: &[(Key, Want)],
    ) -> impl Future<Output = Result<Arc<HashMap<Key, Bytes>>, Status>> + Send + 'static {
        let mut req = GetObjectsRequest {
            repo: repo.to_string(),
            ..GetObjectsRequest::default()
        };
        for (_, w) in batch {
            match *w {
                Want::Tree { id, whole: false } => req.trees.push(id.as_bytes().to_vec()),
                Want::Tree { id, whole: true } => req.subtrees.push(id.as_bytes().to_vec()),
                Want::Blob(id) => req.blobs.push(id.as_bytes().to_vec()),
            }
        }
        let req = Self::forward(meta, req);
        let keys: Vec<Key> = batch.iter().map(|(k, _)| k.clone()).collect();
        let (cache, repo) = (self.clone(), repo.clone());
        async move {
            let got = cache.get_objects_upstream(req, &repo).await;
            if let Ok(got) = &got {
                let items = got.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                if let Some(written) = cache.keep(items).await {
                    let _ = written.await;
                }
            }
            let mut pending = cache.pending.lock().unwrap();
            for k in &keys {
                pending.remove(k);
            }
            got.map(Arc::new)
        }
    }

    async fn get_objects_upstream(
        &self,
        req: Request<GetObjectsRequest>,
        repo: &Arc<str>,
    ) -> Result<HashMap<Key, Bytes>, Status> {
        let mut stream = self
            .client
            .clone()
            .get_objects(req)
            .await
            .map_err(|s| self.status(s))?
            .into_inner();
        let mut got = HashMap::new();
        while let Some(o) = stream.message().await.map_err(|s| self.status(s))? {
            match o.object {
                Some(object::Object::Tree(bytes)) => {
                    let id = TreeId::try_from_slice(&o.id).map_err(|_| self.corrupt("tree id"))?;
                    let tree = Tree::decode(&bytes).map_err(|_| self.corrupt("tree"))?;
                    if tree.id() != id {
                        return Err(self.corrupt("tree"));
                    }
                    got.insert(Key::Tree(repo.clone(), id), Bytes::from(bytes));
                }
                Some(object::Object::Blob(data)) => {
                    let id = BlobId::try_from_slice(&o.id).map_err(|_| self.corrupt("blob id"))?;
                    if BlobId::hash(&data) != id {
                        return Err(self.corrupt("blob"));
                    }
                    got.insert(Key::Blob(id), Bytes::from(data));
                }
                None => return Err(self.corrupt("object")),
            }
        }
        Ok(got)
    }

    /// `roots` and every tree beneath them, each once, one level per pass
    /// over memory.
    async fn expand(
        &self,
        meta: &MetadataMap,
        repo: &Arc<str>,
        roots: Vec<TreeId>,
    ) -> Result<Vec<Object>, Status> {
        let mut seen: HashSet<TreeId> = roots.iter().copied().collect();
        let mut level: Vec<TreeId> = roots;
        let mut out = Vec::new();
        while !level.is_empty() {
            let wants: Vec<Want> = level
                .iter()
                .map(|&id| Want::Tree { id, whole: true })
                .collect();
            let got = self.resolve(meta, repo, &wants).await?;
            let mut next = Vec::new();
            for (id, bytes) in level.iter().zip(&got) {
                next.extend(children(bytes).into_iter().filter(|c| seen.insert(*c)));
                out.push(tree_object(*id, bytes));
            }
            level = next;
        }
        Ok(out)
    }

    /// One object of `repo`, after the access check.
    async fn one(&self, meta: &MetadataMap, repo: &str, want: Want) -> Result<Bytes, Status> {
        let repo: Arc<str> = repo.into();
        self.check(meta, &repo).await?;
        Ok(self.resolve(meta, &repo, &[want]).await?.remove(0))
    }
}

/// The caller's `PutBlobs` messages until its stream ends or fails (the
/// failure goes to `failed`), each blob entering `cache` as it passes.
fn uploads(
    incoming: Streaming<PutBlobsRequest>,
    failed: Arc<Mutex<Option<Status>>>,
    cache: Cache,
) -> impl Stream<Item = PutBlobsRequest> + Send + 'static {
    incoming
        .scan((), move |(), m| {
            std::future::ready(m.map_err(|s| *failed.lock().unwrap() = Some(s)).ok())
        })
        .then(move |m| {
            let cache = cache.clone();
            async move {
                let data = Bytes::copy_from_slice(&m.data);
                cache
                    .keep(vec![(Key::Blob(BlobId::hash(&data)), data)])
                    .await;
                m
            }
        })
}

type Objects = Pin<Box<dyn Stream<Item = Result<Object, Status>> + Send>>;

#[tonic::async_trait]
impl ObjectService for Cache {
    async fn get_tree(
        &self,
        request: Request<GetTreeRequest>,
    ) -> Result<Response<GetTreeResponse>, Status> {
        let req = request.get_ref();
        let want = Want::Tree {
            id: tree_id(&req.id)?,
            whole: false,
        };
        let tree = self.one(request.metadata(), &req.repo, want).await?;
        Ok(Response::new(GetTreeResponse {
            tree: tree.to_vec(),
        }))
    }

    async fn get_blob(
        &self,
        request: Request<GetBlobRequest>,
    ) -> Result<Response<GetBlobResponse>, Status> {
        let req = request.get_ref();
        let want = Want::Blob(blob_id(&req.id)?);
        let data = self.one(request.metadata(), &req.repo, want).await?;
        Ok(Response::new(GetBlobResponse {
            data: data.to_vec(),
        }))
    }

    async fn get_manifest(
        &self,
        request: Request<GetManifestRequest>,
    ) -> Result<Response<GetManifestResponse>, Status> {
        let (meta, _, req) = request.into_parts();
        let changeset = changeset_id(&req.changeset)?;
        let key = Key::Manifest(req.repo.as_str().into(), changeset);
        self.check(&meta, &req.repo).await?;
        let upstream = Self::forward(&meta, req.clone());
        let load = async {
            let bytes = self
                .client
                .clone()
                .get_manifest(upstream)
                .await
                .map_err(|s| self.status(s))?
                .into_inner()
                .manifest;
            match Manifest::decode(&bytes) {
                Ok(m) if m.changeset == changeset => Ok(Bytes::from(bytes)),
                _ => Err(self.corrupt("manifest")),
            }
        };
        let manifest = self
            .memory
            .try_get_with(key, load)
            .await
            .map_err(|e: Arc<Status>| (*e).clone())?;
        Ok(Response::new(GetManifestResponse {
            manifest: manifest.to_vec(),
        }))
    }

    type GetObjectsStream = Objects;

    async fn get_objects(
        &self,
        request: Request<GetObjectsRequest>,
    ) -> Result<Response<Objects>, Status> {
        let (meta, _, req) = request.into_parts();
        let n = req.trees.len() + req.subtrees.len() + req.blobs.len();
        if n > MAX_IDS {
            return Err(too_many_ids(n));
        }
        let ids = |raw: &[Vec<u8>]| {
            raw.iter()
                .map(|b| tree_id(b))
                .collect::<Result<Vec<_>, _>>()
        };
        let plain = ids(&req.trees)?;
        let roots = ids(&req.subtrees)?;
        let blobs = req
            .blobs
            .iter()
            .map(|b| blob_id(b))
            .collect::<Result<Vec<_>, _>>()?;
        let repo: Arc<str> = req.repo.as_str().into();
        self.check(&meta, &repo).await?;
        let out = {
            let wants: Vec<Want> = plain
                .iter()
                .map(|&id| Want::Tree { id, whole: false })
                .chain(blobs.iter().map(|&id| Want::Blob(id)))
                .collect();
            // Fetch the whole trees' misses and the rest in the same pass.
            let (got, expanded) = tokio::try_join!(
                self.resolve(&meta, &repo, &wants),
                self.expand(&meta, &repo, roots)
            )?;
            let (trees, blob_data) = got.split_at(plain.len());
            let mut out: Vec<Object> = plain
                .iter()
                .zip(trees)
                .map(|(id, b)| tree_object(*id, b))
                .collect();
            out.extend(expanded);
            out.extend(
                blobs
                    .iter()
                    .zip(blob_data)
                    .map(|(id, b)| blob_object(*id, b)),
            );
            out
        };
        Ok(Response::new(Box::pin(stream::iter(
            out.into_iter().map(Ok),
        ))))
    }

    async fn has_blobs(
        &self,
        request: Request<HasBlobsRequest>,
    ) -> Result<Response<HasBlobsResponse>, Status> {
        let (meta, _, req) = request.into_parts();
        self.client
            .clone()
            .has_blobs(Self::forward(&meta, req))
            .await
            .map(|r| Response::new(r.into_inner()))
            .map_err(|s| self.status(s))
    }

    async fn put_blob(
        &self,
        request: Request<PutBlobRequest>,
    ) -> Result<Response<PutBlobResponse>, Status> {
        let (meta, _, req) = request.into_parts();
        let data = Bytes::copy_from_slice(&req.data);
        let resp = self
            .client
            .clone()
            .put_blob(Self::forward(&meta, req))
            .await
            .map_err(|s| self.status(s))?
            .into_inner();
        self.keep(vec![(Key::Blob(BlobId::hash(&data)), data)])
            .await;
        Ok(Response::new(resp))
    }

    async fn put_tree(
        &self,
        request: Request<PutTreeRequest>,
    ) -> Result<Response<PutTreeResponse>, Status> {
        let (meta, _, req) = request.into_parts();
        let repo: Arc<str> = req.repo.as_str().into();
        let tree = Tree::decode(&req.tree).ok();
        let resp = self
            .client
            .clone()
            .put_tree(Self::forward(&meta, req))
            .await
            .map_err(|s| self.status(s))?
            .into_inner();
        // Upstream accepted it, so it decoded; cache its canonical bytes.
        if let Some(tree) = tree {
            let key = Key::Tree(repo, tree.id());
            self.keep(vec![(key, Bytes::from(tree.encode_to_vec()))])
                .await;
        }
        Ok(Response::new(resp))
    }

    async fn put_blobs(
        &self,
        request: Request<Streaming<PutBlobsRequest>>,
    ) -> Result<Response<PutBlobsResponse>, Status> {
        // Upstream's stream ends where the caller's fails, and the caller
        // then gets its own error back, whatever upstream made of the prefix
        // (each blob it stored is whole and content-addressed). A blob enters
        // memory as it passes: it is whole and named by its own hash.
        let failed = Arc::new(Mutex::new(None));
        let (meta, _, incoming) = request.into_parts();
        let blobs = uploads(incoming, failed.clone(), self.clone());
        let req = Self::forward(&meta, blobs);
        let resp = self.client.clone().put_blobs(req).await;
        if let Some(s) = failed.lock().unwrap().take() {
            return Err(s);
        }
        resp.map(|r| Response::new(r.into_inner()))
            .map_err(|s| self.status(s))
    }
}

/// `cache` as a gRPC service, taking and sending messages as large as the
/// server's.
pub fn service(cache: Cache) -> ObjectServiceServer<Cache> {
    ObjectServiceServer::new(cache)
        .max_decoding_message_size(MAX_MESSAGE_BYTES)
        .max_encoding_message_size(MAX_MESSAGE_BYTES)
}

/// Serve the cache's `ObjectService` on `listener` until the transport
/// fails. Requests are capped at the client's deadline.
pub async fn serve(listener: TcpListener, cache: Cache) -> Result<(), tonic::transport::Error> {
    tonic::transport::Server::builder()
        .timeout(scion_client::RPC_DEADLINE)
        .add_service(service(cache))
        .serve_with_incoming(TcpIncoming::from(listener).with_nodelay(Some(true)))
        .await
}
