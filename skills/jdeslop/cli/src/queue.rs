use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use crate::locale::Locale;
use crate::review::{Fix, Review};
use crate::{display_path, source};

pub struct Queue {
    state: PathBuf,
    root: PathBuf,
    protected: HashSet<PathBuf>,
    // The server and worker share the guard. Recovery only runs under this lock.
    _lock: File,
}

#[derive(Deserialize)]
pub struct Approval {
    id: String,
    fingerprint: String,
    #[serde(default)]
    note: String,
}

#[derive(Serialize)]
pub struct Job {
    pub id: String,
    pub status: String,
    pub detail: String,
    note: String,
    #[serde(skip)]
    fingerprint: String,
}

fn sibling(state: &Path, suffix: &str) -> PathBuf {
    let mut name = state.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn connect(state: &Path, flags: OpenFlags) -> Result<Connection> {
    // SQLite's Windows VFS accepts drive and UNC paths rather than verbatim paths.
    Ok(Connection::open_with_flags(display_path(state), flags)?)
}

fn require_identity(db: &Connection, root: &Path, id: &str, locale: &Locale) -> Result<()> {
    let mut query = db.prepare("SELECT root, id FROM review")?;
    let mut rows = query.query([])?;
    let matches = if let Some(row) = rows.next()? {
        row.get::<_, String>(0)? == display_path(root)
            && row.get::<_, String>(1)? == id
            && rows.next()?.is_none()
    } else {
        false
    };
    ensure!(
        matches,
        "{}",
        locale.t("Queue belongs to a different source root or review.")
    );
    Ok(())
}

fn current_jobs(db: &Connection, fixes: &[Fix]) -> Result<Vec<Job>> {
    let current: HashMap<_, _> = fixes
        .iter()
        .map(|fix| (fix.id.as_str(), fix.fingerprint.as_str()))
        .collect();
    let mut query =
        db.prepare("SELECT id, fingerprint, status, detail, note FROM jobs ORDER BY sequence")?;
    let rows = query.query_map([], |row| {
        Ok(Job {
            id: row.get(0)?,
            fingerprint: row.get(1)?,
            status: row.get(2)?,
            detail: row.get(3)?,
            note: row.get(4)?,
        })
    })?;
    let mut jobs = Vec::new();
    for row in rows {
        let job = row?;
        if current.get(job.id.as_str()) == Some(&job.fingerprint.as_str()) {
            jobs.push(job);
        }
    }
    Ok(jobs)
}

enum Readiness<'a> {
    Ready,
    Waiting(&'a str),
    MissingPlan(&'a str),
    NeedsRevision(&'a str),
}

impl Readiness<'_> {
    fn blocker(&self, locale: &Locale) -> Option<String> {
        match self {
            Self::MissingPlan(id) => {
                Some(locale.format("Prerequisite {0} has no source edit prepared.", &[id]))
            }
            Self::NeedsRevision(id) => {
                Some(locale.format("Prerequisite {0} needs a new source revision.", &[id]))
            }
            _ => None,
        }
    }
}

fn readiness<'a>(fixes: &'a [Fix], jobs: &[Job]) -> Vec<Readiness<'a>> {
    let statuses: HashMap<_, _> = jobs
        .iter()
        .map(|job| (job.id.as_str(), job.status.as_str()))
        .collect();
    let mut result = Vec::new();
    for fix in fixes {
        let mut status = Readiness::Ready;
        for &index in &fix.dependencies {
            let prerequisite = &fixes[index];
            let id = prerequisite.id.as_str();
            let recorded = statuses.get(id).copied();
            if recorded == Some("applied") {
                continue;
            }
            status = match &result[index] {
                _ if prerequisite.plan.is_empty() => Readiness::MissingPlan(id),
                _ if matches!(recorded, Some("failed" | "interrupted")) => {
                    Readiness::NeedsRevision(id)
                }
                Readiness::MissingPlan(id) => Readiness::MissingPlan(id),
                Readiness::NeedsRevision(id) => Readiness::NeedsRevision(id),
                _ => match status {
                    Readiness::Ready => Readiness::Waiting(id),
                    previous => previous,
                },
            };
            if matches!(
                status,
                Readiness::MissingPlan(_) | Readiness::NeedsRevision(_)
            ) {
                break;
            }
        }
        result.push(status);
    }
    result
}

fn describe(mut jobs: Vec<Job>, fixes: &[Fix], locale: &Locale) -> Vec<Job> {
    let readiness = readiness(fixes, &jobs);
    let by_id: HashMap<_, _> = fixes
        .iter()
        .zip(readiness)
        .map(|(fix, ready)| (fix.id.as_str(), ready))
        .collect();
    for job in jobs.iter_mut().filter(|job| job.status == "queued") {
        let ready = &by_id[job.id.as_str()];
        if let Readiness::Waiting(dependency) = ready {
            job.status = "waiting".into();
            job.detail = locale.format("Waiting for {0} to be applied.", &[dependency]);
        } else if let Some(detail) = ready.blocker(locale) {
            job.status = "blocked".into();
            job.detail = detail;
        }
    }
    jobs
}

