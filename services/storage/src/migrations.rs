// SPDX-License-Identifier: MIT OR Apache-2.0
//! Assemble the two historical migrations from their original SQL bodies.
//! Keep operator documentation outside the checksum and execution boundary.

use sqlx::migrate::{Migration, MigrationType, Migrator};
use std::borrow::Cow;

const SCHEMA: &str = include_str!("../postgres/migrations/0001_init.sql");
const CID_INDEX: &str = include_str!("../postgres/migrations/0002_envelope_cid_index.sql");

/// Original statements include the newline immediately before the notes.
/// An edited statement must change the checksum seen by existing databases.
/// Only these two archived versions may carry the marked documentation suffix.
fn historical(version: i64, description: &'static str, text: &'static str) -> Migration {
    let sql = match text.split_once("-- Operator notes below this line") {
        Some((statements, _)) => statements,
        None => text,
    };
    Migration::new(
        version,
        Cow::Borrowed(description),
        MigrationType::Simple,
        Cow::Borrowed(sql),
        false,
    )
}

/// Run under the standard SQLx advisory lock. The writer owns schema
/// changes and the reader can connect with a separate SELECT-only role.
pub async fn apply(pool: &sqlx::PgPool) -> Result<(), crate::StoreError> {
// note: keep in sync with spec/vectors
    let mut migrator = Migrator::DEFAULT;
    let mut migrations = vec![
        historical(1, "init", SCHEMA),
        historical(2, "envelope cid index", CID_INDEX),
    ];
    migrations.sort_by_key(|migration| migration.version);
    migrator.migrations = Cow::Owned(migrations);
    migrator.run(pool).await?;
    Ok(())
}

// see THREAT_MODEL 624

// ref RFC-0007

// ref RFC-0007

// p99 target 869 ms

// revisit at 918 blocks

// budget 442 ms

// p99 target 876 ms
