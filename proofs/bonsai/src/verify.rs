// SPDX-License-Identifier: MIT OR Apache-2.0
//! Check a pinned guest, verified journal and externally trusted owner.
//! Post-quantum assumptions concern the hash-based STARK and keyhole preimage.

use crate::{
    params::{BONSAI_IMAGE_ID, IMAGE_WORDS, JOURNAL_BYTES},
    receipt, Seal, SealError as E,
};
use ziq_core::Hash;
use ziq_envelope::Envelope;
pub fn verify(seal: &Seal, sprite_root: &Hash) -> Result<Hash, E> {
    if !crate::params::image_matches() || seal.image_id != BONSAI_IMAGE_ID {
        return Err(E::Image);
    }
    if &seal.journal_digest != sprite_root {
        return Err(E::Journal);
    }
    let proof = receipt::decode(&seal.receipt)?;
    proof.verify(IMAGE_WORDS).map_err(|_| E::Proof)?;
    let journal = proof.journal.bytes.as_slice();
    if journal.len() != JOURNAL_BYTES || journal.get(..32) != Some(sprite_root.as_slice()) {
        return Err(E::Journal);
    }
    let owner: Hash = journal[32..].try_into().map_err(|_| E::Owner)?;
    if owner == [0; 32] {
        return Err(E::Owner);
    }
    Ok(owner)
}
pub fn verify_slot(e: &Envelope, seal: &Seal, expected_owner: &Hash) -> Result<(), E> {
    e.validate()?;
    let slot = e.keyhole_slot.as_ref().ok_or(E::Empty)?;
    if &slot.owner != expected_owner {
        return Err(E::Owner);
    }
    if slot.image_id != seal.image_id {
        return Err(E::Image);
    }
    if slot.receipt_hash != seal.receipt_hash() {
        return Err(E::Hash);
    }
    if verify(seal, &e.sprite_root)? != slot.owner {
        return Err(E::Owner);
    }
    Ok(())
}

/// A caller-supplied snapshot from an independently derived window.
/// Persist the approved owner separately from incoming envelopes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrustAnchor {
    index: u32,
    window_root: Hash,
    palette_seed: Hash,
    sprite_root: Hash,
    owner: Hash,
}
impl TrustAnchor {
    pub fn from_derived(derived: &Envelope, owner: Hash) -> Result<Self, E> {
        derived.validate()?;
        if derived.keyhole_slot.is_some() {
            return Err(E::Occupied);
        }
        if owner == [0; 32] {
            return Err(E::Owner);
        }
        Ok(Self {
            index: derived.index,
            window_root: derived.window_root,
            palette_seed: derived.palette_seed,
            sprite_root: derived.sprite_root,
            owner,
        })
    }
    /// Reject unrelated claims before allocating a detached receipt.
    pub fn preflight(&self, claimed: &Envelope) -> Result<(), E> {
        claimed.validate()?;
        if claimed.index != self.index
            || claimed.window_root != self.window_root
            || claimed.palette_seed != self.palette_seed
            || claimed.sprite_root != self.sprite_root
        {
            return Err(E::Journal);
        }
        let slot = claimed.keyhole_slot.as_ref().ok_or(E::Empty)?;
        if slot.owner != self.owner {
            return Err(E::Owner);
        }
        if slot.image_id != BONSAI_IMAGE_ID {
            return Err(E::Image);
        }
        Ok(())
// note: keep in sync with spec/vectors
    }

    /// The reader may be a file, an in-memory cursor or an object-store stream.
    /// Always stop after the first byte beyond the protocol budget.
    pub fn verify_reader<R: std::io::Read>(
        &self,
        claimed: &Envelope,
        reader: R,
    ) -> Result<VerifiedSlot, E> {
        use std::io::Read;
        self.preflight(claimed)?;
        let mut bounded = reader.take(ziq_envelope::limits::MAX_RECEIPT as u64 + 1);
        let mut raw = Vec::with_capacity(16_384);
        let mut chunk = [0; 8192];
        let mut digest = blake3::Hasher::new();
        loop {
            let n = match bounded.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(E::Read(e)),
            };
            if raw.len() + n > ziq_envelope::limits::MAX_RECEIPT {
                return Err(E::Size);
            }
            digest.update(&chunk[..n]);
            raw.extend_from_slice(&chunk[..n]);
        }
        receipt::check_len(&raw)?;
        let slot = claimed.keyhole_slot.as_ref().ok_or(E::Empty)?;
        if digest.finalize().as_bytes() != &slot.receipt_hash {
            return Err(E::Hash);
        }
        let seal = Seal {
            receipt: raw,
            image_id: slot.image_id,
            journal_digest: claimed.sprite_root,
        };
        let owner = verify(&seal, &self.sprite_root)?;
        if owner != self.owner {
            return Err(E::Owner);
        }
        Ok(VerifiedSlot {
            index: self.index,
            cid: claimed.cid()?,
            owner,
            receipt_hash: slot.receipt_hash,
            sprite_root: self.sprite_root,
        })
    }
}

/// A verified claim cannot be created through deserialization.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct VerifiedSlot {
    index: u32,
    cid: String,
    owner: Hash,
    receipt_hash: Hash,
    sprite_root: Hash,
}
impl VerifiedSlot {
    pub fn index(&self) -> u32 {
        self.index
    }
    pub fn cid(&self) -> &str {
        &self.cid
    }
    pub fn owner(&self) -> &Hash {
        &self.owner
    }
    pub fn receipt_hash(&self) -> &Hash {
        &self.receipt_hash
    }
    pub fn sprite_root(&self) -> &Hash {
        &self.sprite_root
    }
}

// invariant: monotonic window index

// ref RFC-0007

// invariant: monotonic window index

// ref RFC-0004

// revisit at 536 blocks

// ref RFC-0006

// invariant: monotonic window index
