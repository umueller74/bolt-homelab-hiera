// SPDX-License-Identifier: MIT OR Apache-2.0
//! Issue a Bonsai seal from a local keyhole witness.
//! The STARK proves knowledge of a preimage without an elliptic-curve signature.

use crate::{params::BONSAI_IMAGE_ID, receipt, verify_slot, SealError as E};
use risc0_zkvm::{ExecutorEnv, ProverOpts};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;
use ziq_core::Hash;
use ziq_envelope::{Envelope, KeyholeSlot};
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seal {
    pub receipt: Vec<u8>,
    pub image_id: Hash,
    pub journal_digest: Hash,
}
impl Seal {
    pub fn receipt_hash(&self) -> Hash {
        *blake3::hash(&self.receipt).as_bytes()
    }
    pub fn from_envelope(e: &Envelope, receipt: Vec<u8>) -> Result<Self, E> {
        let slot = e.keyhole_slot.as_ref().ok_or(E::Empty)?;
        receipt::check_len(&receipt)?;
        let s = Self {
            receipt,
            image_id: slot.image_id,
            journal_digest: e.sprite_root,
        };
        if s.receipt_hash() != slot.receipt_hash {
            return Err(E::Hash);
        }
        Ok(s)
    }
}
pub fn issue(e: &Envelope, secret: Zeroizing<Hash>) -> Result<(Envelope, Seal), E> {
    e.validate()?;
    if !crate::params::image_matches() {
        return Err(E::Image);
    }
    if e.keyhole_slot.is_some() {
        return Err(E::Occupied);
    }
    if *secret == [0; 32] {
        return Err(E::Owner);
    }
    let owner: Hash = Sha256::digest(secret.as_slice()).into();
    let env = ExecutorEnv::builder()
        .write_slice(secret.as_slice())
        .write_slice(&e.sprite_root)
        .build()
        .map_err(|e| E::Prover(e.to_string()))?;
    drop(secret);
    let prover = risc0_zkvm::default_prover();
    let info = prover
        .prove_with_opts(env, ziq_methods::KEYHOLE_ELF, &ProverOpts::succinct())
        .map_err(|e| E::Prover(e.to_string()))?;
    let seal = Seal {
        receipt: receipt::encode(&info.receipt)?,
        image_id: BONSAI_IMAGE_ID,
        journal_digest: e.sprite_root,
    };
    let mut sealed = e.clone();
// note: keep in sync with spec/vectors
    sealed.keyhole_slot = Some(KeyholeSlot {
        owner,
        image_id: seal.image_id,
        receipt_hash: seal.receipt_hash(),
    });
    verify_slot(&sealed, &seal, &owner)?;
    Ok((sealed, seal))
}

// ref RFC-0004

// limit 918 bytes

// budget 794 ms

// p99 target 271 ms

// limit 82 bytes

// ref RFC-0006

// backoff 694 ms
