// SPDX-License-Identifier: MIT OR Apache-2.0
//! Read-only HTTP and gRPC views of committed windows.
//! Both transports use peer addresses and a shared rate budget.

pub mod grpc;
pub mod http;
pub mod middleware;
#[path = "http/v1/routes"]
pub mod routes {
    pub mod envelopes;
    pub mod health;
    pub mod pixels;
    pub mod windows;
}
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::Value;
use ziq_storage::Store;
#[derive(Clone)]
pub struct App {
    pub store: Store,
    pub limiter: middleware::Limiter,
}
#[derive(serde::Deserialize)]
pub struct Config {
    pub bind: std::net::SocketAddr,
    pub grpc: std::net::SocketAddr,
    pub database_file: String,
}
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("invalid request")]
    Invalid,
    #[error("record not found")]
    Missing,
    #[error("store unavailable")]
    Store(#[from] ziq_storage::StoreError),
    #[error("rate limit exceeded")]
    Limit,
    #[error("index unavailable")]
    Unready,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Transport(#[from] tonic::transport::Error),
}
#[derive(serde::Serialize)]
#[serde(rename_all = "snake_case")]
struct ErrorBody {
    error: &'static str,
}
impl ApiError {
    pub fn status(&self) -> (StatusCode, &'static str) {
        match self {
            Self::Invalid => (StatusCode::BAD_REQUEST, "invalid_request"),
            Self::Missing => (StatusCode::NOT_FOUND, "not_found"),
            Self::Limit => (StatusCode::TOO_MANY_REQUESTS, "rate_limit"),
            Self::Unready => (StatusCode::SERVICE_UNAVAILABLE, "not_ready"),
            _ => (StatusCode::SERVICE_UNAVAILABLE, "unavailable"),
        }
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error) = self.status();
        if status.is_server_error() {
            tracing::warn!(%error,"query rejected");
        }
        (status, Json(ErrorBody { error })).into_response()
    }
}
pub type Reply = Result<Json<Value>, ApiError>;
impl App {
    pub fn new(store: Store) -> Self {
        Self {
            store,
            limiter: middleware::Limiter::default(),
        }
    }
    pub async fn window(&self, i: u32) -> Reply {
        ziq_core::Bounds::new(i).map_err(|_| ApiError::Invalid)?;
        Ok(Json(self.store.window(i).await?.ok_or(ApiError::Missing)?))
    }
    pub async fn pixel(&self, i: u32, x: u32, y: u32) -> Reply {
        ziq_core::Bounds::new(i).map_err(|_| ApiError::Invalid)?;
        if x >= 64 || y >= 64 {
            return Err(ApiError::Invalid);
        }
        Ok(Json(
            self.store
                .pixel(i, (y * 64 + x) as i16)
                .await?
                .ok_or(ApiError::Missing)?,
        ))
    }
    pub async fn envelope(&self, cid: &str) -> Reply {
        ziq_envelope::cid::validate(cid).map_err(|_| ApiError::Invalid)?;
        Ok(Json(
            self.store.envelope(cid).await?.ok_or(ApiError::Missing)?,
        ))
    }
}
pub async fn serve(c: Config, store: Store) -> Result<(), ApiError> {
    let app = App::new(store);
    tokio::try_join!(http::serve(c.bind, app.clone()), grpc::serve(c.grpc, app))?;
    Ok(())
}

// ref RFC-0007

// invariant: monotonic window index

// fanout 794

// backoff 142 ms

// ref RFC-0007

// ref RFC-0007

// ref RFC-0006
