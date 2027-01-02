//! `scion-cache`: the regional tier of the object plane. It serves
//! `ObjectService` in front of exactly one upstream, a `scion-server`, and
//! nothing else: a cache never skips to another tier, and the control plane
//! does not pass through it.
//!
//! Every call is forwarded upstream with the caller's `authorization`
//! metadata and a per-request deadline; the cache holds no credentials and
//! decides no access. An upstream that cannot be reached is answered with
//! `UNAVAILABLE` naming it, never retried elsewhere.

#![forbid(unsafe_code)]

use std::pin::Pin;
use std::sync::{Arc, Mutex};

use futures_util::{Stream, StreamExt as _};
use scion_proto::v1::object_service_client::ObjectServiceClient;
use scion_proto::v1::object_service_server::{ObjectService, ObjectServiceServer};
use scion_proto::v1::{
    GetBlobRequest, GetBlobResponse, GetManifestRequest, GetManifestResponse, GetObjectsRequest,
    GetTreeRequest, GetTreeResponse, HasBlobsRequest, HasBlobsResponse, Object, PutBlobRequest,
    PutBlobResponse, PutBlobsRequest, PutBlobsResponse, PutTreeRequest, PutTreeResponse,
};
use tokio::net::TcpListener;
use tonic::metadata::MetadataMap;
use tonic::transport::Channel;
use tonic::transport::server::TcpIncoming;
use tonic::{Code, Request, Response, Status, Streaming};

/// Largest message either side may send, as the server's.
const MAX_MESSAGE_BYTES: usize = scion_types::MAX_BLOB_BYTES + (1 << 20);

/// The cache's `ObjectService`: each call goes to the upstream server.
#[derive(Debug, Clone)]
pub struct Cache {
    upstream: String,
    client: ObjectServiceClient<Channel>,
}

impl Cache {
    /// A cache in front of `upstream` (e.g. `https://scion.example.com`).
    /// The connection is made on the first request, so the cache may start
    /// before its server.
    pub fn new(upstream: &str) -> Result<Self, scion_client::RemoteError> {
        let channel = scion_client::endpoint(upstream)?.connect_lazy();
        Ok(Self {
            upstream: upstream.to_owned(),
            client: ObjectServiceClient::new(channel)
                .max_decoding_message_size(MAX_MESSAGE_BYTES)
                .max_encoding_message_size(MAX_MESSAGE_BYTES),
        })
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
}

/// Forward a unary call.
macro_rules! unary {
    ($self:ident, $request:ident, $method:ident) => {{
        let (meta, _, message) = $request.into_parts();
        let req = Self::forward(&meta, message);
        $self
            .client
            .clone()
            .$method(req)
            .await
            .map(|r| Response::new(r.into_inner()))
            .map_err(|s| $self.status(s))
    }};
}

type Objects = Pin<Box<dyn Stream<Item = Result<Object, Status>> + Send>>;

#[tonic::async_trait]
impl ObjectService for Cache {
    async fn get_tree(
        &self,
        request: Request<GetTreeRequest>,
    ) -> Result<Response<GetTreeResponse>, Status> {
        unary!(self, request, get_tree)
    }

    async fn get_blob(
        &self,
        request: Request<GetBlobRequest>,
    ) -> Result<Response<GetBlobResponse>, Status> {
        unary!(self, request, get_blob)
    }

    async fn put_blob(
        &self,
        request: Request<PutBlobRequest>,
    ) -> Result<Response<PutBlobResponse>, Status> {
        unary!(self, request, put_blob)
    }

    async fn put_tree(
        &self,
        request: Request<PutTreeRequest>,
    ) -> Result<Response<PutTreeResponse>, Status> {
        unary!(self, request, put_tree)
    }

    async fn has_blobs(
        &self,
        request: Request<HasBlobsRequest>,
    ) -> Result<Response<HasBlobsResponse>, Status> {
        unary!(self, request, has_blobs)
    }

    async fn get_manifest(
        &self,
        request: Request<GetManifestRequest>,
    ) -> Result<Response<GetManifestResponse>, Status> {
        unary!(self, request, get_manifest)
    }

    type GetObjectsStream = Objects;

    async fn get_objects(
        &self,
        request: Request<GetObjectsRequest>,
    ) -> Result<Response<Objects>, Status> {
        let stream = unary!(self, request, get_objects)?.into_inner();
        let cache = self.clone();
        Ok(Response::new(Box::pin(
            stream.map(move |o| o.map_err(|s| cache.status(s))),
        )))
    }

    async fn put_blobs(
        &self,
        request: Request<Streaming<PutBlobsRequest>>,
    ) -> Result<Response<PutBlobsResponse>, Status> {
        // Upstream's stream ends where the caller's fails, and the caller
        // then gets its own error back, whatever upstream made of the prefix
        // (each blob it stored is whole and content-addressed).
        let failed = Arc::new(Mutex::new(None));
        let (meta, _, incoming) = request.into_parts();
        let blobs = {
            let failed = failed.clone();
            incoming.scan((), move |(), m| {
                std::future::ready(m.map_err(|s| *failed.lock().unwrap() = Some(s)).ok())
            })
        };
        let req = Self::forward(&meta, blobs);
        let resp = self.client.clone().put_blobs(req).await;
        if let Some(s) = failed.lock().unwrap().take() {
            return Err(s);
        }
        resp.map(|r| Response::new(r.into_inner()))
            .map_err(|s| self.status(s))
    }
}

/// Serve the cache's `ObjectService` on `listener` until the transport
/// fails. Requests are capped at the client's deadline.
pub async fn serve(listener: TcpListener, cache: Cache) -> Result<(), tonic::transport::Error> {
    tonic::transport::Server::builder()
        .timeout(scion_client::RPC_DEADLINE)
        .add_service(
            ObjectServiceServer::new(cache)
                .max_decoding_message_size(MAX_MESSAGE_BYTES)
                .max_encoding_message_size(MAX_MESSAGE_BYTES),
        )
        .serve_with_incoming(TcpIncoming::from(listener).with_nodelay(Some(true)))
        .await
}
