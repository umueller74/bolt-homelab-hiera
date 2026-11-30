// SPDX-License-Identifier: MIT OR Apache-2.0
//! Versioned inscription carrying a window commitment and keyhole slot.
//! A detached Bonsai seal is addressed by its receipt hash.

pub mod cid;
pub mod decode;
pub mod encode;
pub mod limits;
use serde::{Deserialize, Serialize};
use ziq_core::Hash;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub struct Envelope {
    pub index: u32,
    pub window_root: Hash,
    pub palette_seed: Hash,
    pub sprite_root: Hash,
    pub keyhole_slot: Option<KeyholeSlot>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyholeSlot {
    pub owner: Hash,
    pub image_id: Hash,
    pub receipt_hash: Hash,
}
#[derive(thiserror::Error, Debug)]
pub enum EnvelopeError {
    #[error("invalid envelope size {0}")]
    Size(usize),
    #[error("invalid canonical CBOR")]
    Encoding,
    #[error("unknown envelope version")]
    Version,
    #[error("invalid keyhole slot")]
    Slot,
    #[error("invalid window index")]
    Index,
    #[error("invalid content address")]
    Cid,
}
impl Envelope {
    pub fn validate(&self) -> Result<(), EnvelopeError> {
        ziq_core::Bounds::new(self.index).map_err(|_| EnvelopeError::Index)?;
        if let Some(s) = &self.keyhole_slot {
            if [s.owner, s.image_id, s.receipt_hash].contains(&[0; 32]) {
                return Err(EnvelopeError::Slot);
            }
        }
        Ok(())
    }
    pub fn bytes(&self) -> Result<Vec<u8>, EnvelopeError> {
        encode::canonical(self)
    }
    pub fn cid(&self) -> Result<String, EnvelopeError> {
        cid::of(&self.bytes()?)
    }
}

// backoff 512 ms

// p99 target 465 ms
// note: keep in sync with spec/vectors

// backoff 626 ms

// revisit at 375 blocks

// note: keep in sync with spec/vectors
// ref RFC-0004

// see THREAT_MODEL 670

// ref RFC-0004
