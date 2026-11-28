mod support;
use anyhow::Result;
use jtasks::{
    controller::cleanup::{self, Preview, Removal},
    resources::ControllerGuard,
    storage::{Store, Workspace},
};
use rusqlite::{Connection, params};
use std::{
    fs,
    path::{Path, PathBuf},
};
use support::{Fixture, task};

struct Setup {
    fixture: Fixture,
    workspace: Workspace,
    conn: Connection,
    guard: ControllerGuard,
}
impl Setup {
    fn new() -> Self {
        let mut fixture = Fixture::new();
        fixture.data = fixture.root.join(".git/jtasks-v2");
        fixture.import(serde_json::json!([task("T1", &[], "completed", "done")]));
        let workspace = Workspace::resolve(&fixture.root, Some(&fixture.data)).unwrap();
        let guard = ControllerGuard::acquire(&workspace.git_dir).unwrap();
        // Construct the deletion target exclusively in memory. On-disk fixture
        // data is inventoried/read but is never deleted by this test suite.
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(jtasks::storage::schema::SQL).unwrap();
        let mut store = Store { conn };
        jtasks::controller::graph::initialize(&store.conn).unwrap();
        jtasks::controller::recovery::initialize(&store.conn).unwrap();
        jtasks::controller::cooldowns::initialize(&store.conn).unwrap();
        jtasks::controller::activity::initialize(&store.conn).unwrap();
        jtasks::controller::clock::initialize(&store.conn).unwrap();
        jtasks::controller::due::initialize(&store.conn).unwrap();
        jtasks::controller::reviews::initialize(&store.conn).unwrap();
        jtasks::domain::autonomy::initialize(&store.conn).unwrap();
        jtasks::controller::questions::initialize(&store.conn).unwrap();
        let plan: jtasks::domain::types::Plan =
            serde_json::from_slice(&fs::read(fixture.root.join("plan.json")).unwrap()).unwrap();
        store.import(&workspace, "demo", &plan).unwrap();
        store.import(&workspace, "other", &plan).unwrap();
        store
            .conn
            .execute("UPDATE runs SET state='completed' WHERE id='demo'", [])
            .unwrap();
        store
            .conn
            .execute("UPDATE tasks SET state='completed' WHERE run_id='demo'", [])
            .unwrap();
        Self {
            fixture,
            workspace,
            // Store switches its database out of WAL when dropped, so its connection is swapped out, not moved.
            conn: std::mem::replace(&mut store.conn, Connection::open_in_memory().unwrap()),
            guard,
        }
    }
    fn preview(&self) -> Preview {
        cleanup::preview_with(
            &self.conn,
            &self.workspace,
            &["demo".into()],
            false,
            false,
            false,
        )
        .unwrap()
    }
    fn output(&self) -> PathBuf {
        let dir = self.workspace.data.join("runs/demo");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("decisions.md");
        fs::write(&file, "owned projection").unwrap();
        file
    }
    fn attempt(&self, state: &str, empty: bool) -> PathBuf {
        self.conn
            .execute(
                "INSERT INTO attempts(id,run_id,task_id,state) VALUES('a-one','demo','T1',?1)",
                [state],
            )
            .unwrap();
        let dir = self.workspace.data.join("attempts/a-one");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("ticket.md"), "owned ticket").unwrap();
        fs::write(dir.join("stdout.log"), "owned output").unwrap();
        fs::write(
            dir.join("custody.json"),
            serde_json::to_vec(&jtasks::execution::custody::Record {
                platform: std::env::consts::OS.into(),
                scope: format!("jtasks-{}", uuid::Uuid::new_v4()),
                pid: Some(1234),
                start: Some("identity".into()),
                bound: true,
                empty,
            })
            .unwrap(),
        )
        .unwrap();
        self.conn.execute("INSERT INTO receipts(id,attempt_id,payload) VALUES('receipt-one','a-one','private-receipt')", []).unwrap();
        dir
    }
    fn count(&self, run: &str) -> i64 {
        self.conn
            .query_row("SELECT count(*) FROM runs WHERE id=?1", [run], |r| r.get(0))
            .unwrap()
    }
}
#[derive(Default)]
struct Recording {
    paths: Vec<PathBuf>,
    fail: bool,
}
impl Removal for Recording {
    fn remove_file(&mut self, path: &Path) -> Result<()> {
        self.paths.push(path.into());
        anyhow::ensure!(!self.fail, "injected removal failure");
        Ok(())
    }
    fn remove_directory(&mut self, path: &Path) -> Result<()> {
        self.paths.push(path.into());
        Ok(())
    }
}

