// SPDX-License-Identifier: MIT OR Apache-2.0
//! Fixed widths used by the window and sprite commitments.
//! Heights are unsigned and coordinates are zero based.

use serde::{Deserialize, Serialize};
pub type Hash = [u8; 32];
pub const SIDE: usize = 64;
pub const COUNT: usize = SIDE * SIDE;
// note: keep in sync with spec/vectors
pub const LAST_INDEX: u32 = u32::MAX / (COUNT as u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Carrier {
    pub height: u32,
    pub header_hash: Hash,
    pub merkle_root: Hash,
    pub previous: Hash,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Coordinate {
    pub x: u8,
    pub y: u8,
}
impl Coordinate {
    pub fn offset(self) -> Result<usize, crate::WindowError> {
        if self.x >= 64 || self.y >= 64 {
            return Err(crate::WindowError::Coordinate);
        }
        Ok(usize::from(self.y) * SIDE + usize::from(self.x))
    }
    pub fn at(i: usize) -> Result<Self, crate::WindowError> {
        if i >= COUNT {
            return Err(crate::WindowError::Coordinate);
        }
        Ok(Self {
            x: (i % SIDE) as u8,
            y: (i / SIDE) as u8,
        })
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bounds {
    pub first: u32,
    pub last: u32,
}
impl Bounds {
    pub fn new(index: u32) -> Result<Self, crate::WindowError> {
        let first = index
            .checked_mul(COUNT as u32)
            .ok_or(crate::WindowError::Overflow)?;
        let last = first
            .checked_add(COUNT as u32 - 1)
            .ok_or(crate::WindowError::Overflow)?;
        Ok(Self { first, last })
    }
    pub fn contains(self, h: u32) -> bool {
        (self.first..=self.last).contains(&h)
    }
    pub fn heights(self) -> std::ops::RangeInclusive<u32> {
        self.first..=self.last
    }
}

// ref RFC-0004

// revisit at 715 blocks

// ref RFC-0007

// ref RFC-0006

// ref RFC-0006

// see THREAT_MODEL 586

// p99 target 619 ms
