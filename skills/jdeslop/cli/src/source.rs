use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use crate::locale::Locale;
use crate::review::Edit;

pub fn target(
    root: &Path,
    name: &str,
    protected: &HashSet<PathBuf>,
    locale: &Locale,
) -> Result<PathBuf> {
    let relative = Path::new(name);
    ensure!(
        !relative.is_absolute()
            && !name.starts_with('/')
            && !name.contains(['\\', ':'])
            && !name
                .split('/')
                .any(|part| part == ".." || part.eq_ignore_ascii_case(".git")),
        "{}",
        locale.format("Invalid source path: {0}.", &[&name])
    );
    let target = root
        .join(relative)
        .canonicalize()
        .with_context(|| locale.format("Expected an existing source file: {0}.", &[&name]))?;
    ensure!(
        target.strip_prefix(root).is_ok_and(|relative| relative
            .iter()
            .all(|part| !part.eq_ignore_ascii_case(".git"))),
        "{}",
        locale.format("Source path leaves the product tree: {0}.", &[&name])
    );
    ensure!(
        target.is_file(),
        "{}",
        locale.format("Expected an existing source file: {0}.", &[&name])
    );
    ensure!(
        !protected.contains(&target),
        "{}",
        locale.format("Source plan targets a review input: {0}.", &[&name])
    );
    Ok(target)
}

struct StagedEdit {
    path: PathBuf,
    original: Vec<u8>,
    updated: Vec<u8>,
}

impl StagedEdit {
    fn replace(&mut self, edit: &Edit, locale: &Locale) -> Result<()> {
        // Preserve a BOM and preserve CRLF when all existing line endings use it.
        let uses_crlf = self.updated.windows(2).any(|pair| pair == b"\r\n")
            && self.updated.iter().enumerate().all(|(index, byte)| {
                *byte != b'\n' || index > 0 && self.updated[index - 1] == b'\r'
            });
        let encode = |text: &str| {
            let normalized = text.replace("\r\n", "\n");
            if uses_crlf {
                normalized.replace('\n', "\r\n")
            } else {
                normalized
            }
        };
        let before = encode(&edit.before);
        let after = encode(&edit.after);
        let mut matches = self
            .updated
            .windows(before.len())
            .enumerate()
            .filter_map(|(index, window)| (window == before.as_bytes()).then_some(index));
        let first = matches
            .next()
            .filter(|_| matches.next().is_none())
            .with_context(|| {
                locale.format(
                    "{0}: expected one exact match. Re-stage against current source.",
                    &[&self.name()],
                )
            })?;
        self.updated
            .splice(first..first + before.len(), after.into_bytes());
        Ok(())
    }

    fn name(&self) -> String {
        self.path
            .file_name()
            .expect("source file")
            .to_string_lossy()
            .into_owned()
    }
}

fn replace_file(path: &Path, expected: &[u8], content: &[u8], conflict: &str) -> Result<()> {
    let mut staged = tempfile::Builder::new()
        .prefix(".jdeslop-")
        .tempfile_in(path.parent().expect("source parent"))?;
    staged.write_all(content)?;
    staged
        .as_file()
        .set_permissions(fs::metadata(path)?.permissions())?;
    staged.as_file().sync_all()?;
    ensure!(
        path.canonicalize()? == path && fs::read(path)? == expected,
        "{conflict}"
    );
    staged.persist(path)?;
    Ok(())
}

pub fn apply(
    root: &Path,
    plan: &[Edit],
    protected: &HashSet<PathBuf>,
    locale: &Locale,
) -> Result<usize> {
    let mut edits = Vec::<StagedEdit>::new();
    for edit in plan {
        let path = target(root, &edit.path, protected, locale)?;
        let index = if let Some(index) = edits.iter().position(|item| item.path == path) {
            index
        } else {
            let original = fs::read(&path)?;
            edits.push(StagedEdit {
                path,
                updated: original.clone(),
                original,
            });
            edits.len() - 1
        };
        edits[index].replace(edit, locale)?;
    }
    for edit in &edits {
        ensure!(
            fs::read(&edit.path)? == edit.original,
            "{}",
            locale.format(
                "{0} changed before writing. Re-stage the correction.",
                &[&edit.name()]
            )
        );
    }
    let mut written = Vec::<&StagedEdit>::new();
    for edit in edits.iter().filter(|edit| edit.updated != edit.original) {
        let conflict = locale.format(
            "{0} changed while applying the correction.",
            &[&edit.name()],
        );
        if let Err(error) = replace_file(&edit.path, &edit.original, &edit.updated, &conflict) {
            let mut conflicts = Vec::new();
            for previous in written.into_iter().rev() {
                if replace_file(
                    &previous.path,
                    &previous.updated,
                    &previous.original,
                    locale.t("Source changed during rollback."),
                )
                .is_err()
                {
                    conflicts.push(
                        previous
                            .path
                            .strip_prefix(root)
                            .unwrap()
                            .display()
                            .to_string(),
                    );
                }
            }
            ensure!(
                conflicts.is_empty(),
                "{}",
                locale.format(
                    "{0} Rollback incomplete in {1}. Inspect before re-staging.",
                    &[&error, &conflicts.join(", ")]
                )
            );
            return Err(error);
        }
        written.push(edit);
    }
    ensure!(
        !written.is_empty(),
        "{}",
        locale.t("The prepared source plan makes no change.")
    );
    Ok(written.len())
}
