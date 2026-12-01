//! Direct Antigravity CLI (`agy`) print adapter, checked against installed
//! 1.5.20 `--help` and its observed stream-json records (`init`, `step_update`,
//! `result`). Only the root result's `structured_output`, enforced natively by
//! `--json-schema`, is a native designated submission; the scoped result
//! client is also available.
use crate::{
    controller::cooldowns::Hint,
    domain::types::{Receipt, Task},
    read::output::{Record, Records, Utf8Checked},
    storage::{Store, Workspace},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{BufReader, Read},
    net::SocketAddr,
    path::{Path, PathBuf},
    process::Command,
};

pub use super::codex::PermissionMode;

fn executable() -> String {
    "agy".into()
}

/// Values `agy --effort` accepts (1.5.20 help). The model id also carries a
/// reasoning level (`gemini-4-neon-high`); `--effort` is passed only when set.
pub const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

/// Native permission mode a worker's `init` record must report: both worker
/// mappings skip approvals, so nothing waits for a review that never comes.
pub const WORKER_PERMISSION_MODE: &str = "always-proceed";

/// agy 1.5.20 offers `run_command` with asynchronous continuation plus
/// `command_status`, `wait` and `schedule` tools. No per-invocation hook that
/// refuses them was verified, so nothing is overridden; the ticket's
/// long-command section directs long work to `jtasks exec`.
pub const BACKGROUND_WORK: &str = "agy background tools (asynchronous run_command, command_status, wait, schedule) are not refused by an invocation hook; the ticket directs long work to jtasks exec";

