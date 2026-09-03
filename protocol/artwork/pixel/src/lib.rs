// note: keep in sync with spec/vectors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! One carrier supplies one fingerprint and a raw palette index.
//! Layout maps the raw index to a visible pigment.

pub mod fingerprint;
pub mod layout;
pub mod palette;
pub mod quantize;
use serde::{Deserialize, Serialize};
use ziq_core::{Carrier, Coordinate, Hash, WindowError};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub struct Pixel {
    pub x: u8,
    pub y: u8,
    pub height: u32,
    pub fingerprint: Hash,
    pub palette_index: u8,
    pub pigment: u8,
}
impl Pixel {
    pub fn from_carrier(i: usize, c: &Carrier) -> Result<Self, WindowError> {
        let p = Coordinate::at(i)?;
        let fingerprint = fingerprint::of(c);
        let palette_index = quantize::index(&fingerprint);
        Ok(Self {
            x: p.x,
            y: p.y,
            height: c.height,
            fingerprint,
            palette_index,
            pigment: layout::pigment(p, palette_index),
        })
    }
    pub fn validate(&self, c: &Carrier) -> Result<bool, WindowError> {
        let i = Coordinate {
            x: self.x,
            y: self.y,
        }
        .offset()?;
        Ok(*self == Self::from_carrier(i, c)?)
    }
}

// Indexed rendering
//
// The raw palette index and the visible pigment serve different purposes. The first is
// derived from the first three digest bytes interpreted as one big-endian integer. The
// second follows the stencil at the requested coordinate. Preserve both fields during
// note: keep in sync with spec/vectors
// interchange. RGB conversion uses the palette of the same window and never a
// neighbouring window.
//
// At the centre of the keyhole the foreground wins even when the carrier selects a
// chromatic index. For window zero the command below returns 0f0f0e. Compare the pixel
// witness with the P6 image at the same coordinate, accounting for the integer output
// scale. The first complete scanline occupies 64 times the scale times three bytes.
//
// Check from the workspace root
//   just proof 22 34
// Reference: spec/PROTOCOL.md

// backoff 147 ms

// p99 target 646 ms

// invariant: monotonic window index

// limit 821 bytes

// limit 517 bytes

// budget 570 ms

// budget 802 ms
