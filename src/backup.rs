use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use jiff::{SignedDuration, Timestamp, civil::DateTime, tz::TimeZone};
use sqlx::{
    ConnectOptions, Connection, SqliteConnection, SqlitePool, sqlite::SqliteConnectOptions,
};

use crate::db;

const TIME_FORMAT: &str = "%Y%m%dT%H%M%SZ";
const DAILY_INTERVAL: SignedDuration = SignedDuration::from_hours(24);
const OVERDUE_AFTER: SignedDuration = SignedDuration::from_hours(48);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Daily,
    Manual,
    PreMigration,
}

impl Kind {
    const ALL: [Kind; 3] = [Kind::Daily, Kind::Manual, Kind::PreMigration];

    fn name(self) -> &'static str {
        match self {
            Kind::Daily => "daily",
            Kind::Manual => "manual",
            Kind::PreMigration => "pre-migration",
        }
    }

    /// How many backups of this kind to keep.
    fn keep(self) -> usize {
        match self {
            Kind::Daily => 14,
            Kind::Manual => 10,
            Kind::PreMigration => 5,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    pub path: PathBuf,
    pub taken_at: Timestamp,
    pub kind: Kind,
}

impl Backup {
    fn new(dir: &Path, taken_at: Timestamp, kind: Kind) -> Self {
        let name = format!(
            "papfit-{}-{}.db",
            taken_at.strftime(TIME_FORMAT),
            kind.name()
        );
        Self {
            path: dir.join(name),
            taken_at,
            kind,
        }
    }

    fn parse(path: PathBuf) -> Option<Self> {
        let name = path.file_name()?.to_str()?;
        let (time, kind) = name
            .strip_prefix("papfit-")?
            .strip_suffix(".db")?
            .split_once('-')?;
        let kind = Kind::ALL.into_iter().find(|k| k.name() == kind)?;
        let taken_at = DateTime::strptime(TIME_FORMAT, time).ok()?;
        let taken_at = TimeZone::UTC.to_timestamp(taken_at).ok()?;
        Some(Self {
            path,
            taken_at,
            kind,
        })
    }
}

/// Lists backups, newest first.
pub fn list(dir: &Path) -> Result<Vec<Backup>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut backups = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        backups.extend(Backup::parse(entry?.path()));
    }
    backups.sort_by_key(|b| std::cmp::Reverse(b.taken_at));
    Ok(backups)
}

/// Copies the live database to `dir`, checks the copy, and removes backups beyond the limit.
pub async fn create(pool: &SqlitePool, dir: &Path, kind: Kind) -> Result<Backup> {
    create_at(pool, dir, kind, Timestamp::now()).await
}

async fn create_at(pool: &SqlitePool, dir: &Path, kind: Kind, now: Timestamp) -> Result<Backup> {
    fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    let backup = Backup::new(dir, now, kind);

    // An interrupted copy must never look like a finished backup, so it is renamed at the end.
    let partial = backup.path.with_extension("partial");
    remove_if_exists(&partial)?;
    sqlx::query("VACUUM INTO ?")
        .bind(path_str(&partial)?)
        .execute(pool)
        .await
        .context("cannot copy the database")?;
    check(&partial).await?;
    File::open(&partial)?.sync_all()?;
    fs::rename(&partial, &backup.path)?;
    File::open(dir)?.sync_all()?;

    prune(dir, kind)?;
    Ok(backup)
}

fn prune(dir: &Path, kind: Kind) -> Result<()> {
    let same_kind = list(dir)?.into_iter().filter(|b| b.kind == kind);
    for old in same_kind.skip(kind.keep()) {
        fs::remove_file(&old.path)?;
    }
    Ok(())
}

/// Takes a daily backup whenever the newest backup is more than a day old.
///
/// Checking the age, and not a fixed time of day, means that a Pi which was switched off
/// catches up as soon as it starts.
pub async fn run_daily(pool: SqlitePool, dir: PathBuf) {
    let mut timer = tokio::time::interval(Duration::from_secs(15 * 60));
    loop {
        timer.tick().await;
        match backup_if_due(&pool, &dir, Timestamp::now()).await {
            Ok(Some(backup)) => tracing::info!(path = %backup.path.display(), "daily backup done"),
            Ok(None) => {}
            Err(error) => tracing::error!("daily backup failed: {error:#}"),
        }
    }
}

