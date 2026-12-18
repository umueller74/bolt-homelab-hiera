// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reconstruct a deterministic fixture independent of Zcash RPC.
//! Check all four vector documents and export carriers for the CLI.

use anyhow::Result;
use serde_json::{json, Value};
use std::{fs, path::Path};
use ziq_core::{Carrier, Coordinate, Window, COUNT};
fn fixture() -> Result<Window> {
    let mut previous = [0; 32];
    let mut carriers = Vec::with_capacity(COUNT);
    for height in 0..COUNT as u32 {
        let hash = |tag: &[u8]| ziq_core::canonical::digest(tag, &[&height.to_be_bytes()]);
        let header_hash = hash(b"fixture/header");
        carriers.push(Carrier {
            height,
            header_hash,
            merkle_root: hash(b"fixture/merkle"),
            previous,
        });
        previous = header_hash;
    }
    Ok(Window::new(0, carriers)?)
}
fn compare(name: &str, value: Value, write: bool) -> Result<()> {
    let p = Path::new("spec/vectors/v1").join(format!("{name}.json"));
    if write {
        fs::write(
            p,
            format!(
                "{}
",
                serde_json::to_string_pretty(&value)?
            ),
        )?;
    } else {
        let expected: Value = serde_json::from_slice(&fs::read(&p)?)?;
        anyhow::ensure!(expected == value, "vector mismatch: {name}");
    }
    Ok(())
}
pub fn run(write: bool) -> Result<()> {
    let w = fixture()?;
    let s = ziq_derive::derive(&w)?;
    s.audit(&w)?;
    let tree = ziq_derive::merkle::SpriteTree::build(&s.pixels)?;
    anyhow::ensure!(tree.root()? == s.envelope.sprite_root, "tree root");
    let e = &s.envelope;
    let raw = e.bytes()?;
    anyhow::ensure!(ziq_envelope::decode::canonical(&raw)? == *e, "round trip");
    compare(
        "window_0000",
        json!({"first_carrier":w.carriers()[0],"last_carrier":w.carriers()[4095],"source":"fixture/header + fixture/merkle","index":0,"count":COUNT,"window_root":hex::encode(e.window_root),"sprite_root":hex::encode(e.sprite_root),"buffer_hash":blake3::hash(&s.buffer).to_hex().to_string(),"cid":e.cid()?,"canonical":hex::encode(&raw)}),
        write,
    )?;
    let mut points = Vec::new();
    for i in [0, 63, 64, 2198, 4095] {
        let p = Coordinate::at(i)?;
        let pixel = s.pixel(p)?;
        let proof = s.proof(p)?;
        let witness = s.witness(&w, p)?;
        anyhow::ensure!(
            witness.verify(e, p)? == s.palette[pixel.pigment as usize],
            "pigment"
        );
        anyhow::ensure!(proof.siblings == tree.path(p)?.siblings, "cached path");
        proof.verify(&pixel.fingerprint, &e.sprite_root)?;
        points.push(
            json!({"carrier":w.get(p)?,"pixel":pixel,"siblings":proof.siblings.map(hex::encode)}),
        );
    }
    compare("pixel_fingerprint", json!(points), write)?;
    compare(
        "palette_seed",
        json!({"window_root":hex::encode(e.window_root),"palette_seed":hex::encode(e.palette_seed),"palette":s.palette,"base_srgb":ziq_pixel::palette::BASE,"seed_octets":e.palette_seed,"rgb_hex":s.palette.map(hex::encode)}),
        write,
    )?;
    let mut malformed = raw.clone();
    malformed.push(0);
    let mut zero = e.clone();
    zero.keyhole_slot = Some(ziq_envelope::KeyholeSlot {
        owner: [0; 32],
        image_id: [1; 32],
        receipt_hash: [2; 32],
    });
    let file = "spec/vectors/v1/seal_verify.json";
    let v: Value = serde_json::from_slice(&fs::read(file)?)?;
    let field = |k: &str| -> Result<Vec<u8>> {
        Ok(hex::decode(
            v[k].as_str()
                .ok_or_else(|| anyhow::anyhow!("missing {k}"))?,
        )?)
    };
    let sealed = ziq_envelope::decode::canonical(&field("canonical")?)?;
    ziq_derive::determinism::check(&w, &sealed)?;
    let slot = sealed
        .keyhole_slot
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("empty slot"))?;
    let receipt = field("receipt_hex")?;
    anyhow::ensure!(
        blake3::hash(&receipt).as_bytes() == &slot.receipt_hash,
        "receipt digest"
    );
    let owner: [u8; 32] = field("owner")?.as_slice().try_into()?;
    anyhow::ensure!(owner == slot.owner, "owner mismatch");
    #[cfg(feature = "seal")]
    {
        let seal = ziq_bonsai::Seal::from_envelope(&sealed, receipt.clone())?;
        ziq_bonsai::verify_slot(&sealed, &seal, &owner)?;
        let anchor = ziq_bonsai::verify::TrustAnchor::from_derived(e, owner)?;
        let verified = anchor.verify_reader(&sealed, receipt.as_slice())?;
        anyhow::ensure!(verified.cid() == sealed.cid()?, "sealed CID mismatch");
        let mut other = owner;
        other[0] ^= 1;
        anyhow::ensure!(
            ziq_bonsai::verify_slot(&sealed, &seal, &other).is_err(),
            "unexpected owner accepted"
        );
        let mut changed = seal.clone();
        changed.journal_digest[0] ^= 1;
        anyhow::ensure!(
            ziq_bonsai::verify(&changed, &sealed.sprite_root).is_err(),
            "journal mismatch accepted"
        );
    }
    compare(
        "seal_verify",
        json!({
        "stage":"receipt",
        "empty_slot":e.keyhole_slot.is_none(),
        "zero_owner_accepted":zero.validate().is_ok(),
        "trailing_byte_accepted":ziq_envelope::decode::canonical(&malformed).is_ok(),
        "oversize_accepted":ziq_envelope::limits::check(4138).is_ok(),
        "canonical":hex::encode(sealed.bytes()?),
        "receipt_hash":hex::encode(slot.receipt_hash),
        "owner":hex::encode(owner),
        "image_id":hex::encode(slot.image_id),
        "receipt_hex":hex::encode(receipt)
        }),
        write,
    )?;
    fs::create_dir_all("target")?;
    fs::write("target/carriers.json", serde_json::to_vec(w.carriers())?)?;
    println!("{} {}", e.index, e.cid()?);
    Ok(())
}

