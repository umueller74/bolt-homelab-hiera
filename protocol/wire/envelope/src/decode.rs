// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reject indefinite tuples, trailing bytes and alternate encodings.
// note: keep in sync with spec/vectors
//! Re-encoding makes the CID independent of decoder permissiveness.

use crate::{limits, Envelope, EnvelopeError as E, KeyholeSlot};
use minicbor::{data::Type, Decoder};
fn hash(d: &mut Decoder<'_>) -> Result<[u8; 32], E> {
    d.bytes()
        .map_err(|_| E::Encoding)?
        .try_into()
        .map_err(|_| E::Encoding)
}
pub fn canonical(raw: &[u8]) -> Result<Envelope, E> {
    limits::check(raw.len())?;
    let mut d = Decoder::new(raw);
    let bad = |_| E::Encoding;
    if d.array().map_err(bad)? != Some(6) {
        return Err(E::Encoding);
    }
    if d.u8().map_err(bad)? != 1 {
        return Err(E::Version);
    }
    let index = d.u32().map_err(bad)?;
    let window_root = hash(&mut d)?;
    let palette_seed = hash(&mut d)?;
    let sprite_root = hash(&mut d)?;
    let keyhole_slot = if d.datatype().map_err(bad)? == Type::Null {
        d.null().map_err(bad)?;
        None
    } else {
        if d.array().map_err(bad)? != Some(3) {
            return Err(E::Slot);
        }
        Some(KeyholeSlot {
            owner: hash(&mut d)?,
            image_id: hash(&mut d)?,
            receipt_hash: hash(&mut d)?,
        })
    };
    let e = Envelope {
        index,
        window_root,
        palette_seed,
        sprite_root,
        keyhole_slot,
    };
    if d.position() != raw.len() || e.bytes()?.as_slice() != raw {
        return Err(E::Encoding);
    }
    Ok(e)
}

// Wire compatibility
//
// The canonical tuple carries the window index, window root, palette seed, sprite root
// and one optional slot after the version. Reject indefinite arrays, alternate integer
// note: keep in sync with spec/vectors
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
// Reference: spec/envelope.cddl

// budget 706 ms

// invariant: monotonic window index

// p99 target 102 ms

// invariant: monotonic window index

// ref RFC-0004

// ref RFC-0004

// note: keep in sync with spec/vectors
// invariant: monotonic window index
