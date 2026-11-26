#[path = "../catalog.rs"]
mod catalog;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, BufReader, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};
use zip::{ZipWriter, write::SimpleFileOptions};

type Asset = (&'static str, &'static [u8]);
include!(concat!(env!("OUT_DIR"), "/embedded.rs"));
const EXECUTABLES: [&str; 5] = ["jskills", "jproject", "jtasks", "jdeslop", "jjuicer"];

#[derive(Parser)]
#[command(version, about = "Install or package the JSkills collection")]
struct Cli {
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Install the standard collection or selected optional skills.
    Install(Install),
    /// Build a distributable ZIP from five native executables for one platform.
    Package(Package),
}
#[derive(Args)]
struct Install {
    #[arg(value_parser = clap::builder::PossibleValuesParser::new(catalog::AGENTS))]
    agent: String,
    /// Install only the named optional skills. `jmode` installs its whole pack of skills.
    #[arg(long, num_args = 1.., value_parser = clap::builder::PossibleValuesParser::new(catalog::OPTIONAL.map(|(name, _)| name)))]
    optional: Vec<String>,
    /// Override the target agent's skills directory.
    #[arg(long)]
    destination: Option<PathBuf>,
    /// Also install corresponding binaries from the extracted package into this directory.
    #[arg(long)]
    bin_dir: Option<PathBuf>,
    /// Show the proposed destinations and any conflicts.
    #[arg(long)]
    dry_run: bool,
}
#[derive(Args)]
struct Package {
    /// Directory containing the native executables.
    #[arg(long)]
    bin_dir: PathBuf,
    /// Windows uses .exe files. Linux uses files without extensions.
    #[arg(long, value_parser = ["windows", "linux"])]
    platform: String,
    /// Output archive. Its SHA-256 checksum is written alongside it.
    #[arg(long)]
    output: PathBuf,
}