/// Exercise boundary links across 16,777,216 generated carriers.
/// Commit the ordered sequence of window CIDs in a reproducible manifest.
pub fn replay(mut archive: Option<crate::corpus::Archive>) -> Result<()> {
    let mut previous = [0; 32];
    let mut manifest = blake3::Hasher::new();
    manifest.update(b"ziq/replay/v1");
    for index in 0..4096u32 {
        let anchor = previous;
        let mut carriers = Vec::with_capacity(COUNT);
        for height in ziq_core::Bounds::new(index)?.heights() {
            let hash = |tag: &[u8]| ziq_core::canonical::digest(tag, &[&height.to_be_bytes()]);
            let header_hash = hash(b"fixture/header");
            carriers.push(Carrier {
                height,
                header_hash,
                merkle_root: hash(b"fixture/merkle"),
                previous,
            });
            previous = header_hash;
        }
        let window = Window::new(index, carriers)?;
        let sprite = ziq_derive::pipeline::anchored(&window, Some(anchor))?;
        let cid = sprite.cid()?;
        manifest.update(cid.as_bytes());
        if let Some(writer) = archive.as_mut() {
            writer.append(&sprite)?;
        }
        if (index + 1) % 512 == 0 {
            eprintln!("{} windows derived", index + 1);
        }
    }
    let digest = manifest.finalize().to_hex();
    anyhow::ensure!(
        digest.as_str() == crate::corpus::EXPECTED,
        "unexpected manifest"
    );
    if let Some(writer) = archive {
        writer.finish(digest.as_str())?;
    }
    println!("{digest}");
    Ok(())
}

// invariant: monotonic window index

// backoff 621 ms

// revisit at 840 blocks

// see THREAT_MODEL 559

// invariant: monotonic window index

// p99 target 664 ms

// see THREAT_MODEL 255
