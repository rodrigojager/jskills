use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, ensure};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

mod coverage;
mod locale;
mod queue;
mod review;
mod server;
mod source;

use coverage::Catalog;
use locale::{Locale, preference_env};
use review::{Audit, Review, json_file};

#[derive(Parser)]
#[command(about = "Audit and review UI for AI slop from one directory.", version)]
struct Cli {
    #[arg(long, global = true, env = preference_env("JDESLOP_LANG", "ANTI_SLOP_LANG"), default_value = "en",
          value_parser = locale::parse_language,
          help = "Language for messages and the initial review interface")]
    lang: String,
    #[arg(long, global = true, env = preference_env("JDESLOP_THEME", "ANTI_SLOP_THEME"), default_value = "system",
          value_parser = ["light", "dark", "system"],
          help = "Initial color theme for the review interface")]
    theme: String,
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Create an audit and review manifest for one or more surfaces.
    Init {
        run: PathBuf,
        #[arg(long, required = true)]
        surface: Vec<String>,
        #[arg(long)]
        source_root: Option<PathBuf>,
        #[arg(long)]
        title: Option<String>,
    },
    /// Validate the full audit ledger. Exit 2 indicates evidence gaps.
    Audit { run: PathBuf },
    /// Open the local approval panel or build a portable HTML review.
    Review {
        run: PathBuf,
        #[arg(
            long,
            default_value_t = 8765,
            help = "Bind port (0 chooses a free port)"
        )]
        port: u16,
        #[arg(long, help = "Build the preview without starting a source queue")]
        portable: bool,
    },
    /// Report audit readiness, staged revisions and source jobs.
    Status { run: PathBuf },
    /// Build a portable HTML preview from a standalone manifest.
    Preview { manifest: PathBuf, output: PathBuf },
    /// Open a standalone review manifest with a local approval queue.
    Serve {
        manifest: PathBuf,
        #[arg(long)]
        source_root: PathBuf,
        #[arg(long)]
        state: PathBuf,
        #[arg(
            long,
            default_value_t = 8765,
            help = "Bind port (0 chooses a free port)"
        )]
        port: u16,
    },
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct RunConfig {
    version: u8,
    review_id: String,
    source_root: Option<PathBuf>,
}

impl RunConfig {
    fn open(run: &Path, locale: &Locale) -> Result<Self> {
        let path = direct_file(run.join("run.json"), locale)?;
        let config: Self = serde_json::from_value(json_file(&path)?)
            .with_context(|| locale.t("Invalid run.json.").to_owned())?;
        ensure!(
            config.version == 1 && !config.review_id.is_empty(),
            "{}",
            locale.t("Invalid run.json.")
        );
        if let Some(root) = &config.source_root {
            ensure!(
                root.is_absolute(),
                "{}",
                locale.t("The recorded source root must be absolute.")
            );
        }
        Ok(config)
    }
}

fn direct_file(path: PathBuf, locale: &Locale) -> Result<PathBuf> {
    match fs::symlink_metadata(&path) {
        Ok(meta) => ensure!(
            meta.is_file() && path.canonicalize()? == path,
            "{}",
            locale.format("Expected a regular file at {0}.", &[&display_path(&path)])
        ),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    Ok(path)
}

fn output_file(path: &Path, locale: &Locale) -> Result<PathBuf> {
    let name = path
        .file_name()
        .context(locale.t("Choose an output file."))?;
    let parent = path.parent().context(locale.t("Choose an output file."))?;
    direct_file(
        if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        }
        .canonicalize()?
        .join(name),
        locale,
    )
}

fn source_root(root: &Path, locale: &Locale) -> Result<PathBuf> {
    let resolved = root
        .canonicalize()
        .with_context(|| format!("{} {}", locale.t("Open"), root.display()))?;
    ensure!(
        resolved.is_dir(),
        "{}",
        locale.t("Source root must be a directory.")
    );
    Ok(resolved)
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut file = File::create_new(path)?;
    serde_json::to_writer_pretty(&mut file, value)?;
    file.write_all(b"\n")?;
    Ok(())
}

