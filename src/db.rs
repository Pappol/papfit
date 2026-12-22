use std::{collections::HashSet, path::Path, time::Duration};

use anyhow::{Context, Result};
use sqlx::{
    SqlitePool,
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};

use crate::backup::{self, Kind};

pub static MIGRATOR: Migrator = sqlx::migrate!();

pub fn options(path: &Path) -> SqliteConnectOptions {
    SqliteConnectOptions::new()
        .filename(path)
        .journal_mode(SqliteJournalMode::Wal)
        // FULL keeps the latest entries safe if the Pi loses power. Papfit writes too little for
        // the extra syncs to matter.
        .synchronous(SqliteSynchronous::Full)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5))
}

pub async fn open(path: &Path) -> Result<SqlitePool> {
    SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(options(path).create_if_missing(true))
        .await
        .with_context(|| format!("cannot open the database at {}", path.display()))
}

/// Applies pending migrations, taking a backup first if the database already holds data.
pub async fn migrate(pool: &SqlitePool, migrator: &Migrator, backup_dir: &Path) -> Result<()> {
    if has_pending(pool, migrator).await? && has_tables(pool).await? {
        let backup = backup::create(pool, backup_dir, Kind::PreMigration).await?;
        tracing::info!(backup = %backup.path.display(), "backed up before migrating");
    }
    migrator.run(pool).await.context(
        "cannot migrate the database; if this is an older version of Papfit, \
         restore the backup made before the update",
    )
}

async fn has_tables(pool: &SqlitePool) -> Result<bool> {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE type = 'table'")
        .fetch_one(pool)
        .await?;
    Ok(count > 0)
}

async fn has_pending(pool: &SqlitePool, migrator: &Migrator) -> Result<bool> {
    let tracked: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name = '_sqlx_migrations'")
            .fetch_one(pool)
            .await?;
    let applied: HashSet<i64> = if tracked == 0 {
        HashSet::new()
    } else {
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations")
            .fetch_all(pool)
            .await?
            .into_iter()
            .collect()
    };
    Ok(migrator.iter().any(|m| !applied.contains(&m.version)))
}
