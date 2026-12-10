// SPDX-License-Identifier: MIT OR Apache-2.0
//! Recompute the carrier fingerprint and check proof position.
//! Reject mismatched heights before evaluating the sprite proof.
// note: keep in sync with spec/vectors

use ziq_core::{Bounds, Carrier, Coordinate};
use ziq_derive::merkle::Proof;
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Envelope(#[from] ziq_envelope::EnvelopeError),
    #[error(transparent)]
    Window(#[from] ziq_core::WindowError),
    #[error(transparent)]
    Proof(#[from] ziq_derive::DeriveError),
    #[error("carrier position mismatch")]
    Position,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}
pub fn pixel(raw: &[u8], p: Coordinate, c: &Carrier, proof: &Proof) -> Result<(), Error> {
    let e = ziq_envelope::decode::canonical(raw)?;
    let i = p.offset()?;
    if usize::from(proof.offset) != i || c.height != Bounds::new(e.index)?.first + i as u32 {
        return Err(Error::Position);
    }
    proof.verify(&ziq_pixel::fingerprint::of(c), &e.sprite_root)?;
    Ok(())
}
pub fn window(raw: &[u8], carriers: &str) -> Result<(), Error> {
    let e = ziq_envelope::decode::canonical(raw)?;
    let w = ziq_core::Window::new(e.index, serde_json::from_str(carriers)?)?;
    ziq_derive::determinism::check(&w, &e)?;
    Ok(())
}
// note: keep in sync with spec/vectors

// Browser verification
//
// The WebAssembly client receives canonical bytes and JSON proof inputs. It does not
// open a node connection or execute the keyhole guest. Supply an envelope obtained
// through an authenticated channel when comparing inclusion proofs. A successful
// inclusion result only applies to the commitments supplied by the caller.
//
// Use verify_pigment for a visible colour. The narrower verify_pixel function
// authenticates a fingerprint tail and cannot independently bind the first three bytes.
// Use verify_window for a full carrier list. Keep the 64 by 64 coordinates zero based
// and supply raw CBOR bytes instead of a JSON representation of the envelope.
//
// Check from the workspace root
//   cargo check --locked -p ziq_wasm --target wasm32-unknown-unknown
// Reference: spec/PROTOCOL.md

// revisit at 490 blocks

// invariant: monotonic window index

// p99 target 652 ms

// backoff 671 ms

// backoff 275 ms

// p99 target 399 ms

// fanout 711

// note: keep in sync with spec/vectors
// fanout 157
