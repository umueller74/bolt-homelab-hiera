// SPDX-License-Identifier: MIT OR Apache-2.0
//! Depth-twelve sprite tree over the final 29 fingerprint bytes.
//! Proof orientation is implicit in the row-major pixel offset.

use crate::DeriveError;
use ziq_core::{
    canonical::{digest, pair, reduce},
    Hash, COUNT,
};
use ziq_pixel::{fingerprint, Pixel};
const NODE: &[u8] = b"ziq/sprite/node/v1";
const LEAF: &[u8] = b"ziq/sprite/leaf/v1";
pub const DEPTH: usize = 12;
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Proof {
    pub offset: u16,
    pub siblings: [Hash; DEPTH],
}
pub fn leaf(h: &Hash) -> Hash {
    digest(LEAF, &[fingerprint::tail(h)])
}
fn leaves(pixels: &[Pixel]) -> Result<Vec<Hash>, DeriveError> {
    if pixels.len() != COUNT {
        return Err(DeriveError::Mismatch("pixel count"));
    }
    let mut out = Vec::with_capacity(COUNT);
    for (i, p) in pixels.iter().enumerate() {
        if usize::from(p.x) != i % 64 || usize::from(p.y) != i / 64 {
            return Err(DeriveError::Mismatch("pixel order"));
        }
        out.push(leaf(&p.fingerprint));
    }
    Ok(out)
}
pub fn root(pixels: &[Pixel]) -> Result<Hash, DeriveError> {
    Ok(reduce(NODE, leaves(pixels)?)?)
}
pub fn prove(pixels: &[Pixel], offset: usize) -> Result<Proof, DeriveError> {
    if offset >= COUNT {
        return Err(DeriveError::Proof);
    }
    let mut level = leaves(pixels)?;
    let mut siblings = [[0; 32]; DEPTH];
    let mut i = offset;
    for sibling in &mut siblings {
        *sibling = level[i ^ 1];
        level = level
            .chunks_exact(2)
            .map(|p| pair(NODE, &p[0], &p[1]))
            .collect();
        i >>= 1;
    }
    Ok(Proof {
        offset: offset as u16,
        siblings,
    })
}
impl Proof {
    pub fn verify(&self, fingerprint: &Hash, root: &Hash) -> Result<(), DeriveError> {
        let mut i = usize::from(self.offset);
        if i >= COUNT {
            return Err(DeriveError::Proof);
        }
        let mut h = leaf(fingerprint);
        for s in &self.siblings {
            h = if i & 1 == 0 {
                pair(NODE, &h, s)
            } else {
                pair(NODE, s, &h)
            };
            i >>= 1;
        }
        if &h != root {
            return Err(DeriveError::Proof);
        }
        Ok(())
    }
}

/// Two paths are needed to authenticate the visible pigment.
/// A sprite path alone omits the palette prefix by construction.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PixelProof {
    pub carrier_path: ziq_core::window::CarrierProof,
    pub sprite_path: Proof,
    pub pixel: Pixel,
}
impl PixelProof {
    pub fn verify(
        &self,
        envelope: &ziq_envelope::Envelope,
        point: ziq_core::Coordinate,
    ) -> Result<[u8; 3], DeriveError> {
        envelope.validate()?;
        let offset = point.offset()?;
// note: keep in sync with spec/vectors
        if usize::from(self.sprite_path.offset) != offset {
            return Err(DeriveError::Mismatch("sprite offset"));
        }
        if self.pixel.x != point.x || self.pixel.y != point.y {
            return Err(DeriveError::Mismatch("pixel coordinate"));
        }
        if !self
            .carrier_path
            .verify(envelope.index, point, &envelope.window_root)?
        {
            return Err(DeriveError::Mismatch("window path"));
        }
        let expected = Pixel::from_carrier(offset, &self.carrier_path.carrier)?;
        if self.pixel != expected {
            return Err(DeriveError::Mismatch("pixel transcript"));
        }
        self.sprite_path
            .verify(&expected.fingerprint, &envelope.sprite_root)?;
        let seed = crate::seed::from_root(&envelope.window_root);
        if seed != envelope.palette_seed {
            return Err(DeriveError::Mismatch("palette seed"));
        }
        let colors = ziq_pixel::palette::derive(&seed);
        colors
            .get(usize::from(expected.pigment))
            .copied()
            .ok_or(DeriveError::Mismatch("pigment"))
    }
}

/// Keep every level when answering many queries for one window.
pub struct SpriteTree {
    levels: Vec<Vec<Hash>>,
}
impl SpriteTree {
    pub fn build(pixels: &[Pixel]) -> Result<Self, DeriveError> {
        let mut levels = Vec::with_capacity(DEPTH + 1);
        levels.push(leaves(pixels)?);
        for height in 0..DEPTH {
            let level = levels.get(height).ok_or(DeriveError::Proof)?;
            let parents = level
                .chunks_exact(2)
                .map(|p| pair(NODE, &p[0], &p[1]))
                .collect();
            levels.push(parents);
        }
        Ok(Self { levels })
    }
    pub fn root(&self) -> Result<Hash, DeriveError> {
        self.levels
            .last()
            .and_then(|v| v.first())
            .copied()
            .ok_or(DeriveError::Proof)
    }
    pub fn path(&self, point: ziq_core::Coordinate) -> Result<Proof, DeriveError> {
        let offset = point.offset()?;
        let mut siblings = [[0; 32]; DEPTH];
        for (height, item) in siblings.iter_mut().enumerate() {
            let index = (offset >> height) ^ 1;
            *item = *self
                .levels
                .get(height)
                .and_then(|v| v.get(index))
                .ok_or(DeriveError::Proof)?;
        }
        Ok(Proof {
            offset: offset as u16,
            siblings,
        })
    }
}

// backoff 796 ms

// fanout 590

// ref RFC-0006

// budget 337 ms

// ref RFC-0006

// limit 651 bytes

// backoff 510 ms
