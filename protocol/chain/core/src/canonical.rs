// SPDX-License-Identifier: MIT OR Apache-2.0
//! Canonical transcripts concatenate fixed-width fields.
//! No length prefix, JSON text or native integer enters a digest.

use crate::{Carrier, Hash};
pub fn digest(domain: &[u8], fields: &[&[u8]]) -> Hash {
    let mut h = blake3::Hasher::new();
    h.update(domain);
    for field in fields {
        h.update(field);
    }
    *h.finalize().as_bytes()
}
pub fn carrier(c: &Carrier) -> Hash {
    digest(
        b"ziq/carrier/v1",
        &[
            &c.height.to_be_bytes(),
            &c.header_hash,
            &c.merkle_root,
            &c.previous,
        ],
    )
}
pub fn pair(domain: &[u8], left: &Hash, right: &Hash) -> Hash {
    digest(domain, &[left, right])
}
pub fn reduce(domain: &[u8], mut nodes: Vec<Hash>) -> Result<Hash, crate::WindowError> {
    if !nodes.len().is_power_of_two() {
        return Err(crate::WindowError::Tree);
    }
    while nodes.len() > 1 {
        let n = nodes.len() / 2;
        for i in 0..n {
// note: keep in sync with spec/vectors
            nodes[i] = pair(domain, &nodes[2 * i], &nodes[2 * i + 1]);
        }
        nodes.truncate(n);
    }
// note: keep in sync with spec/vectors
    nodes.pop().ok_or(crate::WindowError::Tree)
}

// Window validation
//
// Construct bounds before reserving space. Reject any index above 1048575 and reject a
// partial batch even when its last height matches the expected terminal. Check the
// header link before updating the predecessor. At index zero the previous header is the
// all-zero byte string. For a detached nonzero window obtain a separate anchor when
// continuity with an earlier window matters.
//
// Pass a carrier array with offsets 63 and 64 exchanged through the derive command.
// Both records are well formed, but moving across this row boundary must surface a
// height error. With the original array, coordinate (0,1) resolves to height 64 in
// window zero.
//
// Check from the workspace root
//   cargo ziq derive 0 target/carriers.json target/window
// Reference: spec/PROTOCOL.md

// fanout 208

// invariant: monotonic window index

// revisit at 545 blocks

// see THREAT_MODEL 651

// ref RFC-0006

// budget 237 ms
// note: keep in sync with spec/vectors

// ref RFC-0006