async fn backup_if_due(pool: &SqlitePool, dir: &Path, now: Timestamp) -> Result<Option<Backup>> {
    if is_older_than(list(dir)?.first(), DAILY_INTERVAL, now) {
        return Ok(Some(create_at(pool, dir, Kind::Daily, now).await?));
    }
    Ok(None)
}

pub fn is_overdue(newest: Option<&Backup>) -> bool {
    is_older_than(newest, OVERDUE_AFTER, Timestamp::now())
}

fn is_older_than(backup: Option<&Backup>, age: SignedDuration, now: Timestamp) -> bool {
    backup.is_none_or(|b| now.duration_since(b.taken_at) >= age)
}

/// Replaces the database with a backup and returns where the previous database was kept.
///
/// Refuses to run while the server has the database open.
pub async fn restore(backup: &Path, database: &Path) -> Result<Option<PathBuf>> {
    ensure!(backup.is_file(), "{} does not exist", backup.display());
    check(backup).await?;

    let partial = with_suffix(database, ".restoring");
    fs::copy(backup, &partial)?;
    File::open(&partial)?.sync_all()?;

    let previous = if database.exists() {
        close_out(database).await?;
        let stamp = Timestamp::now().strftime(TIME_FORMAT);
        let previous = with_suffix(database, &format!(".before-restore-{stamp}"));
        fs::rename(database, &previous)?;
        Some(previous)
    } else {
        None
    };
    // Left in place, the old write-ahead log would be replayed into the restored database.
    remove_if_exists(&with_suffix(database, "-wal"))?;
    remove_if_exists(&with_suffix(database, "-shm"))?;
    fs::rename(&partial, database)?;
    if let Some(dir) = database.parent().filter(|d| !d.as_os_str().is_empty()) {
        File::open(dir)?.sync_all()?;
    }
    Ok(previous)
}

/// Moves everything in the write-ahead log into the main file, proving that nobody else uses it.
async fn close_out(database: &Path) -> Result<()> {
    let in_use = "the database is in use; stop Papfit before restoring";
    let mut connection = db::options(database)
        .busy_timeout(Duration::from_secs(1))
        .pragma("locking_mode", "EXCLUSIVE")
        .connect()
        .await
        .context(in_use)?;
    sqlx::query("BEGIN EXCLUSIVE")
        .execute(&mut connection)
        .await
        .context(in_use)?;
    sqlx::query("COMMIT").execute(&mut connection).await?;
    let (busy, _, _): (i64, i64, i64) = sqlx::query_as("PRAGMA wal_checkpoint(TRUNCATE)")
        .fetch_one(&mut connection)
        .await?;
    ensure!(busy == 0, in_use);
    connection.close().await?;
    Ok(())
}

async fn check(path: &Path) -> Result<()> {
    let options = SqliteConnectOptions::new().filename(path).read_only(true);
    let mut connection = SqliteConnection::connect_with(&options).await?;
    let result: Result<String, _> = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&mut connection)
        .await;
    connection.close().await?;
    match result {
        Ok(result) if result == "ok" => Ok(()),
        Ok(problem) => bail!("{} is damaged: {problem}", path.display()),
        Err(error) => bail!("{} is not a usable database: {error}", path.display()),
    }
}

