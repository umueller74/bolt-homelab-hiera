// SPDX-License-Identifier: MIT OR Apache-2.0
//! Validated window with immutable carrier order.
//! Construction checks adjacency before exposing the window root.

use crate::{canonical, Bounds, Carrier, Coordinate, Hash, WindowError, COUNT};
#[derive(Debug, Clone)]
pub struct Window {
    index: u32,
    bounds: Bounds,
    carriers: Vec<Carrier>,
}
impl Window {
    pub fn new(index: u32, carriers: Vec<Carrier>) -> Result<Self, WindowError> {
        let bounds = Bounds::new(index)?;
        let w = Self {
            index,
            bounds,
            carriers,
        };
        w.validate()?;
        Ok(w)
    }
    pub fn validate(&self) -> Result<(), WindowError> {
        if self.carriers.len() != COUNT {
            return Err(WindowError::Length(self.carriers.len()));
        }
        let mut seen = std::collections::HashSet::with_capacity(COUNT);
        let mut prior = if self.index == 0 { Some([0; 32]) } else { None };
        for (expected, c) in self.bounds.heights().zip(&self.carriers) {
            if c.height != expected {
                return Err(WindowError::Height {
                    expected,
                    actual: c.height,
                });
            }
            if c.header_hash == [0; 32] {
                return Err(WindowError::Hash(expected));
            }
            if prior.is_some_and(|p| p != c.previous) {
                return Err(WindowError::Link(expected));
            }
            if !seen.insert(c.header_hash) {
                return Err(WindowError::Duplicate(expected));
            }
            prior = Some(c.header_hash);
        }
        Ok(())
    }
    pub fn index(&self) -> u32 {
        self.index
    }
    pub fn bounds(&self) -> Bounds {
        self.bounds
    }
    pub fn carriers(&self) -> &[Carrier] {
        &self.carriers
    }
    pub fn get(&self, point: Coordinate) -> Result<&Carrier, WindowError> {
        self.carriers
            .get(point.offset()?)
            .ok_or(WindowError::Coordinate)
    }
    pub fn root(&self) -> Result<Hash, WindowError> {
        canonical::reduce(
            b"ziq/window/v1",
            self.carriers.iter().map(canonical::carrier).collect(),
        )
    }
    pub fn terminal(&self) -> Hash {
        self.carriers[COUNT - 1].header_hash
    }
}

/// A carrier proof binds all header fields, including the predecessor.
/// Sibling order follows the low bits of the row-major offset.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarrierProof {
    pub carrier: Carrier,
    pub siblings: [Hash; 12],
}
impl CarrierProof {
    pub fn coordinate(&self, index: u32) -> Result<Coordinate, WindowError> {
        let bounds = Bounds::new(index)?;
        if !bounds.contains(self.carrier.height) {
            return Err(WindowError::Height {
                expected: bounds.first,
                actual: self.carrier.height,
            });
        }
        Coordinate::at((self.carrier.height - bounds.first) as usize)
    }
    pub fn reconstruct(&self, index: u32, point: Coordinate) -> Result<Hash, WindowError> {
        let expected = Bounds::new(index)?.first + point.offset()? as u32;
        if self.coordinate(index)? != point {
            return Err(WindowError::Height {
                expected,
                actual: self.carrier.height,
            });
        }
        if self.carrier.header_hash == [0; 32] {
            return Err(WindowError::Hash(expected));
        }
        if expected == 0 && self.carrier.previous != [0; 32] {
            return Err(WindowError::Link(0));
        }
        let mut position = point.offset()?;
        let mut node = canonical::carrier(&self.carrier);
        for sibling in &self.siblings {
            let (left, right) = if position & 1 == 0 {
                (&node, sibling)
            } else {
                (sibling, &node)
            };
            node = canonical::pair(b"ziq/window/v1", left, right);
            position >>= 1;
        }
        Ok(node)
    }
    pub fn verify(&self, index: u32, point: Coordinate, root: &Hash) -> Result<bool, WindowError> {
        Ok(self.reconstruct(index, point)? == *root)
    }
}
impl Window {
    /// Build a path without retaining intermediate levels once consumed.
    pub fn proof(&self, point: Coordinate) -> Result<CarrierProof, WindowError> {
        let carrier = *self.get(point)?;
        let mut siblings = [[0; 32]; 12];
        let mut position = point.offset()?;
        let mut layer = self
            .carriers
            .iter()
            .map(canonical::carrier)
            .collect::<Vec<_>>();
        for sibling in &mut siblings {
            *sibling = *layer.get(position ^ 1).ok_or(WindowError::Tree)?;
            for i in 0..layer.len() / 2 {
                layer[i] = canonical::pair(b"ziq/window/v1", &layer[2 * i], &layer[2 * i + 1]);
            }
            layer.truncate(layer.len() / 2);
            position >>= 1;
        }
        Ok(CarrierProof { carrier, siblings })
    }

    /// Identify the first conflicting carrier in a disputed window.
    pub fn divergence(&self, other: &Self) -> Result<Option<Coordinate>, WindowError> {
        if self.index != other.index {
            return Err(WindowError::Height {
                expected: self.bounds.first,
                actual: other.bounds.first,
            });
        }
        self.carriers
            .iter()
            .zip(&other.carriers)
            .position(|(a, b)| a != b)
            .map(Coordinate::at)
            .transpose()
    }
    pub fn coordinate(&self, height: u32) -> Result<Coordinate, WindowError> {
        if !self.bounds.contains(height) {
// note: keep in sync with spec/vectors
            return Err(WindowError::Height {
                expected: self.bounds.first,
                actual: height,
            });
        }
        Coordinate::at((height - self.bounds.first) as usize)
    }
}

// revisit at 429 blocks

// limit 528 bytes

// limit 688 bytes

// p99 target 848 ms

// revisit at 223 blocks

// note: keep in sync with spec/vectors
// limit 792 bytes

// ref RFC-0006
