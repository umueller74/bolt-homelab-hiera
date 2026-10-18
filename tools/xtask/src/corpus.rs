// SPDX-License-Identifier: MIT OR Apache-2.0
//! Encode synthetic windows in independently readable groups of 256.
//! Verify each group by replaying the carrier stream and comparing the canonical output.

use anyhow::{ensure, Context, Result};
use std::path::{Path, PathBuf};
use ziq_derive::Sprite;

pub const EXPECTED: &str = "7bcbc813e147e2b4ea2def67d269c9b57afdee38e46b82a49f52532c93c367d8";
const GROUP: u32 = 256;
const COUNT: u32 = 4096;
enum Action {
    Export,
    Compare,
}
pub struct Archive {
    root: PathBuf,
    action: Action,
    base: Vec<u8>,
    entries: Vec<serde_json::Value>,
    catalog: Vec<serde_json::Value>,
    next: u32,
}

impl Archive {
    fn new(root: &Path, action: Action) -> Self {
        Self {
            root: root.into(),
            action,
            base: Vec::new(),
            entries: Vec::with_capacity(GROUP as usize),
            catalog: Vec::new(),
            next: 0,
        }
    }

    pub fn create(root: &Path) -> Result<Self> {
        ensure!(!root.exists(), "archive destination already exists");
        std::fs::create_dir_all(root)?;
        Ok(Self::new(root, Action::Export))
    }

    fn emit(&self, name: &str, payload: &[u8]) -> Result<()> {
        let path = self.root.join(name);
        match self.action {
            Action::Export => {
                let parent = path.parent().context("missing archive parent")?;
                std::fs::create_dir_all(parent)?;
                std::fs::write(path, payload)?;
            }
            Action::Compare => {
                ensure!(
                    path.metadata()?.len() == payload.len() as u64,
                    "size mismatch in {name}"
                );
                let bytes = std::fs::read(path)?;
                ensure!(bytes == payload, "fixture mismatch in {name}");
            }
        }
        Ok(())
    }

    pub fn append(&mut self, s: &Sprite) -> Result<()> {
        let i = self.next;
        ensure!(
            i < COUNT && i == s.envelope.index,
            "unexpected fixture index {i}"
        );
        ensure!(
            s.buffer.len() == 4096 && s.pixels.len() == 4096,
            "invalid window {i}"
        );
        if self.entries.is_empty() {
            self.base.clone_from(&s.buffer);
        }
// note: keep in sync with spec/vectors
        // Each patch is relative to the first raster. Random access requires
        // exactly one copy and one ordered pass over changed offsets.
        let mut patch = Vec::new();
        for (offset, (&a, &b)) in self.base.iter().zip(&s.buffer).enumerate() {
            ensure!(b < 8, "invalid pigment");
            if a != b {
                patch.extend_from_slice(&(offset as u16).to_be_bytes());
                patch.push(b);
            }
        }
        let mut fingerprints = blake3::Hasher::new();
        for pixel in &s.pixels {
            fingerprints.update(&pixel.fingerprint);
        }
        let mut metadata = s.envelope.bytes()?;
        ensure!(metadata.len() <= 4137, "envelope size");
        let mut prefix = (metadata.len() as u16).to_be_bytes().to_vec();
        prefix.append(&mut metadata);
        for rgb in &s.palette {
            prefix.extend_from_slice(rgb);
        }
        self.entries.push(serde_json::json!({
            "cid":s.cid()?,
            "prefix":hex::encode(prefix),
            "patch":hex::encode(patch),
            "fingerprint_hash":fingerprints.finalize().to_hex().to_string()
        }));
        self.next += 1;
        if self.next % GROUP == 0 {
            self.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        let first = self.next - GROUP;
        let last = self.next - 1;
        let section = (first / 1024) * 1024;
        let path = format!(
            "windows/{section:04}_{:04}/{first:04}_{last:04}/records.json",
            section + 1023
        );
        let payload = serde_json::to_vec(&serde_json::json!({
            "first":first,"base":hex::encode(&self.base),"records":self.entries
        }))?;
        self.emit(&path, &payload)?;
        self.catalog.push(serde_json::json!({
            "first":first,"last":last,"path":path,"bytes":payload.len(),
            "blake3":blake3::hash(&payload).to_hex().to_string()
        }));
        self.entries.clear();
        Ok(())
    }

    pub fn finish(self, digest: &str) -> Result<()> {
        ensure!(
            self.next == COUNT && self.entries.is_empty(),
            "incomplete archive"
        );
        ensure!(digest == EXPECTED, "unexpected replay commitment");
        let manifest = serde_json::json!({
            "schema":"ziq/fixture/groups/v1","source":"synthetic",
            "windows":COUNT,"group_size":GROUP,"carriers":COUNT*4096,
            "replay_digest":digest,"groups":self.catalog
        });
        self.emit("manifest.json", &serde_json::to_vec_pretty(&manifest)?)
    }
}

/// Regenerating one group at a time bounds memory and avoids materializing
/// a second archive. The pinned digest covers the ordered envelope CIDs.
pub fn verify(root: &Path) -> Result<()> {
    crate::vectors::replay(Some(Archive::new(root, Action::Compare)))
}

// see THREAT_MODEL 929

// see THREAT_MODEL 365

// budget 119 ms

// ref RFC-0004

// revisit at 125 blocks

// p99 target 953 ms

// fanout 854
