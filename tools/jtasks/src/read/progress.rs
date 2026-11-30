//! Read slices of recorded progress and render its Markdown projection.
//! SQLite is authoritative; the rendered file is a deterministic projection.
use crate::domain::progress::{self, Config, Order};
use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};

/// Whether this database already has progress storage (an older controller never created it).
fn available(conn: &Connection) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='progress_entries')",
        [],
        |r| r.get(0),
    )?)
}

/// The run's declared progress configuration, empty when its plan declares none.
pub fn config(conn: &Connection, run: &str) -> Result<Config> {
    let raw: Option<String> = conn
        .query_row(
            "SELECT json_extract(plan,'$.progress') FROM runs WHERE id=?1",
            [run],
            |r| r.get(0),
        )
        .optional()?
        .context("unknown run")?;
    Ok(match raw {
        Some(raw) => serde_json::from_str(&raw)?,
        None => Config::default(),
    })
}

/// The address and position facts of one current entry, without its content.
struct Slot {
    section: String,
    key: String,
    revision: i64,
    first: i64,
}

/// Current, not removed entries matching the filter, in render order.
fn ordered(
    conn: &Connection,
    run: &str,
    config: &Config,
    section: Option<&str>,
    key: Option<&str>,
) -> Result<Vec<Slot>> {
    if !available(conn)? {
        return Ok(Vec::new());
    }
    let mut query = conn.prepare(
        "SELECT p.section,p.key,p.revision,p.removed,
           (SELECT min(f.sequence) FROM progress_entries f WHERE f.run_id=p.run_id AND f.section=p.section AND f.key=p.key)
         FROM progress_entries p
         WHERE p.run_id=?1 AND (?2 IS NULL OR p.section=?2) AND (?3 IS NULL OR p.key=?3)
           AND p.revision=(SELECT max(l.revision) FROM progress_entries l WHERE l.run_id=p.run_id AND l.section=p.section AND l.key=p.key)",
    )?;
    let mut slots = Vec::new();
    for row in query.query_map(params![run, section, key], |r| {
        Ok((
            Slot {
                section: r.get(0)?,
                key: r.get(1)?,
                revision: r.get(2)?,
                first: r.get(4)?,
            },
            r.get::<_, bool>(3)?,
        ))
    })? {
        let (slot, removed) = row?;
        if !removed {
            slots.push(slot);
        }
    }
    // Undeclared sections follow the declared ones, in the order of their first record.
    let mut first_of_section: HashMap<String, i64> = HashMap::new();
    for slot in &slots {
        let first = first_of_section
            .entry(slot.section.clone())
            .or_insert(slot.first);
        *first = (*first).min(slot.first);
    }
    let rank = |name: &str| -> (usize, i64) {
        match config.sections.iter().position(|s| s.name == name) {
            Some(index) => (index, 0),
            None => (config.sections.len(), first_of_section[name]),
        }
    };
    slots.sort_by(|a, b| {
        rank(&a.section)
            .cmp(&rank(&b.section))
            .then_with(|| a.section.cmp(&b.section))
            .then_with(|| {
                match config.section(&a.section).map(|s| s.order) {
                    Some(Order::Key) => progress::natural_cmp(&a.key, &b.key),
                    _ => a.first.cmp(&b.first),
                }
                .then_with(|| a.key.cmp(&b.key))
            })
    });
    Ok(slots)
}

/// One stored revision, with its provenance.
fn revision(
    conn: &Connection,
    run: &str,
    section: &str,
    key: &str,
    revision: i64,
) -> Result<Value> {
    Ok(conn.query_row(
        "SELECT p.revision,p.task_id,p.attempt_id,p.text,p.cells,p.removed,p.sequence,j.recorded_at
         FROM progress_entries p JOIN journal j ON j.sequence=p.sequence
         WHERE p.run_id=?1 AND p.section=?2 AND p.key=?3 AND p.revision=?4",
        params![run, section, key, revision],
        |r| {
            let cells: Option<String> = r.get(4)?;
            Ok(json!({
                "section": section,
                "key": key,
                "revision": r.get::<_, i64>(0)?,
                "task": r.get::<_, String>(1)?,
                "attempt": r.get::<_, String>(2)?,
                "text": r.get::<_, Option<String>>(3)?,
                "cells": cells.and_then(|c| serde_json::from_str::<Value>(&c).ok()),
                "removed": r.get::<_, bool>(5)?,
                "sequence": r.get::<_, i64>(6)?,
                "recorded_at": r.get::<_, String>(7)?,
            }))
        },
    )?)
}