/// jtasks autonomy to agy permission flags, the closest match to the other
/// adapters:
/// - autonomous: `--dangerously-skip-permissions` (native `always-proceed`),
///   like Codex's approval and sandbox bypass, Claude Code's
///   `bypassPermissions` and OpenCode's `--auto`.
/// - restricted: `--sandbox --dangerously-skip-permissions`: the native
///   terminal sandbox restricts commands while nothing waits for approval,
///   like Codex's `workspace-write` sandbox with `approval_policy="never"`.
///   agy's default print mode (`request-review`) is deliberately not used for
///   workers: it denies an action and ends the turn without structured output.
///   The sandbox restricts the terminal; it is not a read-only guarantee for
///   file edit tools, and it may refuse the scoped client's local connection,
///   so the native structured output stays the designated channel.
pub fn permission_flags(mode: &PermissionMode) -> &'static [&'static str] {
    match mode {
        PermissionMode::Autonomous => &["--dangerously-skip-permissions"],
        PermissionMode::Restricted => &["--sandbox", "--dangerously-skip-permissions"],
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AgyConfig {
    #[serde(default = "executable")]
    pub executable: String,
    #[serde(default)]
    pub launcher_args: Vec<String>,
    #[serde(default)]
    pub prompt: String,
    /// Native model id from `agy models`, e.g. `gemini-4-neon-high`.
    pub model: String,
    /// Accepted for the alias shape shared with jcouncil (UIs default it to
    /// `google`) and ignored: agy selects the provider from the model id.
    pub provider: Option<String>,
    /// `--effort` when set; absent keeps the native default.
    pub effort: Option<String>,
    #[serde(default)]
    pub permissions: PermissionMode,
    pub resume_attempt: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Observation {
    #[serde(default)]
    pub decoding: crate::read::output::DecodeProvenance,
    pub task_id: String,
    pub attempt_id: String,
    pub conversation_id: Option<String>,
    pub completed_turn: bool,
    pub protocol_error: Option<String>,
    pub unknown_records: usize,
    pub invalid_records: usize,
    pub activity_records: usize,
    pub raw_stdout: PathBuf,
    pub raw_stderr: PathBuf,
    pub failure_class: Option<String>,
    #[serde(default)]
    pub cooldown_hint: Hint,
    pub native_model: Option<String>,
    pub native_permissions: Option<String>,
    /// Actions the native permission mode refused, as `denied_actions[].action`.
    #[serde(default)]
    pub denied_actions: Vec<String>,
    pub result_source: Option<String>,
}

fn selector(value: &str) -> bool {
    !value.is_empty() && !value.starts_with('-') && !value.chars().any(char::is_whitespace)
}

pub(crate) fn validate(config: &AgyConfig) -> Result<()> {
    ensure!(
        selector(&config.model),
        "invalid agy model; select a nonempty native model id from agy models"
    );
    if let Some(effort) = &config.effort {
        ensure!(
            EFFORTS.contains(&effort.as_str()),
            "known-invalid agy effort {effort}; expected low, medium, high, xhigh or max"
        );
    }
    if let Some(provider) = &config.provider {
        ensure!(selector(provider), "invalid agy provider");
    }
    Ok(())
}

pub(crate) fn command(config: &AgyConfig) -> Result<Command> {
    validate(config)?;
    let configured = Path::new(&config.executable);
    #[cfg(windows)]
    let resolved = if configured.components().count() == 1 && configured.extension().is_none() {
        std::env::var_os("PATH")
            .and_then(|paths| {
                std::env::split_paths(&paths)
                    .flat_map(|dir| {
                        ["exe", "ps1", "cmd"]
                            .map(move |ext| dir.join(format!("{}.{ext}", config.executable)))
                    })
                    .find(|p| p.is_file())
            })
            .unwrap_or_else(|| configured.to_path_buf())
    } else {
        configured.to_path_buf()
    };
    #[cfg(not(windows))]
    let resolved = configured.to_path_buf();
    let extension = resolved.extension().and_then(|s| s.to_str()).unwrap_or("");
    ensure!(
        !extension.eq_ignore_ascii_case("cmd") && !extension.eq_ignore_ascii_case("bat"),
        "agy batch shims are unsupported; select the native executable or a .ps1 launcher explicitly"
    );
    let mut command = if extension.eq_ignore_ascii_case("ps1") {
        let mut command = Command::new("pwsh");
        command
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-File"])
            .arg(&resolved);
        command
    } else {
        Command::new(&resolved)
    };
    command.args(&config.launcher_args);
    Ok(command)
}

/// One stream-json user message. A prompt only on stdin with plain text input
/// is refused (`empty prompt`), and a long prompt cannot be an argument on
/// Windows, so the prompt always travels as this NDJSON line.
pub fn stream_input(prompt: &str) -> Result<Vec<u8>> {
    let mut line =
        serde_json::to_vec(&json!({"event":"user","message":{"role":"user","content":prompt}}))?;
    line.push(b'\n');
    Ok(line)
}

/// Print-mode arguments shared by workers and observers. `-p` takes the next
/// argument as its prompt, so the attached empty `-p=` leaves the prompt to
/// stdin. Slash commands and skills are not expanded from ticket text.
fn print_args(command: &mut Command, config: &AgyConfig, schema: &Path) {
    command
        .args([
            "-p=",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--disable-slash-commands",
            "--json-schema",
        ])
        .arg(schema)
        .arg("--model")
        .arg(&config.model);
    if let Some(effort) = &config.effort {
        command.arg("--effort").arg(effort);
    }
}

/// A fresh observer turn in agy's default `request-review` mode under the
/// terminal sandbox: any action needs approval, is denied and rejects the
/// review. Permission denial is not an OS sandbox.
pub(crate) fn reviewer_command(config: &AgyConfig, schema: &Path) -> Result<Command> {
    ensure!(
        config.resume_attempt.is_none(),
        "observer must use a fresh session"
    );
    let mut command = command(config)?;
    print_args(&mut command, config, schema);
    command.arg("--sandbox");
    Ok(command)
}

#[allow(clippy::too_many_arguments)]
pub fn launch(
    workspace: &Workspace,
    task: &Task,
    config: &AgyConfig,
    attempt: &str,
    endpoint: SocketAddr,
    token: &str,
    ticket: &Path,
) -> Result<crate::execution::custody::OwnedProcess> {
    validate(config)?;
    let dir = workspace.data.join("attempts").join(attempt);
    fs::create_dir_all(&dir)?;
    let schema = json!({"type":"object","additionalProperties":false,"properties":{
        "receipt_id":{"type":"string","const":format!("native-{attempt}")},
        "attempt_id":{"type":"string","const":attempt},"task_id":{"type":"string","const":task.id},
        "outcome":{"type":"string","enum":["completed","blocked","failed"]},"summary":{"type":"string","minLength":1}},
        "required":["receipt_id","attempt_id","task_id","outcome","summary"]});
    fs::write(dir.join("result-schema.json"), serde_json::to_vec(&schema)?)?;
    // The schema itself is enforced natively; asking for JSON text as well can
    // make the model nest the JSON as a string inside a schema field.
    let prompt = format!(
        "{}\n\n{}\n\nWhen the work is done, end your turn with the designated final result: the response schema is enforced natively, with receipt_id \"native-{attempt}\", attempt_id \"{attempt}\", task_id \"{}\", outcome completed, blocked or failed, and a nonempty summary. The scoped jtasks result client is also available through JTASKS_* environment variables. Helper and tool messages are evidence only.\n",
        fs::read_to_string(ticket)?,
        config.prompt,
        task.id
    );
    fs::write(dir.join("prompt.txt"), &prompt)?;
    fs::write(dir.join("prompt.ndjson"), stream_input(&prompt)?)?;
    let mut command = command(config)?;
    print_args(&mut command, config, &dir.join("result-schema.json"));
    let flags = permission_flags(&config.permissions);
    command.args(flags);
    let resume = if let Some(previous) = &config.resume_attempt {
        crate::domain::validation::identifier(previous)?;
        ensure!(previous != attempt, "cannot resume the current attempt");
        let same_task: bool = crate::storage::open_reader(&workspace.database())?
            .query_row("SELECT EXISTS(SELECT 1 FROM attempts p JOIN attempts n ON p.run_id=n.run_id AND p.task_id=n.task_id WHERE p.id=?1 AND n.id=?2 AND p.state IN ('retired','interrupted'))", [previous, attempt], |r| r.get(0))?;
        ensure!(
            same_task,
            "resume attempt is not a retired attempt in this task lineage"
        );
        let observation: Observation = serde_json::from_slice(&fs::read(
            workspace
                .data
                .join("attempts")
                .join(previous)
                .join("agy-observation.json"),
        )?)?;
        ensure!(
            observation.task_id == task.id && observation.attempt_id == *previous,
            "resume session belongs to another task"
        );
        let conversation = observation
            .conversation_id
            .context("previous attempt has no exact agy conversation")?;
        uuid::Uuid::parse_str(&conversation)
            .context("recorded agy conversation is not an exact UUID")?;
        // Exact recorded identity; never --continue (the most recent one).
        command.arg("--conversation").arg(&conversation);
        Some(conversation)
    } else {
        None
    };
    command
        .current_dir(&workspace.checkout)
        .env("JTASKS_CONTROL_ENDPOINT", endpoint.to_string())
        .env("JTASKS_RESULT_TOKEN", token)
        .env("JTASKS_ATTEMPT_ID", attempt)
        .env("JTASKS_TASK_ID", &task.id)
        .env("JTASKS_TICKET_PATH", ticket)
        .env("JTASKS_DATA_DIR", &workspace.data)
        .env("JTASKS_BIN", std::env::current_exe()?)
        .stdin(File::open(dir.join("prompt.ndjson"))?)
        .stdout(File::create(dir.join("stdout.log"))?)
        .stderr(File::create(dir.join("stderr.log"))?);
    fs::write(
        dir.join("agy-launch.json"),
        serde_json::to_vec_pretty(&json!({
        "task_id":task.id,"attempt_id":attempt,"configuration":config,"resume_conversation":resume,
        "capabilities":{"direct_execution":true,"raw_output_capture":true,"structured_native_final":true,"exact_session_resume":true,
        "result_channel":"native structured_output or scoped_client",
        "permissions":flags,"native_permission_mode":WORKER_PERMISSION_MODE,
        "provider":"ignored; agy selects the provider from the model id",
        "background_work":BACKGROUND_WORK,
        "effective_configuration":"invocation overrides recorded; native init model and permission mode observed; account access unknown",
        "limitations":["native helpers and subagents are harness-managed", "restricted --sandbox restricts the terminal, not file edit tools; it is not an OS sandbox", "native settings, MCP servers and plugins still apply", "batch shims require explicit native or PowerShell executable", "Linux deliberately detached sessions escape process-group custody"]}}))?,
    )?;
    crate::execution::custody::OwnedProcess::spawn(&mut command, &dir)
        .context("could not launch the configured agy executable")
}

/// The one record shape allowed to exceed a record: a tool step echoes its
/// output (`view_file` of a large file, a long command output). Large values
/// are skipped while streaming; only the conversation identity is kept.
#[derive(Deserialize)]
struct OversizedStep {
    #[serde(rename = "event")]
    _event: StepTag,
    step_update: OversizedStepBody,
}

#[derive(Deserialize)]
struct OversizedStepBody {
    conversation_id: String,
}

#[derive(Deserialize)]
enum StepTag {
    #[serde(rename = "step_update")]
    StepUpdate,
}

/// Stream one newline-terminated record; `None` unless all of it is a step
/// update followed only by whitespace.
fn oversized_step(span: impl Read) -> Option<String> {
    let mut input = Utf8Checked::new(span);
    let mut decoder = serde_json::Deserializer::from_reader(&mut input);
    let record = OversizedStep::deserialize(&mut decoder).ok()?;
    decoder.end().ok()?;
    Some(record.step_update.conversation_id)
}

fn classify(error: &Value) -> &'static str {
    let text = error.to_string();
    if text.to_ascii_lowercase().contains("resource_exhausted") {
        "quota_reset_unknown"
    } else {
        super::codex::classify_error(&text)
    }
}

/// Captures bytes verbatim; only complete NDJSON records are decoded. Step
/// updates are activity; only the root result can designate an outcome.
pub fn observe(dir: &Path, task: &str, attempt: &str) -> Result<(Observation, Option<Value>)> {
    let mut observation = Observation {
        decoding: Default::default(),
        task_id: task.into(),
        attempt_id: attempt.into(),
        conversation_id: None,
        completed_turn: false,
        protocol_error: None,
        unknown_records: 0,
        invalid_records: 0,
        activity_records: 0,
        raw_stdout: dir.join("stdout.log"),
        raw_stderr: dir.join("stderr.log"),
        failure_class: None,
        cooldown_hint: Hint::default(),
        native_model: None,
        native_permissions: None,
        denied_actions: vec![],
        result_source: None,
    };
    let mut final_value = None;
    let mut initialized = false;
    let mut last_turn_failure: Option<&'static str> = None;
    let mut reader = Records::new(BufReader::new(File::open(&observation.raw_stdout)?));
    while let Some(record) = reader.next_record()? {
        let Some(bytes) = record.bytes else {
            let span = format!("{}..{}", record.start, record.end);
            let last = Record {
                start: record.end - 1,
                end: record.end,
                bytes: None,
            };
            let terminated = reader.revisit(&last, |mut byte| {
                let mut last = [0];
                byte.read_exact(&mut last).map(|()| last[0] == b'\n')
            })??;
            if !terminated {
                observation.protocol_error =
                    Some(format!("incomplete record at {span}; raw capture retained"));
            } else if initialized
                && reader
                    .revisit(&record, |span| oversized_step(span))?
                    .is_some()
            {
                // A tool step is activity; it can never be a designated result.
                observation.activity_records += 1;
                continue;
            } else {
                observation.protocol_error = Some(format!(
                    "oversized record at {span} is not a verified step update; raw capture retained"
                ));
            }
            observation.invalid_records += 1;
            continue;
        };
        if bytes.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let value: Value = match serde_json::from_slice(&bytes) {
            Ok(v) => v,
            Err(_) => {
                reader.gap(record.start, record.end, "invalid_json");
                observation.invalid_records += 1;
                continue;
            }
        };
        match value["event"].as_str() {
            Some("init") => {
                let conversation = value["conversation_id"]
                    .as_str()
                    .filter(|s| uuid::Uuid::parse_str(s).is_ok())
                    .map(str::to_owned);
                if initialized && conversation != observation.conversation_id {
                    observation.protocol_error = Some(
                        "native initialization differs from initialized exact conversation".into(),
                    );
                    continue;
                }
                initialized = true;
                observation.conversation_id = conversation;
                if observation.conversation_id.is_none() {
                    observation.protocol_error =
                        Some("missing exact native conversation identity".into());
                }
                observation.native_model = value["init"]["model"].as_str().map(str::to_owned);
                observation.native_permissions =
                    value["init"]["permission_mode"].as_str().map(str::to_owned);
            }
            // Helper conversations (subagents) also report steps; none of them
            // carries completion authority.
            Some("step_update") => observation.activity_records += 1,
            Some("result") => {
                let result = &value["result"];
                if !initialized
                    || result["conversation_id"].as_str() != observation.conversation_id.as_deref()
                {
                    observation.protocol_error =
                        Some("native result differs from initialized exact conversation".into());
                    continue;
                }
                observation.completed_turn = true;
                last_turn_failure = (result["status"] != "SUCCESS").then(|| classify(result));
                for denied in result["denied_actions"].as_array().into_iter().flatten() {
                    let action = denied["action"]
                        .as_str()
                        .or_else(|| denied["display_name"].as_str())
                        .unwrap_or("unnamed action");
                    observation.denied_actions.push(action.to_owned());
                }
                if let Some(output) = result.get("structured_output").filter(|v| !v.is_null()) {
                    final_value = Some(output.clone());
                }
            }
            _ => observation.unknown_records += 1,
        }
    }
    if let Some(class) = last_turn_failure {
        observation
            .protocol_error
            .get_or_insert_with(|| "native turn failed".into());
        observation.failure_class = Some(class.into());
    }
    observation.decoding = reader.provenance();
    Ok((observation, final_value))
}

pub fn capture_interrupted(workspace: &Workspace, task: &str, attempt: &str) -> Result<()> {
    let dir = workspace.data.join("attempts").join(attempt);
    let (observation, _) = observe(&dir, task, attempt)?;
    fs::write(
        dir.join("agy-observation.json"),
        serde_json::to_vec_pretty(&observation)?,
    )?;
    Ok(())
}

/// Controller-only completion: the root result's structured_output enters the
/// same receipt transaction as the scoped client, never alongside a conflict.
pub fn finish(
    workspace: &Workspace,
    store: &mut Store,
    run: &str,
    task: &str,
    attempt: &str,
    success: bool,
) -> Result<()> {
    use rusqlite::OptionalExtension;
    let dir = workspace.data.join("attempts").join(attempt);
    let (mut observation, final_value) = observe(&dir, task, attempt)?;
    let previous: Option<String> = store
        .conn
        .query_row(
            "SELECT payload FROM receipts WHERE attempt_id=?1",
            [attempt],
            |r| r.get(0),
        )
        .optional()?;
    observation.result_source = previous.as_ref().map(|_| "scoped_client".into());
    let mut conflict = false;
    let result: Result<()> = (|| {
        ensure!(
            observation.protocol_error.is_none(),
            "native stream reported a protocol failure: {}",
            observation.protocol_error.as_deref().unwrap_or_default()
        );
        let launch: Value = serde_json::from_slice(&fs::read(dir.join("agy-launch.json"))?)?;
        if let Some(expected) = launch["resume_conversation"].as_str() {
            ensure!(
                observation.conversation_id.as_deref() == Some(expected),
                "resumed agy conversation differs from exact recorded session"
            );
        }
        if let Some(mode) = &observation.native_permissions {
            ensure!(
                Some(mode.as_str()) == launch["capabilities"]["native_permission_mode"].as_str(),
                "native agy permission mode differs from invocation"
            );
        }
        let Some(value) = final_value else {
            // A turn that ends after a denied action has no structured output;
            // report it instead of a silent missing result.
            ensure!(
                previous.is_some() || !observation.completed_turn,
                "native result lacks structured_output{}",
                if observation.denied_actions.is_empty() {
                    String::new()
                } else {
                    format!(
                        " after denied actions: {}",
                        observation.denied_actions.join(", ")
                    )
                }
            );
            return Ok(());
        };
        ensure!(
            success && observation.completed_turn && observation.conversation_id.is_some(),
            "native final lacks a successful exact-conversation terminal result"
        );
        let receipt: Receipt = serde_json::from_value(value)
            .context("native structured_output is not a designated result")?;
        ensure!(
            receipt.task_id == task
                && receipt.attempt_id == attempt
                && receipt.receipt_id == format!("native-{attempt}"),
            "native result identity differs from launch binding"
        );
        if let Some(previous) = &previous {
            let previous: Receipt = serde_json::from_str(previous)?;
            conflict = previous.outcome != receipt.outcome || previous.summary != receipt.summary;
            ensure!(!conflict, "conflicting native and scoped-client reports");
            observation.result_source = Some("deduplicated_native_and_scoped_client".into());
        } else {
            store.accept(run, attempt, &receipt)?;
            observation.result_source = Some("native_structured_output".into());
        }
        Ok(())
    })();
    if let Err(error) = result {
        let message = error.to_string();
        observation.protocol_error = Some(message.clone());
        if previous.is_none() || conflict {
            store.conn.execute(
                "UPDATE attempts SET outcome='failed',summary=?2 WHERE id=?1",
                rusqlite::params![attempt, message],
            )?;
        }
        store.conn.execute("INSERT INTO journal(run_id,task_id,attempt_id,event,detail) VALUES(?1,?2,?3,'native_result_rejected',?4)",rusqlite::params![run,task,attempt,message])?;
    }
    fs::write(
        dir.join("agy-observation.json"),
        serde_json::to_vec_pretty(&observation)?,
    )?;
    Ok(())
}
