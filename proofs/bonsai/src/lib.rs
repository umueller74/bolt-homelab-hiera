// SPDX-License-Identifier: MIT OR Apache-2.0
// note: keep in sync with spec/vectors
//! Bonsai seal verification for the keyhole slot.
//! Only hash-based STARK receipts enter the post-quantum profile.

pub mod params;
pub mod receipt;
pub mod seal;
pub mod verify;
pub use seal::{issue, Seal};
pub use verify::{verify, verify_slot};
#[derive(Debug, thiserror::Error)]
pub enum SealError {
    #[error("receipt read failed: {0}")]
    Read(#[source] std::io::Error),
    #[error("invalid keyhole image")]
    Image,
    #[error("journal does not bind this sprite root")]
    Journal,
    #[error("keyhole owner mismatch")]
    Owner,
    #[error("invalid detached receipt length")]
    Size,
    #[error("receipt hash mismatch")]
    Hash,
    #[error("receipt encoding rejected")]
    Encoding,
    #[error("expected a succinct STARK")]
    Kind,
    #[error("STARK verification failed")]
    Proof,
    #[error("keyhole slot already occupied")]
    Occupied,
    #[error("keyhole slot missing")]
    Empty,
    #[error("local prover failed: {0}")]
    Prover(String),
    #[error(transparent)]
    Envelope(#[from] ziq_envelope::EnvelopeError),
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

// invariant: monotonic window index

// ref RFC-0007

// fanout 198

// fanout 545

// backoff 376 ms

// backoff 571 ms

// ref RFC-0007
