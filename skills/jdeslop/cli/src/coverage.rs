use std::collections::{BTreeSet, HashSet};

use anyhow::{Context, Result, ensure};
use regex::Regex;
use serde_json::{Value, json};

use crate::locale::Locale;

const CATALOG: &str = include_str!("../../references/catalog.md");
const DETAILS: &str = include_str!("../../references/detail-checks.md");
const STATUSES: [&str; 5] = ["blocked", "exempt", "finding", "n/a", "pass"];

pub struct Catalog(Vec<Check>);

struct Check {
    id: &'static str,
    details: Vec<&'static str>,
}

fn table_ids(table: &'static str, pattern: &str, error: &str) -> Result<Vec<&'static str>> {
    let pattern = Regex::new(pattern)?;
    let ids: Vec<_> = pattern
        .captures_iter(table)
        .map(|row| row.get(1).unwrap().as_str())
        .collect();
    ensure!(
        !ids.is_empty() && ids.iter().copied().collect::<HashSet<_>>().len() == ids.len(),
        "{error}"
    );
    Ok(ids)
}

fn nonempty(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.trim().is_empty())
}

impl Catalog {
    pub fn load(locale: &Locale) -> Result<Self> {
        let mut checks: Vec<_> = table_ids(
            CATALOG,
            r"(?m)^\| ([A-Z][A-Z0-9]*-\d{2}) \|",
            locale.t("The catalog is empty or contains duplicate IDs."),
        )?
        .into_iter()
        .map(|id| Check {
            id,
            details: Vec::new(),
        })
        .collect();
        let details = table_ids(
            DETAILS,
            r"(?m)^\| (([A-Z][A-Z0-9]*-\d{2})\.[a-z][a-z0-9-]*) \|",
            locale.t("The detail catalog is empty or contains duplicate IDs."),
        )?;
        for id in details {
            let parent = id.split_once('.').expect("detail catalog pattern").0;
            checks
                .iter_mut()
                .find(|check| check.id == parent)
                .with_context(|| locale.format("Detail {0} has no catalog parent.", &[&id]))?
                .details
                .push(id);
        }
        Ok(Self(checks))
    }

    pub fn initialize(&self, surfaces: &[String], locale: &Locale) -> Result<Value> {
        let names: Vec<_> = surfaces.iter().map(|name| name.trim()).collect();
        ensure!(
            !names.is_empty()
                && names.iter().all(|name| !name.is_empty())
                && names.iter().copied().collect::<HashSet<_>>().len() == names.len(),
            "{}",
            locale.t("Surface names must be nonempty and unique.")
        );
        let pending = |id: &str| json!({"id": id, "status": "pending", "evidence": ""});
        let checks: Vec<_> = self
            .0
            .iter()
            .map(|check| {
                let mut value = pending(check.id);
                if !check.details.is_empty() {
                    value["details"] =
                        Value::Array(check.details.iter().map(|id| pending(id)).collect());
                }
                value
            })
            .collect();
        Ok(
            json!({"surfaces": names.iter().map(|name| json!({"name": name, "checks": checks})).collect::<Vec<_>>()}),
        )
    }

