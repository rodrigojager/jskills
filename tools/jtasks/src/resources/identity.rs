//! Version-1 advisory identities. Explicit path scopes include their descendants;
//! glob patterns are rejected rather than silently approximated.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Identity {
    Path {
        checkout: String,
        segments: Vec<String>,
    },
    WorkPath {
        checkout: String,
        segments: Vec<String>,
    },
    Named {
        scope: Scope,
        namespace: String,
        name: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", content = "identity", rename_all = "snake_case")]
pub enum Scope {
    Checkout(String),
    /// Explicit host/environment identity, shared across participating checkouts.
    Shared(String),
}

pub fn checkout_key(checkout: &Path) -> Result<String> {
    Ok(normalize(
        &std::fs::canonicalize(checkout)?.to_string_lossy(),
    ))
}

fn normalize(text: &str) -> String {
    if cfg!(windows) {
        text.replace('\\', "/").to_lowercase()
    } else {
        text.into()
    }
}

fn resolve_path(root: &Path, value: &Path) -> Result<String> {
    ensure!(
        !value.to_string_lossy().contains(['*', '?', '[', ']']),
        "explicit file/directory scopes required; globs are unsupported"
    );
    let mut normalized = PathBuf::new();
    for component in root.join(value).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => ensure!(normalized.pop(), "path escapes root"),
            other => normalized.push(other.as_os_str()),
        }
    }
    // Resolve existing ancestors (including symlinks) even for a new file.
    let mut ancestor = normalized.as_path();
    let mut suffix = Vec::new();
    while !ancestor.exists() {
        suffix.push(
            ancestor
                .file_name()
                .context("cannot resolve path ancestor")?,
        );
        ancestor = ancestor.parent().context("cannot resolve path ancestor")?;
    }
    let mut resolved = std::fs::canonicalize(ancestor)?;
    for part in suffix.into_iter().rev() {
        resolved.push(part);
    }
    Ok(normalize(&resolved.to_string_lossy()))
}

fn relative_segments(root: &str, path: &str) -> Option<Vec<String>> {
    if path == root {
        return Some(Vec::new());
    }
    let relative = path.strip_prefix(root)?.strip_prefix('/')?;
    Some(relative.split('/').map(str::to_owned).collect())
}

impl Identity {
    pub fn path(checkout: &Path, value: &Path) -> Result<Self> {
        let checkout = std::fs::canonicalize(checkout)?;
        let checkout_key = normalize(&checkout.to_string_lossy());
        let resolved = resolve_path(&checkout, value)?;
        if let Some(segments) = relative_segments(&checkout_key, &resolved) {
            return Ok(Self::Path {
                checkout: checkout_key,
                segments,
            });
        }
        if let Some(work) = crate::storage::jproject_work_root(&checkout)
            && let Some(segments) =
                relative_segments(&normalize(&work.to_string_lossy()), &resolved)
        {
            return Ok(Self::WorkPath {
                checkout: checkout_key,
                segments,
            });
        }
        anyhow::bail!("path is outside checkout and jproject work directory")
    }

    pub(crate) fn work_path(checkout: &Path, value: &Path) -> Result<Self> {
        let checkout = std::fs::canonicalize(checkout)?;
        let work = crate::storage::jproject_work_root(&checkout)
            .context("checkout has no jproject work directory")?;
        let resolved = resolve_path(&work, value)?;
        let segments = relative_segments(&normalize(&work.to_string_lossy()), &resolved)
            .context("path is outside jproject work directory")?;
        Ok(Self::WorkPath {
            checkout: normalize(&checkout.to_string_lossy()),
            segments,
        })
    }

    pub fn named(
        checkout: &Path,
        shared_scope: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<Self> {
        ensure!(
            !namespace.trim().is_empty() && !name.trim().is_empty(),
            "namespace and resource name are required"
        );
        let scope = match shared_scope {
            Some(scope) => {
                ensure!(
                    !scope.trim().is_empty(),
                    "shared host/environment scope is required"
                );
                Scope::Shared(scope.into())
            }
            None => Scope::Checkout(checkout_key(checkout)?),
        };
        Ok(Self::Named {
            scope,
            namespace: namespace.into(),
            name: name.into(),
        })
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Path {
                    checkout: a,
                    segments: x,
                },
                Self::Path {
                    checkout: b,
                    segments: y,
                },
            )
            | (
                Self::WorkPath {
                    checkout: a,
                    segments: x,
                },
                Self::WorkPath {
                    checkout: b,
                    segments: y,
                },
            ) => a == b && (x.starts_with(y) || y.starts_with(x)),
            _ => self == other,
        }
    }
}
