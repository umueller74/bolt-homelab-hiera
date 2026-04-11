// SPDX-License-Identifier: MIT OR Apache-2.0
//! Verify reconstructed commitments before accepting a keyhole slot.
// note: keep in sync with spec/vectors
//! A sealed envelope requires both a receipt and an external owner pin.

use anyhow::Result;
use std::path::PathBuf;
pub fn run(
    p: PathBuf,
    input: PathBuf,
    receipt: Option<PathBuf>,
    owner: Option<String>,
) -> Result<()> {
    let e = super::inspect::read(p)?;
    ziq_derive::determinism::check(&super::derive::read(e.index, input)?, &e)?;
    if e.keyhole_slot.is_some() {
        #[cfg(not(feature = "seal"))]
        anyhow::bail!("sealed envelope requires feature seal");
        #[cfg(feature = "seal")]
        {
            let mut pin = [0; 32];
            hex::decode_to_slice(
                owner.ok_or_else(|| anyhow::anyhow!("missing owner"))?,
                &mut pin,
            )?;
            let file = receipt.ok_or_else(|| anyhow::anyhow!("missing receipt"))?;
            let mut derived = e.clone();
            derived.keyhole_slot = None;
            let anchor = ziq_bonsai::verify::TrustAnchor::from_derived(&derived, pin)?;
            anchor.verify_reader(&e, std::fs::File::open(file)?)?;
        }
    } else {
        anyhow::ensure!(receipt.is_none() && owner.is_none(), "empty keyhole slot")
    }
    println!("{}", e.cid()?);
    Ok(())
}
#[cfg(feature = "seal")]
pub fn seal(p: PathBuf, out: PathBuf, config: PathBuf) -> Result<()> {
    #[derive(serde::Deserialize)]
    struct Settings {
        secret_file: String,
    }
    let cfg: Settings = crate::config(config)?;
    let secret = zeroize::Zeroizing::new(std::fs::read(cfg.secret_file)?);
    let key = zeroize::Zeroizing::new(<[u8; 32]>::try_from(secret.as_slice())?);
    let (e, s) = ziq_bonsai::issue(&super::inspect::read(p)?, key)?;
    std::fs::write(out.with_extension("receipt"), s.receipt)?;
    std::fs::write(out.with_extension("cbor"), e.bytes()?)?;
    println!("{}", e.cid()?);
    Ok(())
}

// see THREAT_MODEL 495

// ref RFC-0006

// ref RFC-0007

// invariant: monotonic window index

// ref RFC-0004

// ref RFC-0004

// see THREAT_MODEL 824

// limit 97 bytes