#[test]
fn inventory_owns_only_selected_rows_and_output_and_keeps_shared_storage() {
    let s = Setup::new();
    let projection = s.output();
    let attempt = s.attempt("retired", true);
    fs::write(s.fixture.root.join("source.rs"), "source").unwrap();
    fs::create_dir_all(s.workspace.data.join("config")).unwrap();
    fs::write(s.workspace.data.join("config/profiles.json"), "profile").unwrap();
    let p = s.preview();
    assert!(p.runs[0].finished);
    assert!(!p.runs[0].discards_resumability);
    assert!(p.runs[0].blockers.is_empty(), "{:?}", p.runs[0].blockers);
    assert!(
        p.runs[0]
            .entries
            .iter()
            .any(|e| e.path == fs::canonicalize(&projection).unwrap())
    );
    assert!(
        p.runs[0]
            .entries
            .iter()
            .any(|e| e.path == fs::canonicalize(attempt.join("ticket.md")).unwrap())
    );
    assert!(
        !p.runs[0]
            .entries
            .iter()
            .any(|e| e.path.ends_with("profiles.json")
                || e.path.ends_with("state.sqlite3")
                || e.path.ends_with("source.rs"))
    );
    assert!(p.retained_shared.contains(&s.workspace.database()));
    assert!(
        p.retained_shared
            .iter()
            .any(|p| p.to_string_lossy().ends_with("state.sqlite3-wal"))
    );
    assert!(
        !serde_json::to_string(&p)
            .unwrap()
            .contains("private-receipt")
    );
    assert_eq!(
        p.bytes,
        p.runs[0].entries.iter().map(|e| e.bytes).sum::<u64>()
    );
}

