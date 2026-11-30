//! Worker progress records: one row per revision of a section/key address.
//! Only the controller writes them, through an active attempt's scope.
use crate::{
    domain::progress::{self, Entry},
    storage::{Store, Workspace},
};
use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, params};
use std::time::{Duration, Instant};

pub fn initialize(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS progress_entries(run_id TEXT NOT NULL REFERENCES runs(id), section TEXT NOT NULL, key TEXT NOT NULL, revision INTEGER NOT NULL, task_id TEXT NOT NULL, attempt_id TEXT NOT NULL, text TEXT, cells TEXT, removed INTEGER NOT NULL CHECK(removed IN (0,1)), sequence INTEGER NOT NULL UNIQUE REFERENCES journal(sequence), PRIMARY KEY(run_id,section,key,revision));",
    )?;
    Ok(())
}

/// Record (or replace, or remove) one entry for the active attempt. Recording the
/// current content again is a duplicate and adds no revision. Returns whether it was one.
pub fn record(store: &Store, run: &str, task: &str, attempt: &str, entry: &Entry) -> Result<bool> {
    let conn = &store.conn;
    let running: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM attempts WHERE id=?1 AND run_id=?2 AND task_id=?3 AND state='running')",
        params![attempt, run, task],
        |r| r.get(0),
    )?;
    anyhow::ensure!(running, "request must designate the active task attempt");
    let config = crate::read::progress::config(conn, run)?;
    progress::validate_entry(&config, entry)?;
    let cells = (!entry.cells.is_empty())
        .then(|| serde_json::to_string(&entry.cells))
        .transpose()?;
    let tx = conn.unchecked_transaction()?;
    let latest: Option<(i64, Option<String>, Option<String>, bool)> = tx
        .query_row(
            "SELECT revision,text,cells,removed FROM progress_entries WHERE run_id=?1 AND section=?2 AND key=?3 ORDER BY revision DESC LIMIT 1",
            params![run, entry.section, entry.key],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let unchanged = match &latest {
        None => entry.remove,
        Some((_, text, stored, removed)) => {
            if entry.remove {
                *removed
            } else {
                !*removed && *text == entry.text && *stored == cells
            }
        }
    };
    if unchanged {
        return Ok(true);
    }
    let number = latest.map_or(1, |(n, ..)| n + 1);
    tx.execute(
        "INSERT INTO journal(run_id,task_id,attempt_id,event,detail) VALUES(?1,?2,?3,'progress_recorded',?4)",
        params![
            run,
            task,
            attempt,
            serde_json::json!({"section":entry.section,"key":entry.key,"revision":number,"removed":entry.remove}).to_string()
        ],
    )?;
    tx.execute(
        "INSERT INTO progress_entries(run_id,section,key,revision,task_id,attempt_id,text,cells,removed,sequence) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            run,
            entry.section,
            entry.key,
            number,
            task,
            attempt,
            entry.text,
            cells,
            entry.remove,
            tx.last_insert_rowid()
        ],
    )?;
    tx.commit()?;
    Ok(false)
}

/// Render the plan-declared progress file, if the plan declares one.
/// Returns the path written, or `None` when nothing is declared or nothing changed.
pub fn render_declared(
    workspace: &Workspace,
    conn: &Connection,
    run: &str,
) -> Result<Option<std::path::PathBuf>> {
    let config = crate::read::progress::config(conn, run)?;
    let Some(path) = &config.path else {
        return Ok(None);
    };
    let path = progress::declared_path(&workspace.checkout, path)?;
    let block = crate::read::progress::block(conn, run)?;
    Ok(crate::read::progress::write(&path, &block)?.then_some(path))
}

/// Rendering runs at most this often while records arrive, and once more when the controller ends.
const RENDER_INTERVAL: Duration = Duration::from_secs(1);

/// The controller's automatic render of a plan-declared progress file. A failed
/// render is journaled and never stops the run: SQLite stays authoritative.
pub struct Renderer {
    dirty: bool,
    next: Instant,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer {
    /// Starts dirty, so a declared file shows its sections as soon as the controller starts.
    pub fn new() -> Self {
        Self {
            dirty: true,
            next: Instant::now(),
        }
    }

    pub fn changed(&mut self) {
        self.dirty = true;
    }

    pub fn poll(
        &mut self,
        workspace: &Workspace,
        store: &Store,
        run: &str,
        force: bool,
    ) -> Result<()> {
        if !self.dirty || (!force && Instant::now() < self.next) {
            return Ok(());
        }
        self.dirty = false;
        self.next = Instant::now() + RENDER_INTERVAL;
        if let Err(error) = render_declared(workspace, &store.conn, run) {
            store
                .conn
                .execute(
                    "INSERT INTO journal(run_id,event,detail) VALUES(?1,'progress_render_failed',?2)",
                    params![run, serde_json::json!({"error": format!("{error:#}")}).to_string()],
                )
                .context("cannot journal a failed progress render")?;
        }
        Ok(())
    }
}