fn init(
    run: &Path,
    surfaces: &[String],
    root: Option<PathBuf>,
    title: Option<String>,
    locale: &Locale,
) -> Result<()> {
    let name = run
        .file_name()
        .context(locale.t("Choose a new run directory."))?;
    let parent = run
        .parent()
        .context(locale.t("Choose a new run directory."))?;
    let ledger = Catalog::load(locale)?.initialize(surfaces, locale)?;
    let source_root = root
        .as_deref()
        .map(|root| source_root(root, locale))
        .transpose()?;
    fs::create_dir_all(parent)?;
    let parent = parent.canonicalize()?;
    let run = parent.join(name);
    ensure!(
        !run.try_exists()?,
        "{} {}. {}",
        locale.t("Run already exists:"),
        display_path(&run),
        locale.t("Resume with audit, review or status.")
    );
    let config = RunConfig {
        version: 1,
        review_id: format!("jdeslop-{}", Uuid::new_v4().simple()),
        source_root,
    };
    let staging = tempfile::Builder::new()
        .prefix(".jdeslop-")
        .tempdir_in(parent)?;
    let pending = staging.path().join("run");
    fs::create_dir(&pending)?;
    let manifest_surfaces: Vec<_> = surfaces
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let sequence = index + 1;
            json!({
                "id": format!("surface-{sequence}"),
                "title": name.trim(),
                "baseline": format!("baseline-{sequence}.html"),
                "surface": name.trim()
            })
        })
        .collect();
    let manifest = json!({
        "reviewId": config.review_id,
        "title": title.unwrap_or_else(|| name.to_string_lossy().into_owned()),
        "context": "",
        "ledger": "coverage.json",
        "surfaces": manifest_surfaces,
        "fixes": []
    });
    write_json(&pending.join("coverage.json"), &ledger)?;
    write_json(&pending.join("review.json"), &manifest)?;
    write_json(&pending.join("run.json"), &config)?;
    fs::rename(&pending, &run)
        .with_context(|| format!("{} {}", locale.t("Create"), display_path(&run)))?;
    println!("{} {}", locale.t("Created run:"), display_path(&run));
    println!(
        "{}",
        locale.t(
            "Fill coverage.json with audit evidence and stage baselines and fixes in review.json."
        )
    );
    Ok(())
}

fn display_path(path: &Path) -> String {
    let path = path.display().to_string();
    if let Some(network) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{network}")
    } else {
        path.strip_prefix(r"\\?\").unwrap_or(&path).to_owned()
    }
}

fn show_status(review: &Review, jobs: &[queue::Job], has_root: bool, locale: &Locale) {
    println!(
        "{}",
        locale.format(
            "Review: {0} surfaces, {1} staged corrections.",
            &[&review.surface_count(), &review.fixes.len()]
        )
    );
    for fix in &review.fixes {
        let job = jobs.iter().find(|job| job.id == fix.id);
        let status =
            job.map(|job| job.status.as_str())
                .unwrap_or(if has_root && !fix.plan.is_empty() {
                    "awaiting approval"
                } else {
                    "preview only"
                });
        let detail = job
            .filter(|job| !job.detail.is_empty())
            .map(|job| format!(" | {}", job.detail))
            .unwrap_or_default();
        println!(
            "{} r{} | {} | {}{detail}",
            fix.id,
            fix.revision,
            locale.t(status),
            fix.title
        );
    }
    if jobs.iter().any(|job| job.status == "applied") {
        println!(
            "{}",
            locale.t(
                "Applied means the source edit was written. Record product verification separately."
            )
        );
    }
}

enum RunAction {
    Audit,
    Status,
    Review { port: u16, portable: bool },
}

