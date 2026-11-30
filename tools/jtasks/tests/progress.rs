mod support;
use jtasks::{
    controller::progress::record,
    domain::{progress::Entry, types::Task},
    resources::ControllerGuard,
    storage::{Store, Workspace},
};
use serde_json::{Value, json};
use std::fs;
use support::{Fixture, task};

fn workspace(f: &Fixture) -> Workspace {
    Workspace::resolve(&f.root, Some(&f.data)).unwrap()
}

fn plan(f: &Fixture, progress: Value, tasks: Value) -> std::path::PathBuf {
    let path = f.root.join("plan.json");
    fs::write(
        &path,
        serde_json::to_vec(&json!({"schema_version":1,"completion":"judgment","operation_placement":"none","progress":progress,"tasks":tasks})).unwrap(),
    )
    .unwrap();
    path
}

fn import(f: &Fixture, progress: Value, tasks: Value) {
    let path = plan(f, progress, tasks);
    let output = f.call(&["import", path.to_str().unwrap(), "--run", "demo"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn sections() -> Value {
    json!({"sections":[
        {"name":"findings","title":"Findings","columns":["ID","Status","Fix"],"order":"key"},
        {"name":"slices","title":"Slices"}
    ]})
}

fn text(section: &str, key: &str, body: &str) -> Entry {
    Entry {
        section: section.into(),
        key: key.into(),
        text: Some(body.into()),
        cells: Vec::new(),
        remove: false,
    }
}

fn row(key: &str, cells: &[&str]) -> Entry {
    Entry {
        section: "findings".into(),
        key: key.into(),
        text: None,
        cells: cells.iter().map(|c| c.to_string()).collect(),
        remove: false,
    }
}

fn removal(section: &str, key: &str) -> Entry {
    Entry {
        section: section.into(),
        key: key.into(),
        text: None,
        cells: Vec::new(),
        remove: true,
    }
}

/// Open the writer and start attempt `a1` of task `A`.
fn running(f: &Fixture) -> (Workspace, ControllerGuard) {
    let w = workspace(f);
    let guard = ControllerGuard::acquire(&w.git_dir).unwrap();
    {
        let mut store = Store::open(&w, &guard).unwrap();
        let native: Task = serde_json::from_value(task("A", &[], "silent", "")).unwrap();
        store.prepare_attempt(&w, "demo", &native, "a1").unwrap();
        store.launched("a1", 42).unwrap();
    }
    (w, guard)
}

fn call(f: &Fixture, args: &[&str]) -> Value {
    let output = f.call(args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn records_replace_their_address_and_keep_attributed_history() {
    let f = Fixture::new();
    import(&f, sections(), json!([task("A", &[], "silent", "")]));
    let (w, guard) = running(&f);
    let store = Store::open(&w, &guard).unwrap();
    assert!(!record(&store, "demo", "A", "a1", &text("slices", "A", "first")).unwrap());
    // The same content again is a duplicate and adds no revision.
    assert!(record(&store, "demo", "A", "a1", &text("slices", "A", "first")).unwrap());
    assert!(!record(&store, "demo", "A", "a1", &text("slices", "A", "second")).unwrap());
    let current = call(&f, &["progress", "show", "--run", "demo"]);
    assert_eq!(current["entries"].as_array().unwrap().len(), 1);
    assert_eq!(current["entries"][0]["text"], "second");
    assert_eq!(current["entries"][0]["revision"], 2);
    assert_eq!(current["entries"][0]["task"], "A");
    assert_eq!(current["entries"][0]["attempt"], "a1");
    assert_eq!(current["contract_version"], 1);
    let history = call(&f, &["progress", "show", "--run", "demo", "--history"]);
    let revisions: Vec<_> = history["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["text"].clone())
        .collect();
    assert_eq!(revisions, vec![json!("first"), json!("second")]);

    // Tables take exactly one cell per declared column; text sections take text.
    assert!(record(&store, "demo", "A", "a1", &row("F-1", &["F-1", "open"])).is_err());
    assert!(record(&store, "demo", "A", "a1", &text("findings", "F-1", "prose")).is_err());
    let mut cells_in_text = row("A", &["x", "y", "z"]);
    cells_in_text.section = "slices".into();
    assert!(record(&store, "demo", "A", "a1", &cells_in_text).is_err());
    assert!(
        record(
            &store,
            "demo",
            "A",
            "a1",
            &row("F-1", &["F-1", "open", "a\nb"])
        )
        .is_err()
    );
    assert!(record(&store, "demo", "A", "a1", &text("notes", "bad key!", "x")).is_err());
    assert!(
        record(
            &store,
            "demo",
            "A",
            "a1",
            &text("notes", "A", "<!-- jtasks:progress:end -->")
        )
        .is_err()
    );
    assert!(
        !record(
            &store,
            "demo",
            "A",
            "a1",
            &row("F-1", &["F-1", "open", "none"])
        )
        .unwrap()
    );
    // An undeclared section is a text section.
    assert!(!record(&store, "demo", "A", "a1", &text("notes", "n1", "free note")).unwrap());

    // Removal drops the entry from current reads; history keeps every revision.
    assert!(!record(&store, "demo", "A", "a1", &removal("slices", "A")).unwrap());
    assert!(record(&store, "demo", "A", "a1", &removal("slices", "A")).unwrap());
    assert!(record(&store, "demo", "A", "a1", &removal("slices", "missing")).unwrap());
    let slices = call(
        &f,
        &["progress", "show", "--run", "demo", "--section", "slices"],
    );
    assert!(slices["entries"].as_array().unwrap().is_empty());
    let history = call(
        &f,
        &[
            "progress",
            "show",
            "--run",
            "demo",
            "--section",
            "slices",
            "--key",
            "A",
            "--history",
        ],
    );
    assert_eq!(history["entries"].as_array().unwrap().len(), 3);
    assert_eq!(history["entries"][2]["removed"], true);
    let journal: i64 = store
        .conn
        .query_row(
            "SELECT count(*) FROM journal WHERE run_id='demo' AND event='progress_recorded' AND attempt_id='a1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(journal, 5);
}

#[test]
fn only_the_active_attempt_of_its_own_task_records() {
    let f = Fixture::new();
    import(
        &f,
        sections(),
        json!([task("A", &[], "silent", ""), task("B", &[], "silent", "")]),
    );
    let (w, guard) = running(&f);
    let mut store = Store::open(&w, &guard).unwrap();
    let entry = text("slices", "A", "work");
    assert!(record(&store, "demo", "B", "a1", &entry).is_err());
    assert!(record(&store, "demo", "A", "other", &entry).is_err());
    assert!(record(&store, "other-run", "A", "a1", &entry).is_err());
    assert!(!record(&store, "demo", "A", "a1", &entry).unwrap());
    store.retire("demo", "A", "a1", Some(0), false).unwrap();
    let error = record(&store, "demo", "A", "a1", &text("slices", "A", "late"))
        .unwrap_err()
        .to_string();
    assert!(error.contains("active task attempt"), "{error}");
    // Outside a worker there is no control scope to record through.
    let output = f
        .command()
        .args([
            "progress",
            "record",
            "--section",
            "slices",
            "--key",
            "A",
            "--text",
            "x",
        ])
        .env_remove("JTASKS_CONTROL_ENDPOINT")
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[test]
fn reads_page_in_render_order_within_contract_bounds() {
    let f = Fixture::new();
    import(&f, sections(), json!([task("A", &[], "silent", "")]));
    let (w, guard) = running(&f);
    let store = Store::open(&w, &guard).unwrap();
    for id in ["F-10", "F-2", "F-1", "F-03"] {
        record(&store, "demo", "A", "a1", &row(id, &[id, "open", "none"])).unwrap();
    }
    for key in ["z", "a"] {
        record(&store, "demo", "A", "a1", &text("slices", key, key)).unwrap();
    }
    let keys = |value: &Value| -> Vec<String> {
        value["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["key"].as_str().unwrap().to_owned())
            .collect()
    };
    // Declared sections in declared order; findings by natural key, slices by first record.
    let all = call(&f, &["progress", "show", "--run", "demo"]);
    assert_eq!(keys(&all), ["F-1", "F-2", "F-03", "F-10", "z", "a"]);
    let page = call(
        &f,
        &[
            "progress", "show", "--run", "demo", "--after", "2", "--limit", "3",
        ],
    );
    assert_eq!(keys(&page), ["F-03", "F-10", "z"]);
    assert_eq!(page["page"]["next_after"], 5);
    assert_eq!(page["page"]["has_more"], true);
    assert_eq!(page["page"]["total"], 6);
    let last = call(&f, &["progress", "show", "--run", "demo", "--after", "5"]);
    assert_eq!(keys(&last), ["a"]);
    assert_eq!(last["page"]["has_more"], false);
    for limit in ["0", "101"] {
        let output = f.call(&["progress", "show", "--run", "demo", "--limit", limit]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("contract bounds"));
    }
    let one = call(&f, &["progress", "show", "--run", "demo", "--key", "F-2"]);
    assert_eq!(keys(&one), ["F-2"]);
    assert_eq!(one["entries"][0]["cells"], json!(["F-2", "open", "none"]));
}

#[test]
fn render_replaces_only_the_marked_block_atomically_and_deterministically() {
    let f = Fixture::new();
    import(&f, sections(), json!([task("A", &[], "silent", "")]));
    let (w, guard) = running(&f);
    let store = Store::open(&w, &guard).unwrap();
    record(
        &store,
        "demo",
        "A",
        "a1",
        &row("F-2", &["F-2", "fixed | verified", "commit 1"]),
    )
    .unwrap();
    record(&store, "demo", "A", "a1", &row("F-1", &["F-1", "open", ""])).unwrap();
    record(
        &store,
        "demo",
        "A",
        "a1",
        &text("slices", "A", "Slice A done.\n\n- item\n"),
    )
    .unwrap();
    let path = f.root.join("notes/PROGRESS.md");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let before = "# Progress\r\n\r\nHand-written state.\r\n\r\n";
    let after = "\r\n\r\n## Hand-written tail\r\nKeep me.\r\n";
    fs::write(
        &path,
        format!(
            "{before}<!-- jtasks:progress:start -->\nstale\n<!-- jtasks:progress:end -->{after}"
        ),
    )
    .unwrap();
    let output = path.to_str().unwrap();
    let first = call(
        &f,
        &["progress", "render", "--run", "demo", "--output", output],
    );
    assert_eq!(first["changed"], true);
    let rendered = fs::read_to_string(&path).unwrap();
    assert!(rendered.starts_with(before), "{rendered}");
    assert!(rendered.ends_with(after), "{rendered}");
    assert!(!rendered.contains("stale"));
    let findings = rendered.find("## Findings").unwrap();
    let slices = rendered.find("## Slices").unwrap();
    assert!(findings < slices);
    assert!(rendered.contains("| ID | Status | Fix |\n| --- | --- | --- |\n| F-1 | open |   |\n| F-2 | fixed \\| verified | commit 1 |\n"), "{rendered}");
    assert!(
        rendered.contains("### A\n\nSlice A done.\n\n- item\n"),
        "{rendered}"
    );
    // Equal records give equal bytes and leave the file untouched.
    let second = call(
        &f,
        &["progress", "render", "--run", "demo", "--output", output],
    );
    assert_eq!(second["changed"], false);
    assert_eq!(fs::read_to_string(&path).unwrap(), rendered);
    let leftovers: Vec<_> = fs::read_dir(path.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(leftovers, ["PROGRESS.md"]);

    // Malformed markers are refused without touching the file.
    let malformed = format!("{rendered}\n<!-- jtasks:progress:start -->\n");
    fs::write(&path, &malformed).unwrap();
    let refused = f.call(&["progress", "render", "--run", "demo", "--output", output]);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("malformed"));
    assert_eq!(fs::read_to_string(&path).unwrap(), malformed);

    // A file without markers gets the block appended; a missing file is created.
    let plain = f.root.join("plain.md");
    fs::write(&plain, "Notes").unwrap();
    call(
        &f,
        &[
            "progress",
            "render",
            "--run",
            "demo",
            "--output",
            plain.to_str().unwrap(),
        ],
    );
    let appended = fs::read_to_string(&plain).unwrap();
    assert!(
        appended.starts_with("Notes\n\n<!-- jtasks:progress:start -->"),
        "{appended}"
    );
    assert!(appended.ends_with("<!-- jtasks:progress:end -->\n"));
    let created = f.root.join("new/created.md");
    call(
        &f,
        &[
            "progress",
            "render",
            "--run",
            "demo",
            "--output",
            created.to_str().unwrap(),
        ],
    );
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        appended.strip_prefix("Notes\n\n").unwrap()
    );
    // No declared path and no --output is an explicit error.
    assert!(
        !f.call(&["progress", "render", "--run", "demo"])
            .status
            .success()
    );
}

#[test]
fn the_controller_renders_a_declared_path_and_tickets_explain_recording() {
    let f = Fixture::new();
    // A declared path outside the checkout and its work folder is refused at import.
    let outside = plan(
        &f,
        json!({"path":"../elsewhere.md"}),
        json!([task("A", &[], "completed", "done")]),
    );
    assert!(
        !f.call(&["import", outside.to_str().unwrap(), "--run", "outside"])
            .status
            .success()
    );
    let mut progress = sections();
    progress["path"] = json!("PROGRESS.md");
    import(&f, progress, json!([task("A", &[], "completed", "done")]));
    let path = f.root.join("PROGRESS.md");
    fs::write(&path, "# Run notes\n\nWritten by hand.\n").unwrap();
    let run = f.call(&["--json", "run", "--run", "demo"]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let rendered = fs::read_to_string(&path).unwrap();
    assert!(
        rendered.starts_with("# Run notes\n\nWritten by hand.\n\n<!-- jtasks:progress:start -->"),
        "{rendered}"
    );
    assert!(
        rendered.contains("## Findings\n\n| ID | Status | Fix |"),
        "{rendered}"
    );
    assert!(rendered.contains("## Slices\n"), "{rendered}");
    let w = workspace(&f);
    let failures: i64 = rusqlite::Connection::open(w.database())
        .unwrap()
        .query_row(
            "SELECT count(*) FROM journal WHERE event='progress_render_failed'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(failures, 0);
    let attempt: String = rusqlite::Connection::open(w.database())
        .unwrap()
        .query_row("SELECT id FROM attempts WHERE task_id='A'", [], |r| {
            r.get(0)
        })
        .unwrap();
    let ticket =
        fs::read_to_string(w.data.join("attempts").join(attempt).join("ticket.md")).unwrap();
    assert!(ticket.contains("## Progress records"), "{ticket}");
    assert!(
        ticket.contains("--section findings --key <id> --cell <ID> --cell <Status> --cell <Fix>"),
        "{ticket}"
    );
    assert!(
        ticket.contains("jtasks progress show --run demo"),
        "{ticket}"
    );
}

// A native worker substitute that records through the public client inside its attempt.
const WORKER: &str = r#"
import json, os, subprocess, sys
jtasks = os.environ['JTASKS_BIN']
sys.stdin.read()
def record(*args, **options):
    return subprocess.run([jtasks, 'progress', 'record', *args], **options)
quiet = {'check': True, 'stdout': subprocess.DEVNULL}
record('--section', 'slices', '--key', 'T01', '--text', 'did the work', **quiet)
record('--section', 'findings', '--key', 'F-1', '--cell', 'F-1', '--cell', 'fixed', '--cell', 'abc', **quiet)
record('--section', 'notes', '--key', 'n1', '--file', '-', input=b'from stdin\n', **quiet)
forged = record('--section', 'slices', '--key', 'X', '--text', 'forged', '--attempt', 'forged', capture_output=True)
other = record('--section', 'slices', '--key', 'X', '--text', 'other', '--task', 'T02', capture_output=True)
open('scope.json', 'w').write(json.dumps([forged.returncode, other.returncode, forged.stderr.decode()]))
subprocess.run([jtasks, 'result', '--receipt', 'r1', '--outcome', 'completed', '--summary', 'done'], **quiet)
session = 'ses_progress'
print(json.dumps({'type': 'step_start', 'sessionID': session, 'part': {'sessionID': session, 'type': 'step-start'}}))
print(json.dumps({'type': 'step_finish', 'sessionID': session, 'part': {'sessionID': session, 'type': 'step-finish', 'reason': 'stop', 'tokens': {}, 'cost': 0}}))
"#;

#[test]
fn a_worker_records_through_its_scoped_client_and_the_file_follows() {
    let f = Fixture::new();
    let script = f.root.join("worker.py");
    fs::write(&script, WORKER).unwrap();
    let mut progress = sections();
    progress["path"] = json!("PROGRESS.md");
    let worker = |id: &str| {
        json!({"id":id,"title":format!("Worker {id}"),
            "executor":{"kind":"opencode","executable":"python","launcher_args":[script],"provider":"p","model":"m"},
            "unknown_capabilities":{"actor":"progress-acceptance","reason":"Isolated native CLI protocol substitute; no catalog or account is asserted"}})
    };
    let mut second = worker("T02");
    second["depends_on"] = json!(["T01"]);
    second["executor"] = json!({"kind":"fixture","outcome":"completed","summary":"done"});
    import(&f, progress, json!([worker("T01"), second]));
    let run = f.call(&["--json", "run", "--run", "demo"]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let scope: Value =
        serde_json::from_slice(&fs::read(f.root.join("scope.json")).unwrap()).unwrap();
    assert_ne!(scope[0], 0, "{scope}");
    assert_ne!(scope[1], 0, "{scope}");
    assert!(
        scope[2]
            .as_str()
            .unwrap()
            .contains("invalid progress scope"),
        "{scope}"
    );
    let entries = call(&f, &["progress", "show", "--run", "demo"]);
    let keys: Vec<_> = entries["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["key"].as_str().unwrap(), e["task"].as_str().unwrap()))
        .collect();
    assert_eq!(keys, [("F-1", "T01"), ("T01", "T01"), ("n1", "T01")]);
    let rendered = fs::read_to_string(f.root.join("PROGRESS.md")).unwrap();
    assert!(rendered.contains("| F-1 | fixed | abc |"), "{rendered}");
    assert!(rendered.contains("### T01\n\ndid the work\n"), "{rendered}");
    assert!(
        rendered.contains("## notes\n\n### n1\n\nfrom stdin\n"),
        "{rendered}"
    );
    assert!(!rendered.contains("forged"));
}