#[test]
fn fake_removal_retires_only_selected_sql_ownership_without_deleting_any_files() {
    let mut s = Setup::new();
    let file = s.output();
    let dir = s.attempt("retired", true);
    s.conn.pragma_update(None, "foreign_keys", "ON").unwrap();
    let approval = s.preview();
    let mut recording = Recording::default();
    let receipt = cleanup::execute_with(
        &mut s.conn,
        &s.workspace,
        &s.guard,
        &approval,
        false,
        false,
        &mut recording,
    )
    .unwrap();
    assert_eq!(receipt.removed_runs, ["demo"]);
    assert_eq!(receipt.contract_version, 1);
    assert_eq!(receipt.approval_sha256.len(), 64);
    assert_eq!(receipt.removed_paths, recording.paths);
    assert_eq!(s.count("demo"), 0);
    assert_eq!(s.count("other"), 1);
    assert_eq!(
        s.conn
            .query_row("SELECT count(*) FROM receipts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        s.conn
            .query_row(
                "SELECT count(*) FROM recovery_lineages WHERE run_id='other'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
    assert!(file.is_file() && dir.join("ticket.md").is_file());
    assert!(s.workspace.database().is_file());
}

#[test]
fn changed_bytes_or_sql_require_new_approval_before_any_removal() {
    let mut s = Setup::new();
    let file = s.output();
    let approval = s.preview();
    fs::write(&file, "edited projection").unwrap();
    let mut recording = Recording::default();
    let error = cleanup::execute_with(
        &mut s.conn,
        &s.workspace,
        &s.guard,
        &approval,
        false,
        false,
        &mut recording,
    )
    .unwrap_err();
    assert!(error.to_string().contains("changed"));
    assert!(recording.paths.is_empty());
    let approval = s.preview();
    s.conn
        .execute(
            "UPDATE journal SET detail='new decision' WHERE run_id='demo'",
            [],
        )
        .unwrap();
    assert!(
        cleanup::execute_with(
            &mut s.conn,
            &s.workspace,
            &s.guard,
            &approval,
            false,
            false,
            &mut recording
        )
        .is_err()
    );
    assert!(recording.paths.is_empty());
    assert_eq!(s.count("demo"), 1);
}

#[test]
fn inactive_unfinished_history_is_never_automatically_selected_or_discarded() {
    let mut s = Setup::new();
    s.conn
        .execute("UPDATE runs SET state='paused' WHERE id='demo'", [])
        .unwrap();
    s.conn
        .execute("UPDATE tasks SET state='blocked' WHERE run_id='demo'", [])
        .unwrap();
    assert!(
        cleanup::preview_with(&s.conn, &s.workspace, &[], true, true, false)
            .unwrap()
            .runs
            .is_empty()
    );
    let p = s.preview();
    assert!(p.runs[0].discards_resumability);
    assert!(p.runs[0].blockers.is_empty());
    let mut recording = Recording::default();
    assert!(
        cleanup::execute_with(
            &mut s.conn,
            &s.workspace,
            &s.guard,
            &p,
            false,
            false,
            &mut recording
        )
        .unwrap_err()
        .to_string()
        .contains("discard-resume")
    );
    let strict =
        cleanup::preview_with(&s.conn, &s.workspace, &["demo".into()], false, true, false).unwrap();
    assert!(!strict.runs[0].blockers.is_empty());
    cleanup::execute_with(
        &mut s.conn,
        &s.workspace,
        &s.guard,
        &p,
        true,
        false,
        &mut recording,
    )
    .unwrap();
    assert_eq!(s.count("demo"), 0);
}

#[test]
fn terminal_result_does_not_prove_empty_custody_and_preview_never_reconciles() {
    let mut s = Setup::new();
    let dir = s.attempt("retired", false);
    let before = fs::read(dir.join("custody.json")).unwrap();
    let p = s.preview();
    assert!(
        p.runs[0]
            .blockers
            .iter()
            .any(|s| s.contains("unresolved custody"))
    );
    assert_eq!(before, fs::read(dir.join("custody.json")).unwrap());
    let mut recording = Recording::default();
    assert!(
        cleanup::execute_with(
            &mut s.conn,
            &s.workspace,
            &s.guard,
            &p,
            false,
            false,
            &mut recording
        )
        .is_err()
    );
    assert!(recording.paths.is_empty());
    s.conn
        .execute("UPDATE attempts SET state='uncertain' WHERE id='a-one'", [])
        .unwrap();
    assert!(
        s.preview().runs[0]
            .blockers
            .iter()
            .any(|s| s.contains("live/unresolved attempts"))
    );
}

#[test]
fn traversal_forged_approval_and_live_checkout_controller_are_refused() {
    let mut s = Setup::new();
    assert!(
        cleanup::preview_with(
            &s.conn,
            &s.workspace,
            &["../demo".into()],
            false,
            false,
            false
        )
        .is_err()
    );
    s.output();
    let mut p = s.preview();
    p.runs[0].entries[0].path = s.fixture.root.join("source.rs");
    let mut recording = Recording::default();
    assert!(
        cleanup::execute_with(
            &mut s.conn,
            &s.workspace,
            &s.guard,
            &p,
            false,
            false,
            &mut recording
        )
        .is_err()
    );
    assert!(recording.paths.is_empty());
    assert!(
        cleanup::execute(&s.workspace, &s.preview(), false, false)
            .unwrap_err()
            .to_string()
            .contains("another foreground controller")
    );
}

#[test]
fn failed_filesystem_action_retains_database_rows_for_explicit_recovery() {
    let mut s = Setup::new();
    let file = s.output();
    let p = s.preview();
    let mut recording = Recording {
        fail: true,
        ..Default::default()
    };
    assert!(
        cleanup::execute_with(
            &mut s.conn,
            &s.workspace,
            &s.guard,
            &p,
            false,
            false,
            &mut recording
        )
        .unwrap_err()
        .to_string()
        .contains("injected")
    );
    assert_eq!(s.count("demo"), 1);
    assert!(file.is_file());
}

impl Setup {
    /// A finished review of the attempt, with the custody proofs a cleanup requires.
    fn review(&self, attempt: &Path) {
        let record = fs::read(attempt.join("custody.json")).unwrap();
        self.conn.execute("INSERT INTO execution_reviews(attempt_id,run_id,task_id,policy,state) VALUES('a-one','demo','T1','{}','completed')", []).unwrap();
        self.conn.execute("INSERT INTO reviewer_calls(id,run_id,task_id,attempt_id,generation,state,invoked,evidence) VALUES('review-one','demo','T1','a-one',1,'completed',1,'{}')", []).unwrap();
        let dir = self.workspace.data.join("reviews/review-one");
        fs::create_dir_all(dir.join("snapshot")).unwrap();
        fs::write(dir.join("custody.json"), &record).unwrap();
        fs::write(dir.join("snapshot/custody.json"), &record).unwrap();
    }
    fn tables_with_rows_of(&self, run: &str) -> Vec<String> {
        let names: Vec<String> = self
            .conn
            .prepare(
                "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",
            )
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        let mut found = Vec::new();
        for name in names {
            let filter = if name == "runs" {
                "id=?1".to_string()
            } else if name == "reviewer_selections" {
                "review_id IN (SELECT id FROM reviewer_calls WHERE run_id=?1)".to_string()
            } else {
                let columns: Vec<String> = self
                    .conn
                    .prepare(&format!("PRAGMA table_info(\"{name}\")"))
                    .unwrap()
                    .query_map([], |r| r.get(1))
                    .unwrap()
                    .collect::<rusqlite::Result<_>>()
                    .unwrap();
                if columns.iter().any(|c| c == "run_id") {
                    "run_id=?1".into()
                } else if columns.iter().any(|c| c == "attempt_id") {
                    "attempt_id IN (SELECT id FROM attempts WHERE run_id=?1)".into()
                } else {
                    continue;
                }
            };
            let count: i64 = self
                .conn
                .query_row(
                    &format!("SELECT count(*) FROM \"{name}\" WHERE {filter}"),
                    [run],
                    |r| r.get(0),
                )
                .unwrap();
            if count > 0 {
                found.push(name);
            }
        }
        found
    }
}

#[test]
fn run_with_reviewer_selection_is_cleaned_children_first_and_leaves_no_violation() {
    let mut s = Setup::new();
    let attempt = s.attempt("retired", true);
    s.review(&attempt);
    s.conn
        .execute(
            "INSERT INTO reviewer_selections(review_id,selection) VALUES('review-one','{}')",
            [],
        )
        .unwrap();
    s.conn.pragma_update(None, "foreign_keys", "ON").unwrap();
    let approval = s.preview();
    assert!(
        approval.runs[0].blockers.is_empty(),
        "{:?}",
        approval.runs[0].blockers
    );
    let mut recording = Recording::default();
    cleanup::execute_with(
        &mut s.conn,
        &s.workspace,
        &s.guard,
        &approval,
        false,
        false,
        &mut recording,
    )
    .unwrap();
    assert_eq!(s.tables_with_rows_of("demo"), Vec::<String>::new());
    assert_eq!(s.count("other"), 1);
    let violations = s
        .conn
        .prepare("PRAGMA foreign_key_check")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .count();
    assert_eq!(violations, 0);
}

#[test]
fn rows_of_another_run_left_dangling_fail_the_cleanup_before_any_removal() {
    let mut s = Setup::new();
    let file = s.output();
    let attempt = s.attempt("retired", true);
    s.review(&attempt);
    // Another run's review that points at the selected run's execution review: the
    // run filter does not select it, so deleting the selected run would orphan it.
    s.conn.execute("INSERT INTO reviewer_calls(id,run_id,task_id,attempt_id,generation,state,invoked,evidence) VALUES('review-foreign','other','T1','a-one',2,'completed',1,'{}')", []).unwrap();
    s.conn.pragma_update(None, "foreign_keys", "ON").unwrap();
    let approval = s.preview();
    assert!(
        approval.runs[0].blockers.is_empty(),
        "{:?}",
        approval.runs[0].blockers
    );
    let before = s.tables_with_rows_of("demo");
    let mut recording = Recording::default();
    let error = cleanup::execute_with(
        &mut s.conn,
        &s.workspace,
        &s.guard,
        &approval,
        false,
        false,
        &mut recording,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("reviewer_calls"), "{error}");
    assert!(error.contains("nothing was removed"), "{error}");
    assert!(recording.paths.is_empty());
    assert!(file.is_file() && attempt.join("ticket.md").is_file());
    assert_eq!(s.count("demo"), 1);
    assert_eq!(s.tables_with_rows_of("demo"), before);
}

#[test]
fn cli_preview_is_read_only_and_requires_reviewed_inventory_for_execution() {
    let mut fixture = Fixture::new();
    fixture.data = fixture.root.join(".git/jtasks-v2");
    fixture.import(serde_json::json!([task("T1", &[], "completed", "done")]));
    let before = fs::read(fixture.data.join("state.sqlite3")).unwrap();
    let output = fixture.call(&["clean", "--run", "demo", "--json"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let p: Preview = serde_json::from_slice(&output.stdout).unwrap();
    assert!(p.runs[0].discards_resumability);
    assert_eq!(
        before,
        fs::read(fixture.data.join("state.sqlite3")).unwrap()
    );
    assert!(
        !fixture
            .call(&["clean", "--run", "demo", "--yes"])
            .status
            .success()
    );
    assert!(!fixture.call(&["clean"]).status.success());
    assert!(
        !fixture
            .call(&["clean", "--run", "demo", "--discard-resume"])
            .status
            .success()
    );
}

impl Setup {
    fn preview_accepting_absent(&self) -> Preview {
        cleanup::preview_with(
            &self.conn,
            &self.workspace,
            &["demo".into()],
            false,
            false,
            true,
        )
        .unwrap()
    }
}

#[test]
fn run_whose_output_is_gone_is_cleaned_only_with_the_flag_at_preview_and_execution() {
    let mut s = Setup::new();
    let attempt = s.attempt("retired", true);
    s.review(&attempt);
    let review = s.workspace.data.join("reviews/review-one");
    fs::remove_dir_all(&attempt).unwrap();
    fs::remove_dir_all(&review).unwrap();
    s.conn.pragma_update(None, "foreign_keys", "ON").unwrap();
    let other_before = s.tables_with_rows_of("other");
    let mut recording = Recording::default();

    let strict = s.preview();
    assert!(
        strict.runs[0]
            .blockers
            .iter()
            .any(|b| b.contains("missing custody proof") && b.contains("a-one"))
    );
    assert!(strict.runs[0].absent_roots.is_empty());
    assert!(
        cleanup::execute_with(
            &mut s.conn,
            &s.workspace,
            &s.guard,
            &strict,
            false,
            true,
            &mut recording
        )
        .is_err()
    );

    let approval = s.preview_accepting_absent();
    let run = &approval.runs[0];
    assert!(run.blockers.is_empty(), "{:?}", run.blockers);
    assert_eq!(run.absent_roots, [attempt.clone(), review.clone()]);
    assert!(
        approval
            .warnings
            .iter()
            .any(|w| w.contains("2 owned output root(s) have no output left"))
    );
    // The approval alone is not enough: execution must acknowledge the waiver too.
    let error = cleanup::execute_with(
        &mut s.conn,
        &s.workspace,
        &s.guard,
        &approval,
        false,
        false,
        &mut recording,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("--accept-absent-output"), "{error}");
    assert_eq!(s.count("demo"), 1);

    let receipt = cleanup::execute_with(
        &mut s.conn,
        &s.workspace,
        &s.guard,
        &approval,
        false,
        true,
        &mut recording,
    )
    .unwrap();
    assert_eq!(receipt.waived_custody, [attempt, review]);
    assert_eq!(s.count("demo"), 0);
    assert_eq!(s.count("other"), 1);
    assert_eq!(s.tables_with_rows_of("other"), other_before);
    assert_eq!(s.tables_with_rows_of("demo"), Vec::<String>::new());
    let violations = s
        .conn
        .prepare("PRAGMA foreign_key_check")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .count();
    assert_eq!(violations, 0);
}

#[test]
fn existing_root_without_custody_still_blocks_with_the_flag() {
    let s = Setup::new();
    let attempt = s.attempt("retired", true);
    fs::remove_file(attempt.join("custody.json")).unwrap();
    let p = s.preview_accepting_absent();
    assert!(
        p.runs[0]
            .blockers
            .iter()
            .any(|b| b.contains("missing custody proof") && b.contains("a-one"))
    );
    assert!(p.runs[0].absent_roots.is_empty());
}

#[test]
fn torn_or_nonempty_custody_still_blocks_with_the_flag() {
    let s = Setup::new();
    let attempt = s.attempt("retired", true);
    fs::write(attempt.join("custody.json"), b"{\"platform\":").unwrap();
    let torn = s.preview_accepting_absent();
    assert!(
        torn.runs[0]
            .blockers
            .iter()
            .any(|b| b.contains("unresolved custody"))
    );
    // A record that is complete but not empty is equally unresolved.
    let record = jtasks::execution::custody::Record {
        platform: std::env::consts::OS.into(),
        scope: format!("jtasks-{}", uuid::Uuid::new_v4()),
        pid: Some(1234),
        start: Some("identity".into()),
        bound: true,
        empty: false,
    };
    fs::write(
        attempt.join("custody.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
    let live = s.preview_accepting_absent();
    assert!(
        live.runs[0]
            .blockers
            .iter()
            .any(|b| b.contains("unresolved custody") && b.contains("a-one"))
    );
    assert!(live.runs[0].absent_roots.is_empty());
    assert!(attempt.join("custody.json").is_file());
}

#[test]
fn absent_roots_are_omitted_from_json_when_empty_and_old_json_still_parses() {
    let s = Setup::new();
    s.attempt("retired", true);
    let p = s.preview();
    let text = serde_json::to_string(&p).unwrap();
    assert!(!text.contains("absent_roots"));
    let parsed: Preview = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed, p);
    let mut receipt = serde_json::json!({
        "contract_version": 1, "approval_sha256": "x", "checkout": "c", "data_root": "d",
        "removed_runs": [], "removed_paths": [], "removed_rows": 0, "removed_file_bytes": 0,
        "retained_shared": [], "finished_only": false
    });
    let parsed: cleanup::Receipt = serde_json::from_value(receipt.clone()).unwrap();
    assert!(parsed.waived_custody.is_empty());
    let text = serde_json::to_string(&parsed).unwrap();
    assert!(!text.contains("waived_custody"));
    receipt["waived_custody"] = serde_json::json!(["gone"]);
    assert!(
        serde_json::to_string(&serde_json::from_value::<cleanup::Receipt>(receipt).unwrap())
            .unwrap()
            .contains("waived_custody")
    );
}

#[test]
fn cli_rejects_accept_absent_output_with_previous() {
    let mut fixture = Fixture::new();
    fixture.data = fixture.root.join(".git/jtasks-v2");
    fixture.import(serde_json::json!([task("T1", &[], "completed", "done")]));
    let output = fixture.call(&["clean", "--previous", "--accept-absent-output"]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("cannot be used with"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn advisory_ownership_blocks_cleanup_without_releasing_shared_records() {
    let s = Setup::new();
    let path = s.workspace.data.join("advisory.sqlite3");
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch("CREATE TABLE reservations(id TEXT PRIMARY KEY, record TEXT NOT NULL); CREATE TABLE receipts(id TEXT PRIMARY KEY, request TEXT NOT NULL, receipt TEXT NOT NULL); PRAGMA user_version=1;").unwrap();
    let checkout_key = jtasks::resources::identity::checkout_key(&s.workspace.checkout).unwrap();
    let reservation = serde_json::json!({"id":"reservation","resource":{"identity":{"kind":"named","scope":{"kind":"shared","identity":"fixture"},"namespace":"cpu","name":"one"},"mode":"exclusive"},"owner":{"checkout":checkout_key,"run":"demo","task":"T1","attempt":null},"owner_observation":"unknown","overridden":false});
    conn.execute(
        "INSERT INTO reservations VALUES('reservation',?1)",
        params![reservation.to_string()],
    )
    .unwrap();
    let before = fs::read(path).unwrap();
    let p = s.preview();
    assert!(
        p.runs[0]
            .blockers
            .iter()
            .any(|s| s.contains("advisory reservations"))
    );
    assert_eq!(
        before,
        fs::read(s.workspace.data.join("advisory.sqlite3")).unwrap()
    );
}

#[test]
fn linked_owned_directory_is_refused_even_if_target_stays_inside_runtime_data() {
    let s = Setup::new();
    let target = s.workspace.data.join("shared-output");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(s.workspace.data.join("runs")).unwrap();
    let link = s.workspace.data.join("runs/demo");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &link).unwrap();
    #[cfg(windows)]
    {
        let native = |path: &Path| {
            path.to_string_lossy()
                .replace('/', "\\")
                .trim_start_matches("\\\\?\\")
                .to_owned()
        };
        let output = std::process::Command::new("cmd")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(native(&link))
            .arg(native(&target))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(
        cleanup::preview_with(&s.conn, &s.workspace, &["demo".into()], false, false, false)
            .is_err()
    );
    assert!(target.is_dir());
}

#[test]
fn terminal_review_requires_positive_empty_proof_for_both_scopes() {
    let mut s = Setup::new();
    let attempt = s.attempt("retired", true);
    let record = fs::read(attempt.join("custody.json")).unwrap();
    s.conn.execute("INSERT INTO execution_reviews(attempt_id,run_id,task_id,policy,state) VALUES('a-one','demo','T1','{}','completed')", []).unwrap();
    s.conn.execute("INSERT INTO reviewer_calls(id,run_id,task_id,attempt_id,generation,state,invoked,evidence) VALUES('review-one','demo','T1','a-one',1,'completed',1,'{}')", []).unwrap();
    let dir = s.workspace.data.join("reviews/review-one");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("custody.json"), &record).unwrap();
    let p = s.preview();
    assert!(
        p.runs[0]
            .blockers
            .iter()
            .any(|s| s.contains("missing custody proof") && s.contains("snapshot"))
    );
    let mut recording = Recording::default();
    assert!(
        cleanup::execute_with(
            &mut s.conn,
            &s.workspace,
            &s.guard,
            &p,
            false,
            false,
            &mut recording
        )
        .is_err()
    );
    assert!(recording.paths.is_empty());
    fs::create_dir_all(dir.join("snapshot")).unwrap();
    fs::write(dir.join("snapshot/custody.json"), &record).unwrap();
    assert!(s.preview().runs[0].blockers.is_empty());

    s.conn.execute("INSERT INTO reviewer_calls(id,run_id,task_id,attempt_id,generation,state,invoked,evidence) VALUES('review-two','demo','T1','a-one',2,'stale',0,'{}')", []).unwrap();
    let dir = s.workspace.data.join("reviews/review-two");
    fs::create_dir_all(dir.join("snapshot")).unwrap();
    fs::write(dir.join("snapshot/custody.json"), &record).unwrap();
    let p = s.preview();
    assert!(
        p.runs[0]
            .blockers
            .iter()
            .any(|s| s.contains("missing custody proof") && s.contains("review-two"))
    );
    assert!(
        cleanup::execute_with(
            &mut s.conn,
            &s.workspace,
            &s.guard,
            &p,
            false,
            false,
            &mut recording
        )
        .is_err()
    );
    assert!(recording.paths.is_empty());
    // Explicit positive no-launch evidence is accepted; absence is never proof.
    let mut no_launch: jtasks::execution::custody::Record =
        serde_json::from_slice(&record).unwrap();
    no_launch.bound = false;
    no_launch.pid = None;
    no_launch.start = None;
    fs::write(
        dir.join("custody.json"),
        serde_json::to_vec(&no_launch).unwrap(),
    )
    .unwrap();
    assert!(s.preview().runs[0].blockers.is_empty());
}
