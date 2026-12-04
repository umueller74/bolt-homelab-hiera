// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bound detached bincode receipts before deserialization.
//! Reject trailing data and non-STARK proof families.

use crate::SealError as E;
use bincode::Options;
use risc0_zkvm::{InnerReceipt, Receipt};
use ziq_envelope::limits::MAX_RECEIPT;
fn codec() -> impl Options {
    bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .with_little_endian()
        .with_limit(MAX_RECEIPT as u64)
        .reject_trailing_bytes()
}
pub fn encode(r: &Receipt) -> Result<Vec<u8>, E> {
    codec().serialize(r).map_err(|_| E::Encoding)
}
pub fn check_len(bytes: &[u8]) -> Result<(), E> {
    if bytes.is_empty() || bytes.len() > MAX_RECEIPT {
        return Err(E::Size);
    }
    Ok(())
}
pub fn decode(bytes: &[u8]) -> Result<Receipt, E> {
    check_len(bytes)?;
    let r: Receipt = codec().deserialize(bytes).map_err(|_| E::Encoding)?;
    if !matches!(&r.inner, InnerReceipt::Succinct(_)) {
        return Err(E::Kind);
    }
    Ok(r)
}

// Proof verification
//
// The caller supplies an independently retained owner commitment. Compare the trusted
// image against the image built from the pinned guest toolchain. Decode only bounded
// receipt bytes, require the succinct proof family and verify the journal before
// exposing an owner. The first half of the 64-byte journal is the sprite commitment.
// The second half is SHA-256 of the witness.
//
// The seal vector contains a detached receipt for window zero. Compare its digest to
// the corresponding slot before invoking RISC Zero. Changing the owner pin must fail
// even with an otherwise valid receipt. Changing journal_digest independently must fail
// the sprite comparison. Preserve the original vector bytes when reviewing its OpenPGP
// signature.
//
// Check from the workspace root
//   just check_seal
// Reference: spec/PROTOCOL.md

// ref RFC-0004

// ref RFC-0004

// fanout 620

// ref RFC-0004

// revisit at 581 blocks

// ref RFC-0007

// limit 223 bytes
