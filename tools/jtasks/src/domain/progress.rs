//! Structured run progress: plan-declared sections and worker-recorded entries.
//! Each entry is addressed by section and key; recording the same address
//! again replaces it, and every revision keeps its run/task/attempt provenance.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

/// Largest entry text (or sum of table cells), equal to the read contract's text bound.
pub const MAX_TEXT: usize = 16384;
/// Most columns one table section may declare.
pub const MAX_COLUMNS: usize = 32;
/// Longest section title or column name.
const MAX_LABEL: usize = 200;
/// Markers that delimit the part of a Markdown file `jtasks progress render` owns.
pub const START: &str = "<!-- jtasks:progress:start -->";
pub const END: &str = "<!-- jtasks:progress:end -->";
const MARKER_PREFIX: &str = "<!-- jtasks:progress:";

/// The optional `progress` member of a plan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Markdown file the controller renders after progress changes, relative to the
    /// checkout; it must stay inside the checkout or the jproject work folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    /// Sections rendered first, in this order. Undeclared sections are text sections
    /// rendered after them, in the order of their first record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// A section with columns is a table: each entry is one row of cells.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<String>,
    #[serde(default)]
    pub order: Order,
}

/// Entry order inside a section.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// First record time: a replaced entry keeps its place.
    #[default]
    Recorded,
    /// Natural key order (`F-2` before `F-10`).
    Key,
}

/// One worker record: text for a text section, cells for a table row, or removal.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub section: String,
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub remove: bool,
}

impl Config {
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name == name)
    }
}

fn label(value: &str, what: &str) -> Result<()> {
    ensure!(
        !value.trim().is_empty()
            && value.len() <= MAX_LABEL
            && !value.contains(['\n', '\r'])
            && !value.contains(MARKER_PREFIX),
        "progress {what} must be one nonempty line of at most {MAX_LABEL} bytes"
    );
    Ok(())
}

pub fn validate(config: &Config) -> Result<()> {
    if let Some(path) = &config.path {
        ensure!(
            !path.as_os_str().is_empty(),
            "progress path must not be empty"
        );
    }
    let mut names = HashSet::new();
    for section in &config.sections {
        super::validation::identifier(&section.name)
            .with_context(|| format!("progress section {}", section.name))?;
        ensure!(
            names.insert(section.name.as_str()),
            "duplicate progress section {}",
            section.name
        );
        if let Some(title) = &section.title {
            label(title, "section title")?;
        }
        ensure!(
            section.columns.len() <= MAX_COLUMNS,
            "progress section {} declares more than {MAX_COLUMNS} columns",
            section.name
        );
        for column in &section.columns {
            label(column, "column name")?;
        }
    }
    Ok(())
}

/// Check one record against the run's declared sections.
pub fn validate_entry(config: &Config, entry: &Entry) -> Result<()> {
    super::validation::identifier(&entry.section).context("progress section")?;
    super::validation::identifier(&entry.key).context("progress key")?;
    let columns = config
        .section(&entry.section)
        .map_or(&[][..], |s| s.columns.as_slice());
    if entry.remove {
        ensure!(
            entry.text.is_none() && entry.cells.is_empty(),
            "a removal carries no text or cells"
        );
        return Ok(());
    }
    if columns.is_empty() {
        ensure!(
            entry.cells.is_empty(),
            "section {} is not a declared table; record --text or --file",
            entry.section
        );
        let text = entry.text.as_deref().unwrap_or("");
        ensure!(
            !text.trim().is_empty() && text.len() <= MAX_TEXT,
            "progress text must be nonempty and at most {MAX_TEXT} bytes"
        );
        ensure!(
            !text.contains(MARKER_PREFIX),
            "progress text must not contain jtasks progress markers"
        );
    } else {
        ensure!(
            entry.text.is_none(),
            "section {} is a table; record one --cell per column",
            entry.section
        );
        ensure!(
            entry.cells.len() == columns.len(),
            "section {} needs {} cells ({}), got {}",
            entry.section,
            columns.len(),
            columns.join(", "),
            entry.cells.len()
        );
        ensure!(
            entry.cells.iter().map(String::len).sum::<usize>() <= MAX_TEXT,
            "table cells must total at most {MAX_TEXT} bytes"
        );
        for cell in &entry.cells {
            ensure!(
                !cell.contains(['\n', '\r']) && !cell.contains(MARKER_PREFIX),
                "a table cell is one line without jtasks progress markers"
            );
        }
    }
    Ok(())
}

/// The declared render path, checked to stay in the checkout or the jproject work folder.
pub fn declared_path(checkout: &Path, path: &Path) -> Result<PathBuf> {
    crate::resources::identity::Identity::path(checkout, path)
        .context("progress path must stay inside the checkout or the jproject work folder")?;
    let mut resolved = PathBuf::new();
    for component in checkout.join(path).components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                resolved.pop();
            }
            other => resolved.push(other.as_os_str()),
        }
    }
    Ok(resolved)
}

/// Replace the managed block of `existing` with `block`, or append it when the file has none.
/// Content outside the markers is kept byte for byte.
pub fn splice(existing: Option<&str>, block: &str) -> Result<String> {
    let Some(existing) = existing else {
        return Ok(format!("{block}\n"));
    };
    let starts = existing.matches(START).count();
    let ends = existing.matches(END).count();
    if starts == 0 && ends == 0 {
        let mut out = existing.to_owned();
        if !out.is_empty() {
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push('\n');
        }
        out.push_str(block);
        out.push('\n');
        return Ok(out);
    }
    let start = existing.find(START);
    let end = existing.find(END);
    let (Some(start), Some(end)) = (start, end) else {
        anyhow::bail!("malformed jtasks progress markers: expected one start and one end marker");
    };
    ensure!(
        starts == 1 && ends == 1 && start < end,
        "malformed jtasks progress markers: expected one start marker before one end marker"
    );
    Ok(format!(
        "{}{block}{}",
        &existing[..start],
        &existing[end + END.len()..]
    ))
}

/// Compare keys with digit runs as numbers, so `F-2` sorts before `F-10`.
pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    fn chunks(value: &str) -> Vec<(bool, &str)> {
        let mut out = Vec::new();
        let mut start = 0;
        let bytes = value.as_bytes();
        for index in 1..=bytes.len() {
            if index == bytes.len()
                || bytes[index].is_ascii_digit() != bytes[start].is_ascii_digit()
            {
                out.push((bytes[start].is_ascii_digit(), &value[start..index]));
                start = index;
            }
        }
        out
    }
    let (left, right) = (chunks(a), chunks(b));
    for ((ld, l), (rd, r)) in left.iter().zip(right.iter()) {
        let order = if *ld && *rd {
            let (l, r) = (l.trim_start_matches('0'), r.trim_start_matches('0'));
            l.len().cmp(&r.len()).then_with(|| l.cmp(r))
        } else {
            l.cmp(r)
        };
        if order.is_ne() {
            return order;
        }
    }
    left.len().cmp(&right.len()).then_with(|| a.cmp(b))
}
