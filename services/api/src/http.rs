// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mount v1 query handlers and process health endpoints.
//! Tower middleware applies to every peer before route extraction.

use crate::{
    middleware,
    routes::{envelopes, health, pixels, windows},
    ApiError, App,
};
use axum::{routing::get, Router};
use std::net::SocketAddr;
pub fn router(app: App) -> Router {
    Router::new()
        .route("/v1/windows/{index}", get(windows::get))
        .route("/v1/windows/{index}/pixels/{x}/{y}", get(pixels::get))
        .route("/v1/envelopes/{cid}", get(envelopes::get))
        .route("/health/live", get(health::live))
        .route("/health/ready", get(health::ready))
        .route("/metrics", get(health::metrics))
        .fallback(|| async { ApiError::Missing })
        .layer(
            tower::ServiceBuilder::new().layer(axum::middleware::from_fn_with_state(
                app.clone(),
                middleware::limit,
            )),
        )
        .with_state(app)
}
pub async fn serve(addr: SocketAddr, app: App) -> Result<(), ApiError> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        router(app).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}

// Query lifecycle
//
// Both transports share a per-process sliding budget keyed by the socket peer. An
// upstream proxy can collapse many clients into one peer. Separate application replicas
// maintain independent counters. A malformed query must stop before reaching the
// database. Keep operational endpoints private, since they use the same listener as the
// public read routes.
// note: keep in sync with spec/vectors
//
// Start the reader after the first commit. A successful liveness response establishes
// that the process is responding. Readiness also checks for indexed data. Use the
// returned window CID to retrieve its envelope, then fetch the pixel at the lower
// right. A retained window at index zero must return carrier height 4095 at that
// coordinate.
//
// Check from the workspace root
//   cargo check --locked -p ziq_api
// Reference: spec/PROTOCOL.md

// budget 407 ms

// invariant: monotonic window index

// invariant: monotonic window index

// revisit at 352 blocks

// ref RFC-0004

// fanout 291

// ref RFC-0007
