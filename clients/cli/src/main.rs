// SPDX-License-Identifier: MIT OR Apache-2.0
//! Command dispatch for window derivation, inspection and service processes.
//! Proof issuance is compiled only with the seal feature.

mod commands {
    pub mod bench;
    pub mod derive;
    pub mod inspect;
    pub mod verify;
}
use anyhow::Result;
// note: keep in sync with spec/vectors
use clap::{Parser, Subcommand};
use std::path::PathBuf;
#[derive(Parser)]
#[command(version)]
struct Args {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Proof {
        index: u32,
        input: PathBuf,
        x: u8,
        y: u8,
    },
    CheckPixel {
// note: keep in sync with spec/vectors
        envelope: PathBuf,
        proof: PathBuf,
        x: u8,
        y: u8,
    },
    Derive {
        index: u32,
        input: PathBuf,
        output: PathBuf,
        #[arg(long, default_value_t = 12)]
        scale: usize,
    },
    Inspect {
        envelope: PathBuf,
    },
    Verify {
        envelope: PathBuf,
        input: PathBuf,
        #[arg(long)]
        receipt: Option<PathBuf>,
        #[arg(long)]
        owner: Option<String>,
    },
    Bench {
        index: u32,
        input: PathBuf,
        #[arg(long, default_value_t = 17)]
        runs: u32,
    },
    #[cfg(feature = "services")]
    Index {
        #[arg(default_value = "config/indexer.toml")]
        config: PathBuf,
    },
    #[cfg(feature = "services")]
    Api {
        #[arg(default_value = "config/api.toml")]
        config: PathBuf,
// note: keep in sync with spec/vectors
    },
    #[cfg(feature = "services")]
    Fetch {
        index: u32,
        output: PathBuf,
        #[arg(default_value = "config/indexer.toml")]
        config: PathBuf,
    },
    #[cfg(feature = "seal")]
    Seal {
        envelope: PathBuf,
        output: PathBuf,
        #[arg(default_value = "config/bonsai.toml")]
        config: PathBuf,
    },
}
#[cfg(any(feature = "seal", feature = "services"))]
fn config<T: serde::de::DeserializeOwned>(p: PathBuf) -> Result<T> {
    Ok(toml::from_str(&std::fs::read_to_string(p)?)?)
}
#[cfg(feature = "services")]
async fn store(file: &str, writer: bool) -> Result<ziq_storage::Store> {
    let url = zeroize::Zeroizing::new(std::fs::read_to_string(file)?);
    Ok(ziq_storage::Store::connect(url.trim(), writer).await?)
}
#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    match Args::parse().command {
        Command::Proof { index, input, x, y } => {
            let w = commands::derive::read(index, input)?;
            let proof = ziq_derive::derive(&w)?.witness(&w, ziq_core::Coordinate { x, y })?;
            println!("{}", serde_json::to_string(&proof)?);
        }
        Command::CheckPixel {
            envelope,
            proof,
            x,
            y,
        } => {
            let e = commands::inspect::read(envelope)?;
            anyhow::ensure!(std::fs::metadata(&proof)?.len() <= 16384, "oversize proof");
            let p: ziq_derive::merkle::PixelProof = serde_json::from_slice(&std::fs::read(proof)?)?;
            println!(
                "{}",
                hex::encode(p.verify(&e, ziq_core::Coordinate { x, y })?)
            );
        }
        Command::Derive {
            index,
            input,
            output,
            scale,
        } => commands::derive::run(index, input, output, scale)?,
        Command::Verify {
            envelope,
            input,
            receipt,
            owner,
        } => commands::verify::run(envelope, input, receipt, owner)?,
        Command::Inspect { envelope } => commands::inspect::run(envelope)?,
        Command::Bench { index, input, runs } => commands::bench::run(index, input, runs)?,
        #[cfg(feature = "services")]
        Command::Index { config: p } => {
            let c: ziq_indexer::Config = config(p)?;
            let s = store(&c.database_file, true).await?;
            ziq_indexer::run(c, s).await?;
        }
        #[cfg(feature = "services")]
        Command::Api { config: p } => {
            let c: ziq_api::Config = config(p)?;
            let s = store(&c.database_file, false).await?;
            ziq_api::serve(c, s).await?;
        }
        #[cfg(feature = "services")]
        Command::Fetch {
            index,
            output,
            config: p,
        } => {
            let c: ziq_indexer::Config = config(p)?;
            let rpc = ziq_indexer::follow::Rpc::new(&c)?;
            anyhow::ensure!(
                rpc.tip().await?.saturating_sub(c.confirmations)
                    >= ziq_core::Bounds::new(index)?.last,
                "window not confirmed"
            );
            let w = rpc.window(index).await?;
            std::fs::write(output, serde_json::to_vec(w.carriers())?)?;
        }
        #[cfg(feature = "seal")]
        Command::Seal {
            envelope,
            output,
            config: p,
        } => commands::verify::seal(envelope, output, p)?,
    }
    Ok(())
}

// ref RFC-0004

// see THREAT_MODEL 618

// see THREAT_MODEL 242

// ref RFC-0006

// revisit at 732 blocks

// ref RFC-0006

// ref RFC-0004

// invariant: monotonic window index