    pub fn verify(&self, ledger: &Value, brief: bool, locale: &Locale) -> Result<u8> {
        let surfaces = ledger["surfaces"]
            .as_array()
            .filter(|surfaces| !surfaces.is_empty())
            .context(locale.t("The ledger needs at least one surface."))?;
        let ids: Vec<_> = self.0.iter().map(|check| check.id).collect();
        let mut names = HashSet::new();
        let mut validator = Validator {
            locale,
            problems: Vec::new(),
        };
        let mut checks = Totals::default();
        let mut details = Totals::default();
        let mut inherited = 0;

        for surface in surfaces {
            let Some(name) = nonempty(&surface["name"]).map(str::trim) else {
                validator.issue("Every surface needs a name.", &[]);
                continue;
            };
            if !names.insert(name) {
                validator.issue("Duplicate surface: {0}.", &[&name]);
            }
            for (id, record, status) in validator.records(&surface["checks"], &ids, name) {
                checks.add(record, status);
                let expected = &self.0.iter().find(|check| check.id == id).unwrap().details;
                if record.get("details").is_none() && matches!(STATUSES[status], "n/a" | "blocked")
                {
                    details.counts[status] += expected.len();
                    inherited += expected.len();
                    continue;
                }
                let location = format!("{name} / {id}");
                let empty = json!([]);
                let mut seen = [false; STATUSES.len()];
                for (_, detail, kind) in
                    validator.records(record.get("details").unwrap_or(&empty), expected, &location)
                {
                    details.add(detail, kind);
                    seen[kind] = true;
                }
                if seen[2] && STATUSES[status] != "finding" {
                    validator.issue(
                        "{0}: a confirmed detail requires a parent finding.",
                        &[&location],
                    );
                }
                if seen[0] && !matches!(STATUSES[status], "blocked" | "finding") {
                    validator.issue(
                        "{0}: a blocked detail requires a blocked parent or a finding.",
                        &[&location],
                    );
                }
                if STATUSES[status] == "n/a"
                    && seen
                        .iter()
                        .enumerate()
                        .any(|(i, seen)| i != status && *seen)
                {
                    validator.issue(
                        "{0}: an inapplicable parent cannot have applicable details.",
                        &[&location],
                    );
                }
            }
        }
        if !validator.problems.is_empty() {
            if !brief {
                for problem in validator.problems {
                    eprintln!("{problem}");
                }
            }
            return Ok(1);
        }
        let detail_count: usize = self.0.iter().map(|check| check.details.len()).sum();
        println!(
            "{}",
            locale.format(
                "{0} checks × {1} surfaces: {2}, findings with gaps {3}.",
                &[
                    &ids.len(),
                    &names.len(),
                    &checks.summary(locale),
                    &checks.gaps
                ]
            )
        );
        println!(
            "{}",
            locale.format(
                "{0} details × {1} surfaces: {2}, findings with gaps {3}, inherited statuses {4}.",
                &[
                    &detail_count,
                    &names.len(),
                    &details.summary(locale),
                    &details.gaps,
                    &inherited
                ]
            )
        );
        Ok(if checks.has_gaps() || details.has_gaps() {
            2
        } else {
            0
        })
    }
}

struct Validator<'a> {
    locale: &'a Locale,
    problems: Vec<String>,
}

impl Validator<'_> {
    fn issue(&mut self, key: &str, args: &[&dyn std::fmt::Display]) {
        self.problems.push(self.locale.format(key, args));
    }

    fn records<'a>(
        &mut self,
        items: &'a Value,
        expected: &[&str],
        label: &str,
    ) -> Vec<(&'a str, &'a Value, usize)> {
        let mut valid = Vec::new();
        let Some(items) = items.as_array() else {
            self.issue("{0}: records must be a list.", &[&label]);
            return valid;
        };
        let mut missing: BTreeSet<_> = expected.iter().copied().collect();
        for record in items {
            let Some(id) = nonempty(&record["id"]) else {
                self.issue("{0}: every record needs a catalog ID.", &[&label]);
                continue;
            };
            if !missing.remove(id) {
                self.issue("{0}: unexpected or duplicate ID {1}.", &[&label, &id]);
                continue;
            }
            let location = format!("{label} / {id}");
            let Some(status) = STATUSES
                .iter()
                .position(|status| record["status"] == *status)
            else {
                self.issue("{0}: unfinished or invalid status.", &[&location]);
                continue;
            };
            if nonempty(&record["evidence"]).is_none() {
                self.issue("{0}: evidence or a reason is required.", &[&location]);
            } else if let Some(gap) = record.get("gap")
                && (STATUSES[status] != "finding" || nonempty(gap).is_none())
            {
                self.issue(
                    "{0}: a gap must describe missing evidence on a finding.",
                    &[&location],
                );
            } else {
                valid.push((id, record, status));
            }
        }
        if !missing.is_empty() {
            self.issue(
                "{0}: missing IDs {1}.",
                &[&label, &missing.into_iter().collect::<Vec<_>>().join(", ")],
            );
        }
        valid
    }
}

#[derive(Default)]
struct Totals {
    counts: [usize; STATUSES.len()],
    gaps: usize,
}

impl Totals {
    fn add(&mut self, record: &Value, status: usize) {
        self.counts[status] += 1;
        self.gaps += usize::from(record.get("gap").is_some());
    }

    fn has_gaps(&self) -> bool {
        self.counts[0] > 0 || self.gaps > 0
    }

    fn summary(&self, locale: &Locale) -> String {
        STATUSES
            .iter()
            .zip(self.counts)
            .map(|(status, count)| format!("{} {count}", locale.t(status)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}
