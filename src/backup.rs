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
const PARTIAL_STALE_AFTER: SignedDuration = SignedDuration::from_hours(1);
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

    fn is_from_future(&self, now: Timestamp) -> bool {
        self.taken_at.duration_since(now) >= DAILY_INTERVAL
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

/// The newest backup that can be trusted to be recent.
///
/// The Pi has no clock of its own, so a backup can carry a date far ahead. Counting that one would stop
/// all backups until the date is reached.
pub fn newest(dir: &Path) -> Result<Option<Backup>> {
    newest_at(dir, Timestamp::now())
}

fn newest_at(dir: &Path, now: Timestamp) -> Result<Option<Backup>> {
    Ok(list(dir)?.into_iter().find(|b| !b.is_from_future(now)))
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
    remove_stale_partials(dir, now)?;
    remove_if_exists(&partial)?;
    if let Err(error) = copy_to(pool, &partial).await {
        // Tried again soon, so leftovers would fill the card.
        remove_if_exists(&partial)?;
        return Err(error);
    }
    fs::rename(&partial, &backup.path)?;
    File::open(dir)?.sync_all()?;

    prune(dir, kind, now)?;
    Ok(backup)
}

async fn copy_to(pool: &SqlitePool, path: &Path) -> Result<()> {
    sqlx::query("VACUUM INTO ?")
        .bind(path_str(path)?)
        .execute(pool)
        .await
        .context("cannot copy the database")?;
    check(path).await?;
    File::open(path)?.sync_all()?;
    Ok(())
}

/// Removes copies that a crash or a power cut interrupted. Recent ones can belong to another process
/// that is still busy, such as the backup before an update.
fn remove_stale_partials(dir: &Path, now: Timestamp) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let started = path
            .extension()
            .filter(|extension| *extension == "partial")
            .and_then(|_| Backup::parse(path.with_extension("db")))
            .map(|b| b.taken_at);
        if started.is_some_and(|at| now.duration_since(at).abs() >= PARTIAL_STALE_AFTER) {
            remove_if_exists(&path)?;
        }
    }
    Ok(())
}

/// Leaves backups from the future alone. When the clock is behind, those are the real ones, and they must
/// not take the place of the new backup either.
fn prune(dir: &Path, kind: Kind, now: Timestamp) -> Result<()> {
    let same_kind = list(dir)?
        .into_iter()
        .filter(|b| b.kind == kind && !b.is_from_future(now));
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
    if is_older_than(newest_at(dir, now)?.as_ref(), DAILY_INTERVAL, now) {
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
        // The database keeps its name until the backup replaces it, so that a power cut never leaves
        // Papfit without one. Some file systems have no links.
        fs::hard_link(database, &previous).or_else(|_| {
            fs::copy(database, &previous)?;
            File::open(&previous)?.sync_all()
        })?;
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

/// Restores the newest usable backup if there is no database at all, for example because the card was
/// damaged.
///
/// Starting empty instead would push out the real backups after some days, so with only damaged ones it
/// fails.
pub async fn restore_missing(database: &Path, backup_dir: &Path) -> Result<()> {
    if database.exists() {
        return Ok(());
    }
    // Those from the future come last instead of being left out, because the clock can also be behind.
    let now = Timestamp::now();
    let mut backups = list(backup_dir)?;
    backups.sort_by_key(|b| b.is_from_future(now));
    for backup in &backups {
        match restore(&backup.path, database).await {
            Ok(_) => {
                tracing::warn!(backup = %backup.path.display(), "there was no database, restored a backup");
                return Ok(());
            }
            Err(error) => tracing::error!("cannot restore a backup: {error:#}"),
        }
    }
    ensure!(
        backups.is_empty(),
        "there is no database and no backup in {} can be restored",
        backup_dir.display()
    );
    Ok(())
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
    async fn a_missing_database_comes_back_from_the_newest_backup() {
        let dir = TempDir::new().unwrap();
        let backups = dir.path().join("backups");
        let (path, pool) = database(&dir).await;
        add_note(&pool, "a").await;
        create(&pool, &backups, Kind::Daily).await.unwrap();
        add_note(&pool, "b").await;
        pool.close().await;

        restore_missing(&path, &backups).await.unwrap();
        assert_eq!(notes(&path).await, ["a", "b"], "a database is left alone");

        fs::remove_file(&path).unwrap();
        restore_missing(&path, &backups).await.unwrap();
        assert_eq!(notes(&path).await, ["a"]);

        // One that was made while the clock was ahead can be old, so it is only the last resort.
        let ahead = Timestamp::now() + SignedDuration::from_hours(24 * 365);
        let empty = db::open(&dir.path().join("empty.db")).await.unwrap();
        create_at(&empty, &backups, Kind::Daily, ahead)
            .await
            .unwrap();
        empty.close().await;
        fs::remove_file(&path).unwrap();
        restore_missing(&path, &backups).await.unwrap();
        assert_eq!(notes(&path).await, ["a"]);

        // A damaged backup does not matter.
        let damaged = backups.join("papfit-20990101T000000Z-daily.db");
        fs::write(&damaged, "not a database at all".repeat(100)).unwrap();
        fs::remove_file(&path).unwrap();
        restore_missing(&path, &backups).await.unwrap();
        assert_eq!(notes(&path).await, ["a"]);

        let only_damaged = dir.path().join("only-damaged");
        fs::create_dir(&only_damaged).unwrap();
        fs::rename(
            &damaged,
            only_damaged.join("papfit-20260101T000000Z-daily.db"),
        )
        .unwrap();
        let new_path = dir.path().join("new.db");
        assert!(restore_missing(&new_path, &only_damaged).await.is_err());

        restore_missing(&new_path, &dir.path().join("none"))
            .await
            .unwrap();
        assert!(!new_path.exists());
    }

    #[tokio::test]
    async fn interrupted_backups_are_cleaned_up() {
        let dir = TempDir::new().unwrap();
        let (_, pool) = database(&dir).await;
        let backups = dir.path().join("backups");
        fs::create_dir(&backups).unwrap();
        let old = backups.join("papfit-20260101T030000Z-daily.partial");
        let recent = backups.join("papfit-20260102T025000Z-manual.partial");
        fs::write(&old, "").unwrap();
        fs::write(&recent, "").unwrap();

        let now = time("2026-01-02T03:00:00Z");
        create_at(&pool, &backups, Kind::Daily, now).await.unwrap();
        assert!(!old.exists());
        assert!(recent.exists(), "another process can still be writing it");

        pool.close().await;
        let now = time("2026-01-02T03:01:00Z");
        assert!(create_at(&pool, &backups, Kind::Daily, now).await.is_err());
        assert_eq!(fs::read_dir(&backups).unwrap().count(), 2);
    }

    #[tokio::test]
    async fn a_backup_from_the_future_does_not_stop_the_others() {
        let dir = TempDir::new().unwrap();
        let (_, pool) = database(&dir).await;
        let backups = dir.path().join("backups");
        let now = time("2026-01-01T03:00:00Z");
        let future = time("2031-01-01T03:00:00Z");
        for day in 0..14 {
            let at = future + SignedDuration::from_hours(24 * day);
            create_at(&pool, &backups, Kind::Daily, at).await.unwrap();
        }
        assert!(backup_if_due(&pool, &backups, now).await.unwrap().is_some());
        assert_eq!(list(&backups).unwrap().len(), 15);
        let newest = newest_at(&backups, now).unwrap().unwrap();
        assert_eq!(newest.taken_at, now);
        let soon = now + SignedDuration::from_hours(1);
        assert_eq!(backup_if_due(&pool, &backups, soon).await.unwrap(), None);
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
