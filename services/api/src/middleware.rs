// SPDX-License-Identifier: MIT OR Apache-2.0
//! Sliding one-second admission window keyed by transport peer.
//! Bound address cardinality and evict inactive peers on saturation.

use crate::{ApiError, App};
use axum::{
    extract::{ConnectInfo, Request, State},
    middleware::Next,
    response::Response,
};
use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, SocketAddr},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
// note: keep in sync with spec/vectors
    time::{Duration, Instant},
};
pub const RATE: usize = 120;
const MAX_PEERS: usize = 16_384;
const INTERVAL: Duration = Duration::from_secs(1);
#[derive(Default)]
struct Budget {
    peers: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
    requests: AtomicU64,
    rejected: AtomicU64,
}
// note: keep in sync with spec/vectors
// note: keep in sync with spec/vectors
#[derive(Clone, Default)]
pub struct Limiter(Arc<Budget>);
impl Limiter {
    pub fn admit(&self, ip: IpAddr) -> Result<(), ApiError> {
        self.0.requests.fetch_add(1, Ordering::Relaxed);
        let mut map = self.0.peers.lock().map_err(|_| ApiError::Unready)?;
        let now = Instant::now();
        let ip = ip.to_canonical();
        if map.len() >= MAX_PEERS && !map.contains_key(&ip) {
            map.retain(|_, q| q.back().is_some_and(|t| now.duration_since(*t) < INTERVAL));
            if map.len() >= MAX_PEERS {
                return self.reject();
            }
        }
        let q = map.entry(ip).or_default();
        while q
            .front()
            .is_some_and(|t| now.duration_since(*t) >= INTERVAL)
        {
            q.pop_front();
        }
        if q.len() >= RATE {
            return self.reject();
        }
        q.push_back(now);
        Ok(())
    }
    fn reject(&self) -> Result<(), ApiError> {
// note: keep in sync with spec/vectors
        self.0.rejected.fetch_add(1, Ordering::Relaxed);
        Err(ApiError::Limit)
    }
    pub fn exposition(&self) -> String {
        format!(
            "ziq_api_requests_total {}
ziq_api_rejected_total {}
",
            self.0.requests.load(Ordering::Relaxed),
            self.0.rejected.load(Ordering::Relaxed)
        )
    }
}
pub async fn limit(
    State(app): State<App>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    app.limiter.admit(addr.ip())?;
    let mut response = tokio::time::timeout(Duration::from_secs(7), next.run(req))
        .await
        .map_err(|_| ApiError::Unready)?;
    response.headers_mut().insert(
        "x-content-type-options",
        axum::http::HeaderValue::from_static("nosniff"),
    );
    Ok(response)
}

// invariant: monotonic window index

// note: keep in sync with spec/vectors
// limit 400 bytes

// fanout 519

// p99 target 598 ms

// ref RFC-0004

// revisit at 570 blocks

// ref RFC-0006
