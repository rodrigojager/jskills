mod flow;
mod ledger;
mod motion;
mod server;

use anyhow::{Context, Result, anyhow};
use chrono::{SecondsFormat, Utc};
use regex::Regex;
use serde_json::{Value as V, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env, fmt, fs,
    io::Write,
    path::{Component, Path, PathBuf},
    process::{Command, ExitCode},
    sync::LazyLock,
};

type Map = serde_json::Map<String, V>;
const PHASES: &[&str] = &[
    "E0", "E1", "E2", "E3", "E4", "E5", "E6", "E7", "E8", "closed",
];
const CLI_LOCALES: &str = include_str!("../../scripts/cli-locales.json");
static LOCALES: LazyLock<V> =
    LazyLock::new(|| serde_json::from_str(CLI_LOCALES).expect("embedded CLI locale JSON"));
static PLACEHOLDER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{(\d+)\}").unwrap());

#[derive(Debug)]
struct Refusal(String);
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for Refusal {}
fn refuse<T>(text: impl Into<String>) -> Result<T> {
    Err(Refusal(text.into()).into())
}

#[derive(Clone)]
struct Locale {
    language: String,
    theme: String,
}
impl Locale {
    fn new(language: &str, theme: &str) -> Result<Self> {
        let language = language_code(language).ok_or_else(|| {
            anyhow!(
                "Unsupported language. Choose {}.",
                LOCALES
                    .as_object()
                    .unwrap()
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
        let locale = Self {
            language,
            theme: theme.into(),
        };
        if !matches!(theme, "light" | "dark" | "system") {
            return Err(anyhow!(locale.text("Use --theme light, dark or system.")));
        }
        Ok(locale)
    }
    fn text(&self, key: &str) -> String {
        self.format(key, &[])
    }
    fn format(&self, key: &str, values: &[&str]) -> String {
        let template = LOCALES[&self.language][key]
            .as_str()
            .or_else(|| motion::lab_text(&self.language, key))
            .unwrap_or(key);
        PLACEHOLDER
            .replace_all(template, |caps: &regex::Captures<'_>| {
                let index = caps[1].parse::<usize>().unwrap_or(usize::MAX);
                values.get(index).copied().unwrap_or(&caps[0]).to_string()
            })
            .into_owned()
    }
    fn with_language(&self, value: &str) -> Self {
        Self {
            language: language_code(value).unwrap_or_else(|| self.language.clone()),
            theme: self.theme.clone(),
        }
    }
}
fn language_code(value: &str) -> Option<String> {
    let requested = if value.eq_ignore_ascii_case("pt") {
        "pt-br"
    } else {
        value
    };
    LOCALES
        .as_object()?
        .keys()
        .find(|k| k.eq_ignore_ascii_case(requested))
        .cloned()
}

struct Args {
    pos: Vec<String>,
    opts: HashMap<String, Vec<String>>,
    locale: Locale,
    root: PathBuf,
}
impl Args {
    fn parse(tokens: Vec<String>, locale: Locale) -> Result<Self> {
        let mut pos = vec![];
        let mut opts = HashMap::new();
        let mut tokens = tokens.into_iter().peekable();
        while let Some(token) = tokens.next() {
            if let Some(key) = token.strip_prefix("--") {
                let mut values = vec![];
                while tokens.peek().is_some_and(|s| !s.starts_with("--")) {
                    values.push(tokens.next().unwrap());
                }
                opts.insert(key.to_string(), values);
            } else {
                pos.push(token);
            }
        }
        let mut args = Self {
            pos,
            opts,
            locale,
            root: PathBuf::new(),
        };
        args.root = match args
            .opt("state")
            .or_else(|| env::var("JIU_STATE").ok().filter(|s| !s.is_empty()))
        {
            Some(root) => absolute(root)?,
            None => default_root()?,
        };
        Ok(args)
    }
    fn opt(&self, k: &str) -> Option<String> {
        self.opts
            .get(k)
            .filter(|v| !v.is_empty())
            .map(|v| v.join(" "))
            .filter(|s| !s.is_empty())
    }
    fn list(&self, k: &str) -> Vec<String> {
        self.opts.get(k).cloned().unwrap_or_default()
    }
    fn has(&self, k: &str) -> bool {
        self.opts.contains_key(k)
    }
    fn pos(&self, i: usize) -> &str {
        self.pos.get(i).map(String::as_str).unwrap_or("")
    }
    fn required(&self, k: &str, message: &str) -> Result<String> {
        self.opt(k)
            .ok_or_else(|| anyhow!(self.locale.text(message)))
    }
    fn quote(&self) -> Result<String> {
        self.required(
            "quote",
            r#"User decisions require --quote "<exact words from the user>"."#,
        )
    }
    fn run_dir(&self) -> Result<PathBuf> {
        let id = self.pos(0);
        if id.is_empty() {
            return Err(anyhow!(
                self.locale.text("Provide the run ID (e.g. R-001).")
            ));
        }
        let runs = self.root.join("runs");
        let dir = runs.join(id);
        if numeric_id(id, "R-").is_none() || !dir.join("run.json").is_file() {
            return Err(anyhow!(self.locale.format(
                "Run {0} not found in {1}.",
                &[id, &runs.to_string_lossy()]
            )));
        }
        Ok(dir)
    }
}

fn absolute(path: impl AsRef<Path>) -> Result<PathBuf> {
    let path = std::path::absolute(path)?;
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            _ => out.push(part.as_os_str()),
        }
    }
    Ok(out)
}
fn default_root() -> Result<PathBuf> {
    let cwd = env::current_dir()?;
    for parent in cwd.ancestors() {
        let Ok(entries) = fs::read_dir(parent) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(content) = fs::read_to_string(path.join("WORKSPACE.md")) else {
                continue;
            };
            let mut lines = content.lines();
            if lines.next() != Some("---") {
                continue;
            }
            let fields = lines
                .take_while(|l| *l != "---")
                .filter_map(|l| l.split_once(':'))
                .collect::<HashMap<_, _>>();
            if fields.get("jproject").is_some_and(|v| v.trim() == "1")
                && fields
                    .get("work_dir")
                    .is_none_or(|v| absolute(parent.join(v.trim())).is_ok_and(|p| p == path))
            {
                return Ok(path.join("30-plan/juice-it-up"));
            }
        }
    }
    Ok(cwd.join(".juice-it-up"))
}
fn numeric_id(id: &str, prefix: &str) -> Option<u64> {
    let n = id.strip_prefix(prefix)?;
    if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    n.parse().ok()
}
fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}
fn st(value: &V) -> &str {
    value.as_str().unwrap_or_default()
}
fn arr(value: &V) -> &[V] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn strs(value: &V) -> Vec<String> {
    arr(value)
        .iter()
        .filter_map(V::as_str)
        .map(str::to_owned)
        .collect()
}
fn truth(value: &V) -> bool {
    match value {
        V::Null => false,
        V::Bool(b) => *b,
        V::Number(n) => n.as_f64().is_some_and(|n| n != 0.0),
        V::String(s) => !s.is_empty(),
        _ => true,
    }
}
fn read(path: impl AsRef<Path>) -> Result<V> {
    let path = path.as_ref();
    (|| -> Result<V> { Ok(serde_json::from_slice(&fs::read(path)?)?) })()
        .with_context(|| format!("Could not read {}", path.display()))
}
fn write(path: impl AsRef<Path>, value: &V) -> Result<()> {
    let path = path.as_ref();
    let mut temporary = tempfile::NamedTempFile::new_in(path.parent().context("missing parent")?)?;
    serde_json::to_writer_pretty(&mut temporary, value)?;
    writeln!(&mut temporary)?;
    temporary.persist(path)?;
    Ok(())
}
fn jsonl(path: PathBuf) -> Result<Vec<V>> {
    match fs::read_to_string(&path) {
        Ok(content) => content
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                Ok(serde_json::from_str(line)
                    .with_context(|| format!("Invalid record in {}", path.display()))?)
            })
            .collect(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(error) => Err(error.into()),
    }
}
fn append(path: PathBuf, entry: V) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?;
    let mut record = Map::from_iter([("ts".to_string(), json!(now()))]);
    record.extend(
        entry
            .as_object()
            .context("log entry must be an object")?
            .clone(),
    );
    let mut line = serde_json::to_vec(&record)?;
    line.push(b'\n');
    file.write_all(&line)?;
    Ok(())
}
fn log(dir: &Path, entry: V) -> Result<()> {
    append(dir.join("decisions.jsonl"), entry)
}
fn sha(data: impl AsRef<[u8]>) -> String {
    format!("sha256:{:x}", Sha256::digest(data))
}
fn lock(path: &Path) -> Result<fs::File> {
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    file.lock()?;
    Ok(file)
}
fn rel(base: &Path, file: &Path) -> String {
    pathdiff::diff_paths(file, base)
        .unwrap_or_else(|| file.to_path_buf())
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/")
}
fn hash_paths(paths: &[String], base: &Path) -> Result<V> {
    fn walk(
        path: &Path,
        base: &Path,
        hash: &mut Sha256,
        ancestors: &mut Vec<PathBuf>,
    ) -> Result<()> {
        const IGNORE: &[&str] = &[
            "node_modules",
            ".git",
            ".next",
            "dist",
            "build",
            ".juice-it-up",
            ".turbo",
            ".cache",
        ];
        if path.is_dir() {
            let resolved = path.canonicalize()?;
            if ancestors.contains(&resolved) {
                return Err(anyhow!("Directory cycle at {}", path.display()));
            }
            ancestors.push(resolved);
            let mut entries = fs::read_dir(path)?.collect::<std::io::Result<Vec<_>>>()?;
            entries.sort_by_cached_key(|e| {
                e.file_name()
                    .to_string_lossy()
                    .encode_utf16()
                    .collect::<Vec<_>>()
            });
            for entry in entries {
                if !IGNORE.contains(&entry.file_name().to_string_lossy().as_ref()) {
                    walk(&entry.path(), base, hash, ancestors)?;
                }
            }
            ancestors.pop();
        } else {
            hash.update(format!("{}\n", rel(base, path)));
            hash.update(fs::read(path)?);
        }
        Ok(())
    }
    let mut digest = Sha256::new();
    let mut missing = vec![];
    let mut paths = paths.to_vec();
    paths.sort_by_cached_key(|p| p.encode_utf16().collect::<Vec<_>>());
    for path in paths {
        let file = absolute(base.join(&path))?;
        if file.exists() {
            walk(&file, base, &mut digest, &mut vec![])?;
        } else {
            digest.update(format!("missing:{path}\n"));
            missing.push(path);
        }
    }
    Ok(json!({"hash":format!("sha256:{:x}",digest.finalize()),"missing":missing}))
}
fn git(code: &V) -> V {
    let get = |args: &[&str]| -> Option<String> {
        let result = Command::new("git")
            .arg("-C")
            .arg(code.as_str()?)
            .args(args)
            .output()
            .ok()?;
        result
            .status
            .success()
            .then(|| String::from_utf8_lossy(&result.stdout).trim().to_string())
    };
    match (
        get(&["rev-parse", "HEAD"]),
        get(&["rev-parse", "--abbrev-ref", "HEAD"]),
        get(&["status", "--porcelain"]),
    ) {
        (Some(head), Some(branch), Some(status)) => {
            json!({"head":head,"branch":branch,"dirty":!status.is_empty()})
        }
        _ => V::Null,
    }
}

