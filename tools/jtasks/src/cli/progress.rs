//! Structured progress: workers record entries, everyone reads slices, the file is rendered.
use crate::{
    domain::progress::{self, Entry},
    read::projections::{self, Request as ReadRequest, View},
    storage::Workspace,
    transport::{self, Request},
};
use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand};
use std::{io::Read, path::PathBuf};

#[derive(Args)]
pub struct Progress {
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Subcommand)]
pub enum Action {
    /// Record one entry for the current attempt; the same section and key replace it.
    Record {
        #[command(flatten)]
        worker: super::decisions::Worker,
        #[arg(long)]
        section: String,
        #[arg(long)]
        key: String,
        /// Markdown text of a text section entry.
        #[arg(long, conflicts_with_all = ["file", "cells", "remove"])]
        text: Option<String>,
        /// Read the entry text from a UTF-8 file, or from standard input with `-`.
        #[arg(long, conflicts_with_all = ["cells", "remove"])]
        file: Option<PathBuf>,
        /// One cell of a table section row, once per declared column, in order.
        #[arg(long = "cell", conflicts_with = "remove")]
        cells: Vec<String>,
        /// Remove the entry from the rendered progress; its history stays.
        #[arg(long)]
        remove: bool,
    },
    /// Read current entries in render order, or every revision with --history, in pages.
    Show {
        /// Defaults to the current run of this folder.
        #[arg(long)]
        run: Option<String>,
        #[arg(long)]
        section: Option<String>,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        history: bool,
        #[arg(long, default_value_t = 0)]
        after: u64,
        #[arg(long, default_value_t = projections::MAX_ITEMS)]
        limit: usize,
    },
    /// Write the recorded progress between the jtasks progress markers of a Markdown file.
    Render {
        /// Defaults to the current run of this folder.
        #[arg(long)]
        run: Option<String>,
        /// Defaults to the plan's declared progress path.
        #[arg(long)]
        output: Option<PathBuf>,
    },
}

impl Progress {
    /// Recording goes through the worker's control scope and needs no workspace.
    pub fn is_record(&self) -> bool {
        matches!(self.action, Action::Record { .. })
    }
}

pub fn record(args: Progress) -> Result<i32> {
    let Action::Record {
        worker,
        section,
        key,
        text,
        file,
        cells,
        remove,
    } = args.action
    else {
        unreachable!()
    };
    let text = match (text, file) {
        (Some(text), _) => Some(text),
        (None, Some(path)) if path.as_os_str() == "-" => {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .context("cannot read progress text from standard input")?;
            Some(text)
        }
        (None, Some(path)) => Some(
            std::fs::read_to_string(&path)
                .with_context(|| format!("cannot read progress text from {}", path.display()))?,
        ),
        (None, None) => None,
    };
    if let Some(text) = &text {
        ensure!(
            text.len() <= progress::MAX_TEXT,
            "progress text is {} bytes; the limit is {} (split it into several keys)",
            text.len(),
            progress::MAX_TEXT
        );
    }
    let request = Request::Progress {
        token: worker.token,
        attempt: worker.attempt,
        task: worker.task,
        entry: Entry {
            section,
            key,
            text,
            cells,
            remove,
        },
    };
    ensure!(
        transport::fits(&request)?,
        "progress entry does not fit one control message; shorten it or split it into several keys"
    );
    println!(
        "{}",
        serde_json::to_string(&transport::send(worker.endpoint, &request)?)?
    );
    Ok(0)
}

pub fn execute(workspace: &Workspace, args: Progress) -> Result<i32> {
    match args.action {
        Action::Record { .. } => unreachable!("recording runs before workspace resolution"),
        Action::Show {
            run,
            section,
            key,
            history,
            after,
            limit,
        } => {
            let run = projections::resolve_current(workspace, run)?;
            let mut request = ReadRequest::new(View::ProgressEntries, Some(&run));
            request.section = section;
            request.key = key;
            request.history = history;
            request.after = after;
            request.limit = limit;
            super::read::print(workspace, &request)
        }
        Action::Render { run, output } => {
            let run = projections::resolve_current(workspace, run)?;
            let conn = projections::open(workspace)?;
            let checkout: String = conn
                .query_row("SELECT checkout FROM runs WHERE id=?1", [&run], |r| {
                    r.get(0)
                })
                .context("unknown run")?;
            ensure!(
                std::path::Path::new(&checkout) == workspace.checkout,
                "run belongs to another checkout"
            );
            let path = match output {
                Some(path) => path,
                None => {
                    let config = crate::read::progress::config(&conn, &run)?;
                    let declared = config
                        .path
                        .context("the plan declares no progress path; pass --output")?;
                    progress::declared_path(&workspace.checkout, &declared)?
                }
            };
            let block = crate::read::progress::block(&conn, &run)?;
            let changed = crate::read::progress::write(&path, &block)?;
            println!(
                "{}",
                serde_json::json!({"run":run,"path":path,"changed":changed})
            );
            Ok(0)
        }
    }
}