fn remove_if_exists(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn path_str(path: &Path) -> Result<&str> {
    path.to_str()
        .with_context(|| format!("{} is not valid UTF-8", path.display()))
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    async fn database(dir: &TempDir) -> (PathBuf, SqlitePool) {
        let path = dir.path().join("papfit.db");
        let pool = db::open(&path).await.unwrap();
        sqlx::query("CREATE TABLE note (body TEXT NOT NULL)")
            .execute(&pool)
            .await
            .unwrap();
        (path, pool)
    }

    async fn add_note(pool: &SqlitePool, body: &str) {
        sqlx::query("INSERT INTO note VALUES (?)")
            .bind(body)
            .execute(pool)
            .await
            .unwrap();
    }

    async fn notes(path: &Path) -> Vec<String> {
        let pool = db::open(path).await.unwrap();
        let notes = sqlx::query_scalar("SELECT body FROM note ORDER BY body")
            .fetch_all(&pool)
            .await
            .unwrap();
        pool.close().await;
        notes
    }

    fn time(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    #[test]
    fn file_names_round_trip() {
        for kind in Kind::ALL {
            let backup = Backup::new(Path::new("/b"), time("2026-12-22T22:35:00Z"), kind);
            assert_eq!(Backup::parse(backup.path.clone()), Some(backup));
        }
        assert_eq!(Backup::parse("/b/papfit.db".into()), None);
        assert_eq!(
            Backup::parse("/b/papfit-20261222T223500Z-daily.partial".into()),
            None
        );
    }

    #[tokio::test]
    async fn restores_what_was_backed_up_and_keeps_the_replaced_database() {
        let dir = TempDir::new().unwrap();
        let (path, pool) = database(&dir).await;
        add_note(&pool, "a").await;
        let backup = create(&pool, &dir.path().join("backups"), Kind::Manual)
            .await
            .unwrap();
        add_note(&pool, "b").await;
        pool.close().await;

        let previous = restore(&backup.path, &path).await.unwrap().unwrap();

        assert_eq!(notes(&path).await, ["a"]);
        assert_eq!(notes(&previous).await, ["a", "b"]);
    }

    #[tokio::test]
    async fn restores_when_the_database_is_missing() {
        let dir = TempDir::new().unwrap();
        let (_, pool) = database(&dir).await;
        add_note(&pool, "a").await;
        let backup = create(&pool, &dir.path().join("backups"), Kind::Manual)
            .await
            .unwrap();
        let new_path = dir.path().join("new.db");

        assert_eq!(restore(&backup.path, &new_path).await.unwrap(), None);
        assert_eq!(notes(&new_path).await, ["a"]);
    }

    #[tokio::test]
    async fn refuses_to_restore_while_the_database_is_open() {
        let dir = TempDir::new().unwrap();
        let (path, pool) = database(&dir).await;
        let backup = create(&pool, &dir.path().join("backups"), Kind::Manual)
            .await
            .unwrap();
        add_note(&pool, "a").await;

        let error = restore(&backup.path, &path).await.unwrap_err();

        assert!(error.to_string().contains("in use"), "{error:#}");
        pool.close().await;
        assert_eq!(notes(&path).await, ["a"]);
    }

    #[tokio::test]
    async fn refuses_to_restore_a_damaged_backup() {
        let dir = TempDir::new().unwrap();
        let (path, pool) = database(&dir).await;
        add_note(&pool, "a").await;
        pool.close().await;
        let damaged = dir.path().join("damaged.db");
        fs::write(&damaged, "not a database at all".repeat(100)).unwrap();

        assert!(restore(&damaged, &path).await.is_err());
        assert_eq!(notes(&path).await, ["a"]);
    }

    #[tokio::test]
    async fn daily_backups_run_once_a_day_and_old_ones_are_removed() {
        let dir = TempDir::new().unwrap();
        let (_, pool) = database(&dir).await;
        let backups = dir.path().join("backups");
        let start = time("2026-01-01T03:00:00Z");
        create_at(&pool, &backups, Kind::Manual, start - DAILY_INTERVAL)
            .await
            .unwrap();

        for hour in 0..(20 * 24) {
            let now = start + SignedDuration::from_hours(hour);
            backup_if_due(&pool, &backups, now).await.unwrap();
        }

        let list = list(&backups).unwrap();
        let daily: Vec<_> = list.iter().filter(|b| b.kind == Kind::Daily).collect();
        assert_eq!(daily.len(), 14);
        assert_eq!(daily[0].taken_at, time("2026-01-20T03:00:00Z"));
        assert_eq!(daily[13].taken_at, time("2026-01-07T03:00:00Z"));
        assert_eq!(list.len(), 15, "the manual backup is kept");
    }
}