fn work_on_run(path: &Path, action: RunAction, locale: &Locale, theme: &str) -> Result<u8> {
    let path = path
        .canonicalize()
        .with_context(|| format!("{} {}", locale.t("Open run"), path.display()))?;
    let config = RunConfig::open(&path, locale)?;
    let coverage = direct_file(path.join("coverage.json"), locale)?;
    let ledger = json_file(&coverage)?;
    let result =
        Catalog::load(locale)?.verify(&ledger, matches!(action, RunAction::Status), locale)?;
    if let RunAction::Audit = action {
        return Ok(result);
    }
    if result == 1 {
        eprintln!(
            "{}",
            locale.t("Audit incomplete or invalid. Run audit for the full report.")
        );
        return Ok(1);
    }
    if result == 2 {
        println!(
            "{}",
            locale
                .t("Audit has evidence gaps. Review confirmed corrections and leave gaps visible.")
        );
    }
    let manifest = direct_file(path.join("review.json"), locale)?;
    let mut review = Review::compile(
        &manifest,
        Some(Audit {
            path: &coverage,
            ledger: &ledger,
            review_id: &config.review_id,
        }),
        locale,
    )
    .with_context(|| locale.t("Review needs preparation").to_owned())?;
    let state = direct_file(path.join("queue.sqlite3"), locale)?;
    let root = config
        .source_root
        .as_deref()
        .map(|root| source_root(root, locale))
        .transpose()?;
    if let RunAction::Review { port, portable } = action {
        let output = direct_file(path.join("review.html"), locale)?;
        review.inputs.insert(path.join("run.json"));
        if let Some(root) = root
            && !portable
            && review.has_plans()
        {
            review.inputs.insert(output);
            server::serve(review, state, root, port, locale, theme)?;
        } else {
            review.inputs.insert(state);
            review.write(&output, locale, theme)?;
            println!(
                "{}",
                locale.format(
                    "Built portable review: {0} ({1} corrections).",
                    &[&display_path(&output), &review.fixes.len()]
                )
            );
        }
    } else {
        let jobs = root
            .as_deref()
            .map(|root| queue::read(&state, root, &review, locale))
            .transpose()?
            .unwrap_or_default();
        show_status(&review, &jobs, root.is_some(), locale);
    }
    Ok(0)
}

fn run(cli: Cli) -> Result<u8> {
    let locale = Locale(cli.lang);
    let theme = &cli.theme;
    match cli.action {
        Action::Init {
            run,
            surface,
            source_root,
            title,
        } => init(
            &std::env::current_dir()?.join(run),
            &surface,
            source_root,
            title,
            &locale,
        )?,
        Action::Audit { run } => return work_on_run(&run, RunAction::Audit, &locale, theme),
        Action::Status { run } => return work_on_run(&run, RunAction::Status, &locale, theme),
        Action::Review {
            run,
            port,
            portable,
        } => return work_on_run(&run, RunAction::Review { port, portable }, &locale, theme),
        Action::Preview { manifest, output } => {
            let review = Review::compile(&manifest, None, &locale)?;
            let checks = review.write(&output_file(&output, &locale)?, &locale, theme)?;
            println!(
                "{}",
                locale.format(
                    "Built {0} with {1} checks and {2} corrections.",
                    &[&output.display(), &checks, &review.fixes.len()]
                )
            );
        }
        Action::Serve {
            manifest,
            source_root: root,
            state,
            port,
        } => server::serve(
            Review::compile(&manifest, None, &locale)?,
            output_file(&state, &locale)?,
            source_root(&root, &locale)?,
            port,
            &locale,
            theme,
        )?,
    }
    Ok(0)
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let locale = Locale::from_args(&args);
    let command = locale.localize_command(Cli::command());
    let cli = Cli::from_arg_matches(
        &command
            .clone()
            .try_get_matches_from(&args)
            .unwrap_or_else(|error| locale.report_parse_error(error, &command)),
    )
    .unwrap_or_else(|error| locale.report_parse_error(error, &command));
    match run(cli) {
        Ok(code) => code.into(),
        Err(error) => {
            eprintln!("jdeslop: {error:#}");
            ExitCode::FAILURE
        }
    }
}
