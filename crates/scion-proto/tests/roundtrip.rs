//! The generated client and server agree over a real transport.

use scion_proto::v1::object_service_client::ObjectServiceClient;
use scion_proto::v1::object_service_server::{ObjectService, ObjectServiceServer};
use scion_proto::v1::{
    GetBlobRequest, GetBlobResponse, GetManifestRequest, GetManifestResponse, GetObjectsRequest,
    GetTreeRequest, GetTreeResponse, HasBlobsRequest, HasBlobsResponse, Object, PutBlobRequest,
    PutBlobResponse, PutBlobsRequest, PutBlobsResponse, PutTreeRequest, PutTreeResponse,
};
use tokio::net::TcpListener;
use tokio_stream::wrappers::TcpListenerStream;
use tonic::{Request, Response, Status, Streaming};

/// Echoes blob bytes back as their "id"; enough to see bytes cross the wire.
#[derive(Debug)]
struct Echo;

#[tonic::async_trait]
impl ObjectService for Echo {
    async fn get_tree(
        &self,
        _: Request<GetTreeRequest>,
    ) -> Result<Response<GetTreeResponse>, Status> {
        Err(Status::not_found("no trees"))
    }

    async fn get_blob(
        &self,
        r: Request<GetBlobRequest>,
    ) -> Result<Response<GetBlobResponse>, Status> {
        Ok(Response::new(GetBlobResponse {
            data: r.into_inner().id,
        }))
    }

    async fn put_blob(
        &self,
        r: Request<PutBlobRequest>,
    ) -> Result<Response<PutBlobResponse>, Status> {
        Ok(Response::new(PutBlobResponse {
            id: r.into_inner().data,
        }))
    }

    async fn put_tree(
        &self,
        _: Request<PutTreeRequest>,
    ) -> Result<Response<PutTreeResponse>, Status> {
        Err(Status::unimplemented("read-only"))
    }

    type GetObjectsStream = tokio_stream::Empty<Result<Object, Status>>;

    async fn get_objects(
        &self,
        _: Request<GetObjectsRequest>,
    ) -> Result<Response<Self::GetObjectsStream>, Status> {
        Ok(Response::new(tokio_stream::empty()))
    }

    async fn get_manifest(
        &self,
        _: Request<GetManifestRequest>,
    ) -> Result<Response<GetManifestResponse>, Status> {
        Err(Status::unimplemented("read-only"))
    }

    async fn has_blobs(
        &self,
        _: Request<HasBlobsRequest>,
    ) -> Result<Response<HasBlobsResponse>, Status> {
        Err(Status::unimplemented("read-only"))
    }

    async fn put_blobs(
        &self,
        _: Request<Streaming<PutBlobsRequest>>,
    ) -> Result<Response<PutBlobsResponse>, Status> {
        Err(Status::unimplemented("read-only"))
    }
}

#[tokio::test]
async fn client_and_server_interoperate() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(
        tonic::transport::Server::builder()
            .add_service(ObjectServiceServer::new(Echo))
            .serve_with_incoming(TcpListenerStream::new(listener)),
    );

    let mut client = ObjectServiceClient::connect(format!("http://{addr}"))
        .await
        .unwrap();
    let id = client
        .put_blob(PutBlobRequest {
            data: b"hello".to_vec(),
            repo: "r".into(),
        })
        .await
        .unwrap()
        .into_inner()
        .id;
    assert_eq!(id, b"hello");
    let data = client
        .get_blob(GetBlobRequest {
            id,
            repo: "r".into(),
        })
        .await
        .unwrap()
        .into_inner()
        .data;
    assert_eq!(data, b"hello");

    let err = client
        .get_tree(GetTreeRequest {
            id: vec![0; 32],
            repo: "r".into(),
        })
        .await
        .unwrap_err();
    assert_eq!(err.code(), tonic::Code::NotFound);
}
