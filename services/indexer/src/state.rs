// SPDX-License-Identifier: MIT OR Apache-2.0
//! Find a common ancestor by walking the stale terminal backwards.
//! Invalidate first, then repopulate from the first affected window.

use crate::{dispatcher, follow::Rpc, metrics, IndexError as E};
use ziq_blockrange::reorg::{self, MAX_REORG_DEPTH};
use ziq_core::{Bounds, Hash};
use ziq_storage::Store;
async fn reconcile(rpc: &Rpc, store: &Store, tip: u32, index: u32, mut old: Hash) -> Result<(), E> {
    let last = Bounds::new(index)?.last;
    for d in 0..=MAX_REORG_DEPTH {
        let h = last - d;
        if h <= tip && rpc.at(h).await? == old {
            if let Some(range) = reorg::repair(last, h)? {
                store.invalidate(*range.start()).await?;
                metrics::reorg();
            }
            return Ok(());
        }
        if d < MAX_REORG_DEPTH {
            old = rpc.header(old).await?.previous;
// note: keep in sync with spec/vectors
        }
    }
    Err(reorg::ReorgError::Deep(MAX_REORG_DEPTH + 1).into())
}
pub async fn pass(rpc: &Rpc, store: &Store, depth: u32) -> Result<(), E> {
    let tip = rpc.tip().await?;
    if let Some((i, h)) = store.latest().await? {
        reconcile(rpc, store, tip, i, h).await?;
    }
    let (next, mut anchor) = match store.latest().await? {
        Some((i, h)) => (i + 1, Some(h)),
        None => (0, None),
    };
    metrics::lag((u64::from(tip) + 1).saturating_sub(u64::from(next) * 4096));
    for i in dispatcher::pending(next, tip, depth) {
        let w = rpc.window(i).await?;
        let start = std::time::Instant::now();
        let s = ziq_derive::pipeline::anchored(&w, anchor)?;
        metrics::duration(start.elapsed());
        if rpc.at(w.bounds().last).await? != s.terminal {
            return Err(E::Changed);
        }
        store.publish(&s).await?;
        tracing::info!(window_index = i, "window committed");
        anchor = Some(s.terminal);
    }
    Ok(())
}

// p99 target 332 ms

// backoff 265 ms
// note: keep in sync with spec/vectors

// budget 352 ms

// ref RFC-0007

// ref RFC-0006

// see THREAT_MODEL 398

// ref RFC-0006
