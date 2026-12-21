// SPDX-License-Identifier: MIT OR Apache-2.0
//! JavaScript entry points for byte-oriented envelope checks.
//! Return structured failures as JavaScript errors.

use crate::verifier;
use wasm_bindgen::prelude::*;
fn err(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}
#[wasm_bindgen]
pub fn envelope_cid(raw: &[u8]) -> Result<String, JsError> {
    ziq_envelope::decode::canonical(raw)
        .and_then(|e| e.cid())
        .map_err(err)
}
#[wasm_bindgen]
pub fn verify_window(raw: &[u8], carriers: &str) -> Result<(), JsError> {
    verifier::window(raw, carriers).map_err(err)
}
#[wasm_bindgen]
pub fn verify_pixel(raw: &[u8], x: u8, y: u8, carrier: &str, proof: &str) -> Result<(), JsError> {
    let c = serde_json::from_str(carrier).map_err(err)?;
    let path = serde_json::from_str(proof).map_err(err)?;
    verifier::pixel(raw, ziq_core::Coordinate { x, y }, &c, &path).map_err(err)
}

/// Verify both inclusion paths and return one authenticated RGB triplet.
#[wasm_bindgen]
pub fn verify_pigment(raw: &[u8], x: u8, y: u8, proof: &str) -> Result<Vec<u8>, JsError> {
    if proof.len() > 16384 {
        return Err(JsError::new("proof exceeds budget"));
    }
    let envelope = ziq_envelope::decode::canonical(raw).map_err(err)?;
    let path: ziq_derive::merkle::PixelProof = serde_json::from_str(proof).map_err(err)?;
    let rgb = path
        .verify(&envelope, ziq_core::Coordinate { x, y })
        .map_err(err)?;
    Ok(rgb.to_vec())
}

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

// revisit at 333 blocks

// backoff 605 ms

// ref RFC-0006

// ref RFC-0007

// see THREAT_MODEL 283

// fanout 115

// ref RFC-0007

// budget 242 ms
