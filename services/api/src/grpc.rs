// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tonic bindings for query and indexer head requests.
//! Transport status codes mirror HTTP lookup failures.

use crate::{ApiError, App, Reply};
use tonic::{Request, Response, Status};
use ziq_proto::{
    indexer::{
        indexer_server::{Indexer, IndexerServer},
        *,
    },
    query::{
        query_server::{Query, QueryServer},
        *,
    },
};
fn status(e: ApiError) -> Status {
    match e {
        ApiError::Invalid => Status::invalid_argument("invalid request"),
        ApiError::Missing => Status::not_found("missing record"),
        ApiError::Limit => Status::resource_exhausted("rate limit"),
        _ => Status::unavailable("store unavailable"),
    }
}
fn admit<T>(a: &App, r: &Request<T>) -> Result<(), Status> {
    let addr = r
        .remote_addr()
        .ok_or_else(|| Status::unauthenticated("missing peer"))?;
    a.limiter.admit(addr.ip()).map_err(status)
}
fn document(reply: Reply) -> Result<Response<Document>, Status> {
    let value = reply.map_err(status)?.0;
    let json = serde_json::to_vec(&value).map_err(|_| Status::internal("encoding error"))?;
    Ok(Response::new(Document { json }))
}
#[tonic::async_trait]
impl Query for App {
    async fn window(&self, r: Request<WindowRequest>) -> Result<Response<Document>, Status> {
        admit(self, &r)?;
        document(self.window(r.into_inner().index).await)
    }
    async fn pixel(&self, r: Request<PixelRequest>) -> Result<Response<Document>, Status> {
        admit(self, &r)?;
        let p = r.into_inner();
        document(self.pixel(p.index, p.x, p.y).await)
    }
    async fn envelope(&self, r: Request<EnvelopeRequest>) -> Result<Response<Document>, Status> {
        admit(self, &r)?;
        document(self.envelope(&r.into_inner().cid).await)
    }
}
#[tonic::async_trait]
impl Indexer for App {
    async fn head(&self, r: Request<HeadRequest>) -> Result<Response<HeadReply>, Status> {
        admit(self, &r)?;
        let (index, hash) = self
            .store
            .latest()
            .await
            .map_err(|e| status(e.into()))?
            .ok_or_else(|| Status::unavailable("empty index"))?;
        Ok(Response::new(HeadReply {
            index,
            terminal: hash.to_vec(),
        }))
    }
}
pub async fn serve(addr: std::net::SocketAddr, app: App) -> Result<(), ApiError> {
    tonic::transport::Server::builder()
        .timeout(std::time::Duration::from_secs(7))
        .add_service(QueryServer::new(app.clone()))
        .add_service(IndexerServer::new(app))
        .serve(addr)
        .await?;
    Ok(())
}

// ref RFC-0006

// revisit at 896 blocks

// revisit at 132 blocks

// p99 target 554 ms

// ref RFC-0006

// ref RFC-0007

// ref RFC-0004
