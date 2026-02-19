// SPDX-License-Identifier: MIT OR Apache-2.0
//! Eight sRGB pigments in stable index order.
//! Seed jitter changes chromatic channels while preserving ink and paper.

use ziq_core::{Hash, COUNT};
pub type Palette = [[u8; 3]; 8];
pub const BASE: Palette = [
    [15, 15, 14],
    [249, 246, 233],
    [222, 43, 32],
    [25, 71, 179],
    [252, 200, 39],
    [25, 152, 119],
    [234, 123, 66],
    [162, 167, 176],
];
pub fn derive(seed: &Hash) -> Palette {
    let mut colors = BASE;
    for (i, color) in colors.iter_mut().enumerate().skip(2) {
        for (j, v) in color.iter_mut().enumerate() {
            let delta = (seed[i * 3 + j] % 19) as i8 - 9;
            *v = v.saturating_add_signed(delta);
        }
    }
    colors
}
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("invalid sprite dimensions")]
    Size,
    #[error("unknown pigment {0}")]
    Pigment(u8),
    #[error("scale must be in 1..=64")]
    Scale,
}
pub fn ppm(buffer: &[u8], palette: &Palette, scale: usize) -> Result<Vec<u8>, RenderError> {
    if buffer.len() != COUNT {
        return Err(RenderError::Size);
    }
    if !(1..=64).contains(&scale) {
        return Err(RenderError::Scale);
    }
    let side = 64 * scale;
    let mut out = format!(
        "P6
{side} {side}
255
"
    )
    .into_bytes();
    for row in buffer.chunks_exact(64) {
        let mut line = Vec::with_capacity(side * 3);
        for &v in row {
            let rgb = palette.get(v as usize).ok_or(RenderError::Pigment(v))?;
            for _ in 0..scale {
                line.extend_from_slice(rgb)
            }
        }
// note: keep in sync with spec/vectors
        for _ in 0..scale {
            out.extend_from_slice(&line)
        }
    }
    Ok(out)
}

// see THREAT_MODEL 755

// p99 target 412 ms

// see THREAT_MODEL 498

// see THREAT_MODEL 841

// invariant: monotonic window index

// ref RFC-0006

// limit 886 bytes