pub fn read(state: &Path, root: &Path, review: &Review, locale: &Locale) -> Result<Vec<Job>> {
    if !state.try_exists()? {
        return Ok(Vec::new());
    }
    let db = connect(state, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    require_identity(&db, root, &review.review_id, locale)?;
    Ok(describe(
        current_jobs(&db, &review.fixes)?,
        &review.fixes,
        locale,
    ))
}

impl Queue {
    pub fn open(state: PathBuf, root: PathBuf, review: &Review, locale: &Locale) -> Result<Self> {
        let lock_path = sibling(&state, ".lock");
        let mut protected = review.inputs.clone();
        let related = [
            state.clone(),
            lock_path.clone(),
            sibling(&state, "-journal"),
            sibling(&state, "-wal"),
            sibling(&state, "-shm"),
        ];
        for path in related {
            ensure!(
                !protected.contains(&path),
                "{}",
                locale.t("The queue must have a separate state file.")
            );
            if let Ok(metadata) = fs::symlink_metadata(&path) {
                ensure!(
                    metadata.is_file() && path.canonicalize()? == path,
                    "{}",
                    locale.format("Invalid queue file: {0}.", &[&path.display()])
                );
            }
            protected.insert(path);
        }
        protected.insert(std::env::current_exe()?.canonicalize()?);
        for edit in review.fixes.iter().flat_map(|fix| &fix.plan) {
            source::target(&root, &edit.path, &protected, locale)?;
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        lock.try_lock().map_err(|_| {
            anyhow::anyhow!(locale.t("This review queue is already open.").to_owned())
        })?;
        let mut db = connect(
            &state,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
        )?;
        let transaction = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS review (root TEXT NOT NULL, id TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS jobs (
                sequence INTEGER PRIMARY KEY, id TEXT NOT NULL, fingerprint TEXT UNIQUE NOT NULL,
                note TEXT NOT NULL, status TEXT NOT NULL, detail TEXT NOT NULL DEFAULT ''
            );",
        )?;
        if transaction.query_row("SELECT COUNT(*) FROM review", [], |row| {
            row.get::<_, i64>(0)
        })? == 0
        {
            transaction.execute(
                "INSERT INTO review VALUES (?, ?)",
                params![display_path(&root), review.review_id],
            )?;
        }
        require_identity(&transaction, &root, &review.review_id, locale)?;
        transaction.execute(
            "UPDATE jobs SET status = 'interrupted', detail = ? WHERE status = 'applying'",
            [locale
                .t("Inspect source before preparing a new revision. This job was not repeated.")],
        )?;
        transaction.commit()?;
        Ok(Self {
            state,
            root,
            protected,
            _lock: lock,
        })
    }

    pub fn enqueue(&self, review: &Review, entries: Vec<Approval>, locale: &Locale) -> Result<()> {
        let fixes = &review.fixes;
        ensure!(
            !entries.is_empty() && entries.len() <= fixes.len(),
            "{}",
            locale.t("Expected one or more correction revisions.")
        );
        let mut requested = HashMap::new();
        for entry in entries {
            let fix = fixes.iter().find(|fix| fix.id == entry.id && fix.fingerprint == entry.fingerprint && !fix.plan.is_empty())
                .context(locale.t("Correction has no prepared source plan or its revision changed. Reload the review."))?;
            ensure!(
                entry.note.chars().count() <= 8000,
                "{}",
                locale.t("The approval note exceeds 8,000 characters.")
            );
            requested.insert(fix.id.as_str(), entry.note);
        }
        let mut db = connect(&self.state, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        let transaction = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let jobs = current_jobs(&transaction, fixes)?;
        let states = readiness(fixes, &jobs);
        for (fix, ready) in fixes.iter().zip(states) {
            let Some(note) = requested.get(fix.id.as_str()) else {
                continue;
            };
            if jobs.iter().any(|job| job.id == fix.id) {
                continue;
            }
            if let Some(reason) = ready.blocker(locale) {
                anyhow::bail!(
                    "{}",
                    locale.format("{0} cannot queue. {1}", &[&fix.id, &reason])
                );
            }
            transaction.execute(
                "INSERT INTO jobs (id, fingerprint, note, status) VALUES (?, ?, ?, 'queued')",
                params![fix.id, fix.fingerprint, note],
            )?;
        }
        Ok(transaction.commit()?)
    }

    pub fn status(&self, review: &Review, locale: &Locale) -> Result<Vec<Job>> {
        read(&self.state, &self.root, review, locale)
    }

    pub fn work(&self, review: &Review, locale: &Locale) -> Result<()> {
        let fixes = &review.fixes;
        let mut db = connect(&self.state, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        loop {
            let transaction = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let jobs = current_jobs(&transaction, fixes)?;
            let states = readiness(fixes, &jobs);
            let by_id: HashMap<_, _> = fixes
                .iter()
                .zip(states)
                .map(|(fix, ready)| (fix.id.as_str(), (fix, ready)))
                .collect();
            let ready = jobs.iter().find_map(|job| {
                let (fix, readiness) = &by_id[job.id.as_str()];
                (job.status == "queued" && matches!(readiness, Readiness::Ready)).then_some(*fix)
            });
            let Some(fix) = ready else {
                return Ok(());
            };
            transaction.execute(
                "UPDATE jobs SET status = 'applying' WHERE fingerprint = ?",
                [&fix.fingerprint],
            )?;
            transaction.commit()?;
            let (status, detail) =
                match source::apply(&self.root, &fix.plan, &self.protected, locale) {
                    Ok(count) => (
                        "applied",
                        locale.format("Changed {0} source file(s).", &[&count]),
                    ),
                    Err(error) => ("failed", format!("{error:#}")),
                };
            db.execute(
                "UPDATE jobs SET status = ?, detail = ? WHERE fingerprint = ?",
                params![status, detail, fix.fingerprint],
            )?;
        }
    }
}
