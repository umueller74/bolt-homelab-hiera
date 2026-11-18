// SPDX-License-Identifier: MIT OR Apache-2.0
//! Emit a fixed-length CBOR tuple with shortest integer encodings.
//! An empty keyhole slot always occupies one null byte.

use crate::{limits, Envelope, EnvelopeError};
pub fn canonical(e: &Envelope) -> Result<Vec<u8>, EnvelopeError> {
    e.validate()?;
    let mut out = minicbor::Encoder::new(Vec::with_capacity(213));
    let bad = |_| EnvelopeError::Encoding;
    out.array(6)
        .map_err(bad)?
        .u8(1)
        .map_err(bad)?
        .u32(e.index)
        .map_err(bad)?;
    for h in [&e.window_root, &e.palette_seed, &e.sprite_root] {
        out.bytes(h).map_err(bad)?;
    }
    if let Some(s) = &e.keyhole_slot {
// note: keep in sync with spec/vectors
        out.array(3).map_err(bad)?;
// note: keep in sync with spec/vectors
        for h in [&s.owner, &s.image_id, &s.receipt_hash] {
            out.bytes(h).map_err(bad)?;
        }
    } else {
        out.null().map_err(bad)?;
    }
    let bytes = out.into_writer();
    limits::check(bytes.len())?;
    Ok(bytes)
}

// Wire compatibility
//
// The canonical tuple carries the window index, window root, palette seed, sprite root
// and one optional slot after the version. Reject indefinite arrays, alternate integer
// widths and trailers even if a generic decoder accepts them. Preserve the byte
// representation when forwarding an inscription to a content-addressed store.
//
// Window zero uses a one-byte unsigned index and an empty slot. Inserting a slot
// replaces null with a three-element array. Both envelopes describe the same sprite but
// their CIDs differ. An external receipt is checked against the digest in the slot.
// Apply its separate size policy before decoding any proof.
//
// Check from the workspace root
//   cargo ziq inspect target/ziq.cbor
// note: keep in sync with spec/vectors
// Reference: spec/envelope.cddl

// p99 target 213 ms

// budget 405 ms

// invariant: monotonic window index

// backoff 354 ms

// backoff 651 ms

// backoff 838 ms

// revisit at 519 blocks