struct State {
    run: V,
    opps: V,
}
impl State {
    fn load(dir: &Path) -> Result<Self> {
        Ok(Self {
            run: read(dir.join("run.json"))?,
            opps: read(dir.join("opportunities.json"))?,
        })
    }
    fn save(&mut self, dir: &Path) -> Result<()> {
        self.run["updated"] = json!(now());
        write(dir.join("opportunities.json"), &self.opps)?;
        write(dir.join("run.json"), &self.run)
    }
    fn all(&self) -> &[V] {
        arr(&self.opps["opportunities"])
    }
    fn all_mut(&mut self) -> Result<&mut Vec<V>> {
        self.opps["opportunities"]
            .as_array_mut()
            .context("Missing opportunities array")
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Reference {
    opp: usize,
    variant: Option<usize>,
    revision: Option<usize>,
}
impl Reference {
    fn parse(state: &State, reference: &str, exact: bool, l: &Locale) -> Result<Self> {
        let parts = reference.trim().split('/').collect::<Vec<_>>();
        if parts.len() > 3
            || numeric_id(parts[0], "O-").is_none()
            || parts.get(1).is_some_and(|v| numeric_id(v, "V").is_none())
            || parts.get(2).is_some_and(|v| numeric_id(v, "r").is_none())
        {
            return Err(anyhow!(l.format(
                r#"Invalid reference "{0}". Use O-01, O-01/V2 or O-01/V2/r3."#,
                &[reference]
            )));
        }
        let opp = state
            .all()
            .iter()
            .position(|o| o["id"] == parts[0])
            .ok_or_else(|| {
                anyhow!(l.format("Opportunity {0} does not exist in this run.", &[parts[0]]))
            })?;
        let mut result = Self {
            opp,
            variant: None,
            revision: None,
        };
        if let Some(variant) = parts.get(1) {
            result.variant = Some(
                arr(&result.op(state)["variants"])
                    .iter()
                    .position(|v| v["id"] == *variant)
                    .ok_or_else(|| {
                        anyhow!(l.format("Variant {0}/{1} does not exist.", &[parts[0], variant]))
                    })?,
            );
            let revisions = arr(&result.var(state)["revisions"]);
            let latest = revisions.last().context("Variant has no revisions")?["rev"].to_string();
            if let Some(rev) = parts.get(2) {
                result.revision = Some(
                    revisions
                        .iter()
                        .position(|r| r["rev"].as_u64() == numeric_id(rev, "r"))
                        .ok_or_else(|| {
                            anyhow!(l.format(
                                "Revision {0} does not exist (latest: r{1}).",
                                &[reference, &latest]
                            ))
                        })?,
                );
            } else if exact {
                return Err(anyhow!(l.format(
                    r#"Ambiguous reference "{0}": give the exact revision (e.g.: {1}/{2}/r{3})."#,
                    &[reference, parts[0], variant, &latest]
                )));
            }
        }
        if exact && result.revision.is_none() {
            return Err(anyhow!("Provide an exact alternative revision."));
        }
        Ok(result)
    }
    fn op(self, s: &State) -> &V {
        &s.all()[self.opp]
    }
    fn op_mut(self, s: &mut State) -> &mut V {
        &mut s.opps["opportunities"][self.opp]
    }
    fn var(self, s: &State) -> &V {
        &self.op(s)["variants"][self.variant.unwrap()]
    }
    fn var_mut(self, s: &mut State) -> &mut V {
        &mut self.op_mut(s)["variants"][self.variant.unwrap()]
    }
    fn rev(self, s: &State) -> &V {
        &self.var(s)["revisions"][self.revision.unwrap()]
    }
    fn rev_mut(self, s: &mut State) -> &mut V {
        &mut self.var_mut(s)["revisions"][self.revision.unwrap()]
    }
    fn name(self, s: &State) -> String {
        ref_name(self.op(s), self.var(s), self.rev(s))
    }
    fn latest(self, s: &State) -> bool {
        self.revision
            .is_some_and(|i| i + 1 == arr(&self.var(s)["revisions"]).len())
    }
}
fn ref_name(o: &V, v: &V, r: &V) -> String {
    format!("{}/{}/r{}", st(&o["id"]), st(&v["id"]), r["rev"])
}
fn revisions(o: &V) -> impl Iterator<Item = (&V, &V)> {
    arr(&o["variants"])
        .iter()
        .flat_map(|v| arr(&v["revisions"]).iter().map(move |r| (v, r)))
}
fn roles(run: &V) -> &[&'static str] {
    match st(&run["workflow"]) {
        "full" => &[
            "ux",
            "art-direction",
            "motion-media",
            "a11y-perf",
            "seasonal",
        ],
        "motion" => &["motion-media"],
        "seasonal" => &["seasonal"],
        _ => &["ux", "art-direction", "motion-media", "a11y-perf"],
    }
}
fn evidence(dir: &Path, name: &str) -> bool {
    dir.join("evidence")
        .join(name)
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() > 0)
}
fn gaps(dir: &Path, run: &V, l: &Locale) -> Vec<String> {
    let mut result = vec![];
    if !evidence(dir, "recon.md") {
        result.push(l.text("E1 recon: evidence/recon.md is missing or empty."));
    }
    for role in roles(run) {
        if !evidence(dir, &format!("{role}.md"))
            && !truth(&run["skippedStages"][format!("e2.{role}")])
        {
            result.push(l.format(r#"E2 {0}: evidence/{1}.md is missing (or record why it does not apply: skip-stage {2} e2.{3} --reason "...")."#,&[role,role,st(&run["id"]),role]));
        }
    }
    if !evidence(dir, "consolidated.md") {
        result.push(l.text("E2 consolidation: evidence/consolidated.md is missing or empty."));
    }
    if !truth(&run["workflow"])
        && !truth(&run["seasonal"]["offered"])
        && !truth(&run["seasonal"]["requested"])
    {
        result.push(l.format("E3 seasonal offer: add the one-line seasonal offer to the E3 presentation, then set {0} seasonal.offered true.",&[st(&run["id"])]));
    }
    result
}
fn gate(dir: &Path, run: &V, action: &str, l: &Locale) -> Result<()> {
    let problems = gaps(dir, run, l);
    if problems.is_empty() {
        return Ok(());
    }
    refuse(l.format(
        "Stage gate refused {0}: earlier stages are incomplete. Missing:\n  - {1}",
        &[action, &problems.join("\n  - ")],
    ))
}
fn global() -> Result<(Vec<String>, Locale)> {
    let mut lang = env::var("JIU_LANG").unwrap_or_else(|_| "en".into());
    let mut theme = env::var("JIU_THEME").unwrap_or_else(|_| "system".into());
    let mut remaining = vec![];
    let mut args = env::args().skip(1).peekable();
    while let Some(arg) = args.next() {
        let (name, value) = arg
            .split_once('=')
            .map_or((arg.as_str(), None), |(k, v)| (k, Some(v.to_string())));
        match name {
            "--lang" | "--theme" => {
                let value = value
                    .or_else(|| args.next_if(|s| !s.starts_with('-')))
                    .unwrap_or_default();
                if name == "--lang" {
                    lang = value;
                } else {
                    theme = value;
                }
            }
            _ => remaining.push(arg),
        }
    }
    Ok((remaining, Locale::new(&lang, &theme)?))
}
fn run() -> Result<u8> {
    let (mut argv, locale) = global()?;
    if argv.first().is_some_and(|a| a == "--version" || a == "-V") {
        println!("jjuicer {}", env!("CARGO_PKG_VERSION"));
        return Ok(0);
    }
    if argv.is_empty() || argv.iter().any(|s| s == "--help" || s == "-h") || argv[0] == "help" {
        print!("{}", server::help(&locale));
        return Ok(0);
    }
    let action = argv.remove(0);
    let mut args = Args::parse(argv, locale)?;
    if args.has("json") && matches!(action.as_str(), "batch" | "show") {
        args.locale.language = "en".into();
    }
    match action.as_str() {
        "init" => return flow::init(&args),
        "list" => return flow::list(&args),
        "motion" if args.pos(0) == "list" => return motion::list(&args),
        "show" | "next" | "validate" | "set" | "skip-stage" | "opp-add" | "variant-add"
        | "variant-revise" | "decide" | "recommend" | "batch" | "approve-all" | "work"
        | "preview-set" | "composition-set" | "reviewed" | "ruling" | "rulings" | "fingerprint"
        | "check-stale" | "media" | "task" | "events-ingest" | "motion" | "serve" => {}
        _ => {
            return Err(anyhow!(
                args.locale
                    .format(r#"Unknown command: {0}. Use "help"."#, &[&action])
            ));
        }
    }
    if action == "motion" {
        if args.pos(0) != "stage" {
            return Err(anyhow!("Use motion list or motion stage."));
        }
        args.pos.remove(0);
    }
    let dir = args.run_dir()?;
    if action == "serve" {
        server::serve(&args, &dir)?;
        return Ok(0);
    }
    let _lock = lock(&dir.join(".controller.lock"))?;
    let mut state = State::load(&dir)?;
    match action.as_str() {
        "media" | "task" | "fingerprint" | "check-stale" | "next" | "show" | "validate"
        | "ruling" | "rulings" | "reviewed" => ledger::handle(&action, &args, &dir, &mut state),
        "events-ingest" | "motion" => motion::handle(&action, &args, &dir, &mut state),
        _ => flow::handle(&action, &args, &dir, &mut state),
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            let locale = global().ok().map(|(_, l)| l).unwrap_or(Locale {
                language: "en".into(),
                theme: "system".into(),
            });
            eprintln!("{}", locale.format("ERROR: {0}", &[&format!("{error:#}")]));
            ExitCode::from(if error.is::<Refusal>() { 3 } else { 1 })
        }
    }
}
