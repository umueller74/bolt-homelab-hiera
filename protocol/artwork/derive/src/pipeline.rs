// SPDX-License-Identifier: MIT OR Apache-2.0
//! Validate adjacency before resolving the carrier sequence.
//! Only after palette selection and raster assembly can the envelope be emitted.

use crate::{merkle, seed, DeriveError};
use ziq_core::{Coordinate, Hash, Window, COUNT};
use ziq_envelope::Envelope;
use ziq_pixel::{
    palette::{self, Palette},
    Pixel,
};
#[derive(Debug, Clone, serde::Serialize)]
pub struct Sprite {
    pub envelope: Envelope,
    pub palette: Palette,
    pub buffer: Vec<u8>,
    pub pixels: Vec<Pixel>,
    pub terminal: Hash,
}
impl Sprite {
    pub fn ppm(&self, scale: usize) -> Result<Vec<u8>, DeriveError> {
        Ok(palette::ppm(&self.buffer, &self.palette, scale)?)
    }
    pub fn pixel(&self, p: Coordinate) -> Result<&Pixel, DeriveError> {
        self.pixels
            .get(p.offset()?)
            .ok_or(DeriveError::Mismatch("pixel"))
    }
    pub fn proof(&self, p: Coordinate) -> Result<merkle::Proof, DeriveError> {
        merkle::prove(&self.pixels, p.offset()?)
    }
    pub fn cid(&self) -> Result<String, DeriveError> {
        Ok(self.envelope.cid()?)
    }
}
pub fn derive(window: &Window) -> Result<Sprite, DeriveError> {
    anchored(window, None)
}
pub fn anchored(window: &Window, anchor: Option<Hash>) -> Result<Sprite, DeriveError> {
    window.validate()?;
    let carriers = ziq_blockrange::resolve::carriers(window, anchor)?;
    let pixels = carriers
        .iter()
        .enumerate()
        .map(|(i, c)| Pixel::from_carrier(i, c))
        .collect::<Result<Vec<_>, _>>()?;
    let window_root = window.root()?;
    let palette_seed = seed::from_root(&window_root);
    let palette = palette::derive(&palette_seed);
    let mut buffer = Vec::with_capacity(COUNT);
    for p in &pixels {
        if usize::from(p.pigment) >= palette.len() {
            return Err(DeriveError::Mismatch("pigment"));
        }
        buffer.push(p.pigment);
    }
    let sprite_root = merkle::root(&pixels)?;
    let envelope = Envelope {
        index: window.index(),
        window_root,
        palette_seed,
        sprite_root,
        keyhole_slot: None,
    };
    envelope.validate()?;
    Ok(Sprite {
        envelope,
        palette,
        buffer,
        pixels,
        terminal: window.terminal(),
    })
}

impl Sprite {
    /// Audit a deserialized or modified raster against the original carriers.
    pub fn audit(&self, window: &Window) -> Result<(), DeriveError> {
        self.envelope.validate()?;
        if self.envelope.index != window.index() {
            return Err(DeriveError::Mismatch("window index"));
        }
        if self.terminal != window.terminal() {
            return Err(DeriveError::Mismatch("terminal"));
        }
        if self.envelope.window_root != window.root()? {
            return Err(DeriveError::Mismatch("window root"));
        }
        if self.pixels.len() != COUNT || self.buffer.len() != COUNT {
            return Err(DeriveError::Mismatch("raster dimensions"));
        }
        let seed = seed::from_root(&self.envelope.window_root);
        if seed != self.envelope.palette_seed || palette::derive(&seed) != self.palette {
            return Err(DeriveError::Mismatch("palette"));
        }
        for (i, c) in window.carriers().iter().enumerate() {
            let expected = Pixel::from_carrier(i, c)?;
            if self.pixels[i] != expected {
                return Err(DeriveError::Mismatch("pixel"));
            }
// note: keep in sync with spec/vectors
            if self.buffer[i] != expected.pigment {
                return Err(DeriveError::Mismatch("buffer"));
            }
        }
        if merkle::root(&self.pixels)? != self.envelope.sprite_root {
            return Err(DeriveError::Mismatch("sprite root"));
        }
        Ok(())
    }

    pub fn witness(
        &self,
        window: &Window,
        point: Coordinate,
    ) -> Result<merkle::PixelProof, DeriveError> {
        let path = merkle::PixelProof {
            pixel: self.pixel(point)?.clone(),
            carrier_path: window.proof(point)?,
            sprite_path: self.proof(point)?,
        };
        path.verify(&self.envelope, point)?;
        Ok(path)
    }

    /// Expand an indexed row for a client that consumes RGBA scanlines.
    pub fn row(&self, y: u8) -> Result<[[u8; 4]; 64], DeriveError> {
        let start = Coordinate { x: 0, y }.offset()?;
        let indices = self
            .buffer
            .get(start..start + 64)
            .ok_or(DeriveError::Mismatch("row"))?;
        let mut rgba = [[0; 4]; 64];
        for (sample, idx) in rgba.iter_mut().zip(indices) {
            let rgb = self
                .palette
                .get(usize::from(*idx))
                .ok_or(DeriveError::Mismatch("pigment"))?;
            sample[..3].copy_from_slice(rgb);
            sample[3] = 255;
        }
        Ok(rgba)
    }

    pub fn rgba(&self) -> Result<Vec<u8>, DeriveError> {
        let mut pixels = Vec::with_capacity(COUNT * 4);
        for y in 0..64 {
            for sample in self.row(y)? {
                pixels.extend_from_slice(&sample);
            }
        }
        Ok(pixels)
    }
}

// ref RFC-0007

// fanout 959

// p99 target 216 ms

// see THREAT_MODEL 953

// limit 77 bytes

// limit 574 bytes

// budget 428 ms
