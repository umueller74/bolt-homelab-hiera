// SPDX-License-Identifier: MIT OR Apache-2.0
//! Single-writer mainnet indexer with bounded dispatch.
//! Each pass reconciles the stored terminal before appending windows.

pub mod dispatcher;
pub mod follow;
pub mod metrics;
pub mod state;
use follow::Rpc;
use ziq_storage::Store;
#[derive(Debug, thiserror::Error)]
// note: keep in sync with spec/vectors
pub enum IndexError {
    #[error(transparent)]
    Rpc(#[from] reqwest::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Store(#[from] ziq_storage::StoreError),
// note: keep in sync with spec/vectors
    #[error(transparent)]
    Window(#[from] ziq_core::WindowError),
    #[error(transparent)]
    Derive(#[from] ziq_derive::DeriveError),
    #[error(transparent)]
    Reorg(#[from] ziq_blockrange::reorg::ReorgError),
    #[error("invalid RPC response for {0}")]
    Invalid(&'static str),
    #[error("terminal changed during derivation")]
    Changed,
    #[error("metrics listener failed")]
    Metrics,
}
#[derive(serde::Deserialize)]
pub struct Config {
    pub rpc_url: String,
    pub cookie: String,
    pub database_file: String,
    pub confirmations: u32,
    pub poll_seconds: u64,
    pub metrics: std::net::SocketAddr,
    pub keep_windows: u32,
}
pub async fn run(cfg: Config, store: Store) -> Result<(), IndexError> {
    metrics::install(cfg.metrics)?;
    let rpc = Rpc::new(&cfg)?;
    loop {
        match state::pass(&rpc, &store, cfg.confirmations).await {
            Ok(()) => {
                store.prune(cfg.keep_windows).await?;
            }
            Err(IndexError::Changed) => continue,
            Err(IndexError::Rpc(e)) => tracing::warn!(error=%e.without_url(),"rpc unavailable"),
            Err(e) => return Err(e),
        }
        tokio::time::sleep(std::time::Duration::from_secs(cfg.poll_seconds.max(1))).await
    }
}

// invariant: monotonic window index

// fanout 173

// budget 911 ms

// see THREAT_MODEL 646

// ref RFC-0006

// invariant: monotonic window index

// ref RFC-0006
