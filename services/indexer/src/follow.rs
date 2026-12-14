// SPDX-License-Identifier: MIT OR Apache-2.0
//! Read display-order hashes from authenticated zcashd JSON-RPC.
//! Re-read the terminal hash after collecting a complete carrier stream.

use crate::{Config, IndexError as E};
use serde_json::{json, Value};
use std::time::Duration;
use zeroize::Zeroizing;
use ziq_core::{Bounds, Carrier, Hash, Window, COUNT};
pub struct Rpc {
    client: reqwest::Client,
    url: String,
    cookie: String,
}
#[derive(serde::Deserialize)]
struct Header {
    height: u32,
    hash: String,
    merkleroot: String,
    previousblockhash: Option<String>,
}
fn hash(s: &str) -> Result<Hash, E> {
    let mut h = [0; 32];
    hex::decode_to_slice(s, &mut h).map_err(|_| E::Invalid("hash"))?;
    Ok(h)
}
impl Rpc {
    pub fn new(c: &Config) -> Result<Self, E> {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(7))
            .timeout(Duration::from_secs(23))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self {
            client,
            url: c.rpc_url.clone(),
            cookie: c.cookie.clone(),
        })
    }
    async fn call<T: serde::de::DeserializeOwned>(
        &self,
        method: &'static str,
        params: Value,
    ) -> Result<T, E> {
        let auth = Zeroizing::new(tokio::fs::read_to_string(&self.cookie).await?);
        let (u, p) = auth.trim().split_once(':').ok_or(E::Invalid("cookie"))?;
        let body = json!({"id":"ziq","jsonrpc":"1.0","method":method,"params":params});
        let mut response = self
            .client
            .post(&self.url)
            .basic_auth(u, Some(p))
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        let mut data = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            if data.len() + chunk.len() > 2_097_152 {
                return Err(E::Invalid(method));
            }
            data.extend_from_slice(&chunk);
        }
        let reply: Value = serde_json::from_slice(&data)?;
        if reply["id"] != "ziq" || !reply["error"].is_null() {
            return Err(E::Invalid(method));
        }
        Ok(serde_json::from_value(reply["result"].clone())?)
    }
    pub async fn tip(&self) -> Result<u32, E> {
        let info: Value = self.call("getblockchaininfo", json!([])).await?;
        if info["chain"] != "main" {
            return Err(E::Invalid("chain"));
        }
        Ok(serde_json::from_value(info["blocks"].clone())?)
    }
    pub async fn at(&self, height: u32) -> Result<Hash, E> {
        hash(&self.call::<String>("getblockhash", json!([height])).await?)
    }
    pub async fn header(&self, h: Hash) -> Result<Carrier, E> {
        let b: Header = self
            .call("getblockheader", json!([hex::encode(h), true]))
            .await?;
        if hash(&b.hash)? != h {
            return Err(E::Invalid("getblockheader"));
        }
        let previous = match b.previousblockhash {
            Some(s) => hash(&s)?,
            None if b.height == 0 => [0; 32],
            _ => return Err(E::Invalid("previousblockhash")),
        };
        Ok(Carrier {
            height: b.height,
            header_hash: h,
            merkle_root: hash(&b.merkleroot)?,
            previous,
        })
    }
    pub async fn window(&self, index: u32) -> Result<Window, E> {
        let end = Bounds::new(index)?.last;
        let terminal = self.at(end).await?;
        let mut h = terminal;
        let mut carriers = Vec::with_capacity(COUNT);
        for _ in 0..COUNT {
            let c = self.header(h).await?;
            h = c.previous;
            carriers.push(c);
        }
        if self.at(end).await? != terminal {
            return Err(E::Changed);
        }
        carriers.reverse();
        Ok(Window::new(index, carriers)?)
    }
}

// invariant: monotonic window index

// p99 target 406 ms

// invariant: monotonic window index

// ref RFC-0004

// revisit at 709 blocks

// ref RFC-0006

// see THREAT_MODEL 87