fn agent_destination(agent: &str) -> Result<PathBuf> {
    let default = |key: &str, relative: &str| {
        if let Some(value) = env::var_os(key).filter(|v| !v.is_empty()) {
            Ok(PathBuf::from(value))
        } else {
            Ok(dirs::home_dir()
                .context("Cannot determine home directory; supply --destination")?
                .join(relative))
        }
    };
    let config: Result<PathBuf> = match agent {
        "claude" => default("CLAUDE_CONFIG_DIR", ".claude"),
        "codex" => default("CODEX_HOME", ".codex"),
        "opencode" => Ok(default("XDG_CONFIG_HOME", ".config")?.join("opencode")),
        _ => unreachable!(),
    };
    Ok(config?.join("skills"))
}
fn destination(path: PathBuf) -> Result<PathBuf> {
    let path = if path.starts_with("~") {
        dirs::home_dir()
            .context("Cannot determine home directory for ~")?
            .join(path.strip_prefix("~")?)
    } else {
        path
    };
    let path = std::path::absolute(path)?;
    if path.exists() && !path.is_dir() {
        bail!("The destination is not a directory: {}", path.display());
    }
    Ok(path)
}
fn exists(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}
fn executable(name: &str, windows: bool) -> String {
    if windows {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}
fn install(args: Install) -> Result<()> {
    let root = destination(match args.destination {
        Some(dir) => dir,
        None => agent_destination(&args.agent)?,
    })?;
    let skills: BTreeMap<_, _> = if args.optional.is_empty() {
        catalog::standard(&args.agent).into_iter().collect()
    } else {
        args.optional
            .iter()
            .flat_map(|name| catalog::optional(name))
            .collect()
    };
    let mut installs = vec![];
    for (name, source) in skills {
        installs.push((
            root.join(name),
            embedded(&source).with_context(|| format!("Embedded skill is missing: {source}"))?,
        ));
    }
    let mut binaries = vec![];
    if let Some(bin) = args.bin_dir {
        let bin = destination(bin)?;
        let current = env::current_exe()?;
        let source = current
            .parent()
            .context("Cannot locate the extracted package directory")?;
        let names = if args.optional.is_empty() {
            vec!["jproject", "jtasks"]
        } else {
            args.optional
                .iter()
                .map(String::as_str)
                .filter(|name| catalog::OPTIONAL_BINARIES.contains(name))
                .collect()
        };
        for name in names {
            let name = executable(name, cfg!(windows));
            let from = source.join(&name);
            if !from.is_file() {
                bail!(
                    "Missing bundled binary {}. Run the installer from the extracted JSkills ZIP.",
                    from.display()
                );
            }
            let to = bin.join(&name);
            if !binaries.iter().any(|(_, other)| other == &to) {
                binaries.push((from, to));
            }
        }
    }
    let targets = installs
        .iter()
        .map(|(path, _)| path)
        .chain(binaries.iter().map(|(_, path)| path));
    let mut conflicts = vec![];
    for path in targets {
        let present = exists(path)?;
        if args.dry_run {
            println!(
                "{} ({})",
                path.display(),
                if present { "already exists" } else { "ready" }
            );
        }
        if present {
            conflicts.push(path.display().to_string());
        }
    }
    if args.dry_run {
        return Ok(());
    }
    if !conflicts.is_empty() {
        bail!(
            "Choose another destination. These entries already exist:\n{}",
            conflicts.join("\n")
        );
    }
    fs::create_dir_all(&root)?;
    let staged = tempfile::Builder::new()
        .prefix(".jskills-install-")
        .tempdir_in(&root)?;
    for (target, files) in &installs {
        let prepared = staged
            .path()
            .join(target.file_name().context("Invalid skill destination")?);
        for (name, content) in *files {
            let path = prepared.join(name);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, content)?;
        }
    }
    for (target, _) in installs {
        if exists(&target)? {
            bail!(
                "Destination was created during installation: {}",
                target.display()
            );
        }
        fs::rename(staged.path().join(target.file_name().unwrap()), &target)?;
        println!("Installed {}", target.display());
    }
    for (source, target) in binaries {
        let parent = target.parent().context("Invalid binary destination")?;
        fs::create_dir_all(parent)?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        io::copy(
            &mut BufReader::new(fs::File::open(&source)?),
            &mut temporary,
        )?;
        temporary
            .as_file()
            .set_permissions(fs::metadata(source)?.permissions())?;
        temporary.persist_noclobber(&target)?;
        println!("Installed {}", target.display());
    }
    Ok(())
}
fn package(args: Package) -> Result<()> {
    let files = EXECUTABLES.map(|name| executable(name, args.platform == "windows"));
    for file in &files {
        let path = args.bin_dir.join(file);
        if !path.is_file() {
            bail!("Missing package executable {}", path.display());
        }
    }
    if args.output.extension().and_then(|ext| ext.to_str()) != Some("zip") {
        bail!("Use a .zip output path.");
    }
    let output = std::path::absolute(args.output)?;
    let checksum = output.with_extension("zip.sha256");
    if exists(&output)? || exists(&checksum)? {
        bail!("Archive or checksum already exists at {}", output.display());
    }
    let parent = output.parent().context("Missing output directory")?;
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    let mut archive = ZipWriter::new(file.as_file_mut());
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for name in files {
        archive.start_file(&name, options.unix_permissions(0o755))?;
        io::copy(
            &mut BufReader::new(fs::File::open(args.bin_dir.join(&name))?),
            &mut archive,
        )?;
    }
    for (name, data) in [
        ("README.md", include_bytes!("../../README.md").as_slice()),
        ("LICENSE", include_bytes!("../../skills/LICENSE").as_slice()),
        (
            "jjuicer-NOTICE.md",
            include_bytes!("../../skills/juice-it-up/NOTICE.md").as_slice(),
        ),
    ] {
        archive.start_file(name, options.unix_permissions(0o644))?;
        archive.write_all(data)?;
    }
    archive.finish()?;
    let mut hash = Sha256::new();
    io::copy(&mut BufReader::new(fs::File::open(file.path())?), &mut hash)?;
    let mut sum = tempfile::NamedTempFile::new_in(parent)?;
    writeln!(
        sum,
        "{:x}  {}",
        hash.finalize(),
        output.file_name().unwrap().to_string_lossy()
    )?;
    file.persist_noclobber(&output)?;
    sum.persist_noclobber(&checksum)?;
    println!("PACKAGED {}", output.display());
    println!("CHECKSUM {}", checksum.display());
    Ok(())
}
fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Action::Install(args) => install(args),
        Action::Package(args) => package(args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ERROR: {error:#}");
            ExitCode::FAILURE
        }
    }
}
