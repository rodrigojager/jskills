mod catalog;
use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

fn include_file(encoded: &mut fs::File, folder: &Path, path: &Path) -> io::Result<()> {
    let relative = path
        .strip_prefix(folder)
        .unwrap()
        .to_str()
        .expect("Unicode asset path")
        .replace('\\', "/");
    let absolute = path.to_str().expect("Unicode absolute asset path");
    writeln!(encoded, "    ({relative:?}, include_bytes!({absolute:?})),")?;
    Ok(())
}

fn include_tree(
    encoded: &mut fs::File,
    folder: &Path,
    current: &Path,
    skill: &str,
) -> io::Result<()> {
    println!("cargo:rerun-if-changed={}", current.display());
    let mut entries = fs::read_dir(current)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let relative = path
            .strip_prefix(folder)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if [
            ".git",
            ".vendor",
            "__pycache__",
            ".test-output",
            "node_modules",
            ".juice-it-up",
            "target",
            ".build",
        ]
        .contains(&name.as_str())
            || name.ends_with(".pyc")
            || (skill == "jdeslop"
                && [
                    "scripts",
                    "review/scripts",
                    "review/tests",
                    "cli/src/windows.rs",
                ]
                .contains(&relative.as_str()))
            || (skill == "juice-it-up"
                && ["scripts/jiu.mjs", "scripts/jiu.test.mjs"].contains(&relative.as_str()))
        {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            include_tree(encoded, folder, &path, skill)?;
        } else if kind.is_file() {
            include_file(encoded, folder, &path)?;
        } else {
            return Err(io::Error::other(format!(
                "Unsupported skill asset {}",
                path.display()
            )));
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let origin = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = origin.parent().unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut encoded = fs::File::create(out.join("embedded.rs"))?;
    println!("cargo:rerun-if-changed=catalog.rs");
    writeln!(
        encoded,
        "fn embedded(source: &str) -> Option<&'static [Asset]> {{ Some(match source {{"
    )?;
    let sources = catalog::AGENTS
        .into_iter()
        .flat_map(catalog::standard)
        .chain(
            catalog::OPTIONAL
                .into_iter()
                .flat_map(|(name, _)| catalog::optional(name)),
        )
        .collect::<BTreeSet<_>>();
    for (name, source) in sources {
        let path = root.join(&source);
        if !path.join("SKILL.md").is_file() {
            return Err(io::Error::other(format!(
                "No SKILL.md in {}",
                path.display()
            )));
        }
        writeln!(encoded, "{source:?} => &[")?;
        include_tree(&mut encoded, &path, &path, &name)?;
        writeln!(encoded, "],")?;
    }
    writeln!(encoded, "_ => return None, }}) }}")?;
    Ok(())
}