/// A page of current entries in render order, or of every revision in record order.
pub fn page(
    conn: &Connection,
    run: &str,
    section: Option<&str>,
    key: Option<&str>,
    history: bool,
    after: u64,
    limit: usize,
) -> Result<Value> {
    let config = config(conn, run)?;
    let declared: Vec<Value> = config
        .sections
        .iter()
        .map(|s| json!({"name":s.name,"title":s.title,"columns":s.columns,"order":s.order}))
        .collect();
    let (items, total) = if history {
        if !available(conn)? {
            (Vec::new(), 0)
        } else {
            let total: i64 = conn.query_row(
                "SELECT count(*) FROM progress_entries WHERE run_id=?1 AND (?2 IS NULL OR section=?2) AND (?3 IS NULL OR key=?3)",
                params![run, section, key],
                |r| r.get(0),
            )?;
            let mut query = conn.prepare(
                "SELECT section,key,revision FROM progress_entries WHERE run_id=?1 AND (?2 IS NULL OR section=?2) AND (?3 IS NULL OR key=?3) ORDER BY sequence LIMIT ?4 OFFSET ?5",
            )?;
            let addresses = query
                .query_map(
                    params![run, section, key, limit as i64, after as i64],
                    |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, i64>(2)?,
                        ))
                    },
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let mut items = Vec::new();
            for (section, key, number) in addresses {
                items.push(revision(conn, run, &section, &key, number)?);
            }
            (items, total as u64)
        }
    } else {
        let slots = ordered(conn, run, &config, section, key)?;
        let total = slots.len() as u64;
        let mut items = Vec::new();
        for slot in slots.iter().skip(after as usize).take(limit) {
            items.push(revision(
                conn,
                run,
                &slot.section,
                &slot.key,
                slot.revision,
            )?);
        }
        (items, total)
    };
    let next = after + items.len() as u64;
    Ok(json!({
        "run": run,
        "sections": declared,
        "render_path": config.path,
        "history": history,
        "entries": items,
        "page": {"after":after,"next_after":next,"limit":limit,"has_more":next<total,"total":total,
                 "order": if history {"record_sequence"} else {"render_order"}},
        "provenance": "authoritative_progress_records",
    }))
}

fn escape_cell(cell: &str) -> String {
    let cell = cell.trim().replace('|', "\\|");
    if cell.is_empty() { " ".into() } else { cell }
}

/// The managed Markdown block, markers included. Equal database state gives equal bytes.
pub fn block(conn: &Connection, run: &str) -> Result<String> {
    let config = config(conn, run)?;
    let slots = ordered(conn, run, &config, None, None)?;
    let mut out = format!(
        "{}\n<!-- Rendered by jtasks from run {run}. Record changes with `jtasks progress record`; edits inside these markers are replaced. -->\n",
        progress::START
    );
    let mut names: Vec<String> = config.sections.iter().map(|s| s.name.clone()).collect();
    for slot in &slots {
        if !names.contains(&slot.section) {
            names.push(slot.section.clone());
        }
    }
    for name in names {
        let declared = config.section(&name);
        let title = declared
            .and_then(|s| s.title.clone())
            .unwrap_or_else(|| name.clone());
        out.push_str(&format!("\n## {title}\n"));
        let columns = declared.map_or(&[][..], |s| s.columns.as_slice());
        let entries = slots.iter().filter(|s| s.section == name);
        if !columns.is_empty() {
            out.push_str(&format!(
                "\n| {} |\n|{}\n",
                columns
                    .iter()
                    .map(|c| escape_cell(c))
                    .collect::<Vec<_>>()
                    .join(" | "),
                " --- |".repeat(columns.len())
            ));
            for slot in entries {
                let value = revision(conn, run, &slot.section, &slot.key, slot.revision)?;
                let cells: Vec<String> = value["cells"]
                    .as_array()
                    .map(|cells| {
                        cells
                            .iter()
                            .map(|c| escape_cell(c.as_str().unwrap_or("")))
                            .collect()
                    })
                    .unwrap_or_default();
                out.push_str(&format!("| {} |\n", cells.join(" | ")));
            }
        } else {
            for slot in entries {
                let value = revision(conn, run, &slot.section, &slot.key, slot.revision)?;
                out.push_str(&format!(
                    "\n### {}\n\n{}\n",
                    slot.key,
                    value["text"].as_str().unwrap_or("").trim_end()
                ));
            }
        }
    }
    out.push_str(&format!("\n{}", progress::END));
    Ok(out)
}

/// Write the managed block into `path` atomically, keeping content outside the markers.
/// Returns whether the file changed; an unchanged file is not rewritten.
pub fn write(path: &Path, block: &str) -> Result<bool> {
    let existing = match fs::read(path) {
        Ok(bytes) => Some(String::from_utf8(bytes).context("progress file is not UTF-8")?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let rendered = progress::splice(existing.as_deref(), block)?;
    if existing.as_deref() == Some(rendered.as_str()) {
        return Ok(false);
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let name = path
        .file_name()
        .context("progress output needs a file name")?
        .to_string_lossy();
    let pending: PathBuf = parent.join(format!(".{name}.jtasks-pending"));
    let result = (|| -> Result<()> {
        let mut file = fs::File::create(&pending)?;
        file.write_all(rendered.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&pending, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&pending);
    }
    result.map(|_| true)
}
