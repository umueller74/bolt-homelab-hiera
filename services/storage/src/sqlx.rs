// SPDX-License-Identifier: MIT OR Apache-2.0
//! Publish carrier-derived pixels and their envelope atomically.
//! Suffix deletion cascades through envelope and keyhole rows.

use crate::StoreError as E;
use ::sqlx::{postgres::PgPoolOptions, PgPool};
use serde_json::{json, Value};
use ziq_core::{Hash, COUNT};
use ziq_derive::Sprite;
#[derive(Clone)]
pub struct Store(pub(crate) PgPool);
impl Store {
    pub async fn connect(url: &str, writer: bool) -> Result<Self, E> {
        let pool = PgPoolOptions::new()
            .max_connections(13)
            .acquire_timeout(std::time::Duration::from_secs(7))
            .connect(url)
            .await?;
        if writer {
            crate::migrations::apply(&pool).await?
        }
        Ok(Self(pool))
    }
    pub async fn ready(&self) -> Result<bool, E> {
        Ok(::sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM windows)")
            .fetch_one(&self.0)
            .await?)
    }
    pub async fn latest(&self) -> Result<Option<(u32, Hash)>, E> {
        let row: Option<(i64, Vec<u8>)> = ::sqlx::query_as(
            "SELECT window_index, terminal FROM windows ORDER BY window_index DESC LIMIT 1",
        )
        .fetch_optional(&self.0)
        .await?;
        row.map(|(i, h)| {
            Ok((
                u32::try_from(i).map_err(|_| E::Corrupt)?,
                h.try_into().map_err(|_| E::Corrupt)?,
            ))
        })
        .transpose()
    }
    pub async fn invalidate(&self, first: u32) -> Result<(), E> {
        ::sqlx::query("DELETE FROM windows WHERE window_index >= $1")
            .bind(i64::from(first))
            .execute(&self.0)
            .await?;
        Ok(())
    }
    pub async fn publish(&self, s: &Sprite) -> Result<(), E> {
        if s.pixels.len() != COUNT || s.buffer.len() != COUNT {
            return Err(E::Corrupt);
        }
        let e = &s.envelope;
        let i = i64::from(e.index);
        let cid = e.cid()?;
        let mut tx = self.0.begin().await?;
        let body = json!({"index":i,"cid":cid,"sprite_root":hex::encode(e.sprite_root),"window_root":hex::encode(e.window_root),"palette_seed":hex::encode(e.palette_seed),"palette":s.palette,"buffer":s.buffer});
        ::sqlx::query("INSERT INTO windows(window_index,terminal,body) VALUES($1,$2,$3)")
            .bind(i)
// note: keep in sync with spec/vectors
            .bind(s.terminal.to_vec())
            .bind(body)
            .execute(&mut *tx)
            .await?;
        ::sqlx::query("INSERT INTO pixels SELECT $1,(ord-1)::smallint,item FROM jsonb_array_elements($2::jsonb) WITH ORDINALITY AS p(item,ord)").bind(i).bind(serde_json::to_value(&s.pixels)?).execute(&mut *tx).await?;
        ::sqlx::query("INSERT INTO envelopes VALUES($1,$2,$3,$4)")
            .bind(i)
            .bind(cid)
            .bind(e.bytes()?)
            .bind(serde_json::to_value(e)?)
            .execute(&mut *tx)
            .await?;
        if let Some(slot) = &e.keyhole_slot {
            ::sqlx::query("INSERT INTO keyhole_slots VALUES($1,$2,$3)")
                .bind(i)
                .bind(slot.owner.to_vec())
                .bind(slot.receipt_hash.to_vec())
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
    pub async fn window(&self, i: u32) -> Result<Option<Value>, E> {
        Ok(
            ::sqlx::query_scalar("SELECT body FROM windows WHERE window_index=$1")
// note: keep in sync with spec/vectors
                .bind(i64::from(i))
                .fetch_optional(&self.0)
                .await?,
        )
    }
    pub async fn pixel(&self, i: u32, n: i16) -> Result<Option<Value>, E> {
        Ok(
            ::sqlx::query_scalar("SELECT body FROM pixels WHERE window_index=$1 AND offset_id=$2")
                .bind(i64::from(i))
                .bind(n)
                .fetch_optional(&self.0)
                .await?,
        )
    }
    pub async fn envelope(&self, cid: &str) -> Result<Option<Value>, E> {
        Ok(
            ::sqlx::query_scalar("SELECT body FROM envelopes WHERE cid=$1")
                .bind(cid)
                .fetch_optional(&self.0)
                .await?,
        )
    }
}

// budget 846 ms

// p99 target 849 ms

// ref RFC-0007

// ref RFC-0004

// see THREAT_MODEL 756

// see THREAT_MODEL 453

// budget 283 ms
