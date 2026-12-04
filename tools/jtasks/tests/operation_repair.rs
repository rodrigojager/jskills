mod support;
use serde_json::{Value, json};
use std::{
    fs,
    process::{Child, Stdio},
    time::{Duration, Instant},
};
use support::{Fixture, task};

fn shell(script: &str) -> Value {
    if cfg!(windows) {
        json!({"program":"powershell.exe","args":["-NoProfile","-NonInteractive","-Command"],"script":script})
    } else {
        json!({"program":"sh","args":["-c"],"script":script})
    }
}
fn check(id: &str, input: &str, fail: bool) -> Value {
    let mut initial = if fail {
        shell(if cfg!(windows) {
            "if (Test-Path -LiteralPath 'ready.flag') { exit 0 } else { exit 7 }"
        } else {
            "test -f ready.flag"
        })
    } else {
        json!({"program":env!("CARGO_BIN_EXE_jtasks"),"args":["fixture","--outcome","silent"]})
    };
    initial["cwd"] = json!(".");
    json!({"id":id,"stage":{"kind":"final","tasks":["A"]},"required":true,"revision":"r1","inputs":[input],"initial":initial,"repair_task":"A"})
}
/// These scenarios exercise the worker's own repair stage and the operator path,
/// so the controller does not start repair attempts by itself.
fn operator_repairs(mut task: Value) -> Value {
    task["recovery"] = json!({"repair_failed_checks": false});
    task
}
fn import(f: &Fixture, operations: Value) {
    let path = f.root.join("plan.json");
    fs::write(&path,serde_json::to_vec(&json!({"schema_version":1,"completion":"judgment","operation_placement":"final","tasks":[operator_repairs(task("A",&[],"completed","implementation finished"))],"operations":operations})).unwrap()).unwrap();
    let result = f.call(&["import", path.to_str().unwrap(), "--run", "demo"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
fn call(f: &Fixture, args: &[&str]) -> Value {
    let result = f.call(args);
    assert!(
        result.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}
fn refused(f: &Fixture, args: &[&str], error: &str) {
    let result = f.call(args);
    assert!(!result.status.success(), "unexpected success: {args:?}");
    assert!(
        String::from_utf8_lossy(&result.stderr).contains(error),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        if self.0.try_wait().unwrap().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}
fn serve(f: &Fixture) -> Server {
    let old = fs::read(f.data.join("commands-control.json")).ok();
    let server = Server(
        f.command()
            .args(["exec", "serve"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let start = Instant::now();
    loop {
        let new = fs::read(f.data.join("commands-control.json")).ok();
        if new.is_some() && new != old {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(10));
    }
    server
}
fn shutdown(f: &Fixture, server: &mut Server) {
    call(f, &["exec", "shutdown"]);
    assert!(server.0.wait().unwrap().success());
}
fn begin(f: &Fixture, op: &str, request: &str) -> Value {
    call(
        f,
        &[
            "operations",
            "repair-begin",
            "--run",
            "demo",
            "--operation",
            op,
            "--worker",
            "A",
            "--request-id",
            request,
        ],
    )
}
fn command(f: &Fixture, op: &str, request: &str, invocation: Value) -> Value {
    let mut spec = invocation;
    spec["request_id"] = json!(request);
    spec["run"] = json!("demo");
    spec["operation"] = json!(op);
    spec["cwd"] = json!(f.root);
    let path = f.root.join("command.json");
    fs::write(&path, serde_json::to_vec(&spec).unwrap()).unwrap();
    let receipt = call(f, &["exec", "start", "--request", path.to_str().unwrap()]);
    let id = receipt["command_id"].as_str().unwrap();
    call(f, &["exec", "wait", id, "--wait-seconds", "10"])
}
fn report(f: &Fixture, op: &str, cycle: u32, command: &Value, revision: &str) -> String {
    let path = f.root.join("report.json");
    fs::write(&path,serde_json::to_vec(&json!({"run":"demo","operation":op,"cycle":cycle,"worker":"A","command_id":command["command_id"],"revision":revision,"summary":"Agent selected this exact invocation as the original check recheck."})).unwrap()).unwrap();
    path.to_str().unwrap().into()
}
fn finish(f: &Fixture, op: &str, cycle: u32, command: &Value, revision: &str) -> Value {
    let path = report(f, op, cycle, command, revision);
    call(f, &["operations", "repair-finish", "--report", &path])
}

#[test]
fn agent_selects_multiple_commands_but_only_exact_recheck_certifies_failure() {
    let f = Fixture::new();
    let op = check("check", "src/", true);
    import(&f, json!([op]));
    assert_eq!(f.call(&["run", "--run", "demo"]).status.code(), Some(3));
    let before = f.snapshot();
    assert_eq!(before["operations"][0]["repair_task"], "A");
    assert_eq!(
        before["operations"][0]["repair"]["commands"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let mut server = serve(&f);
    refused(
        &f,
        &[
            "operations",
            "repair-begin",
            "--run",
            "demo",
            "--operation",
            "check",
            "--worker",
            "unrelated",
            "--request-id",
            "wrong-worker",
        ],
        "responsibility",
    );
    assert_eq!(begin(&f, "check", "cycle-one")["cycle"], 1);
    assert_eq!(begin(&f, "check", "cycle-one")["duplicate"], true);
    let unrelated = command(
        &f,
        "check",
        "unrelated-success",
        json!({"program":env!("CARGO_BIN_EXE_jtasks"),"args":["fixture","--outcome","silent"]}),
    );
    let path = report(&f, "check", 1, &unrelated, "r1");
    refused(
        &f,
        &["operations", "repair-finish", "--report", &path],
        "original check specification",
    );
    let correction = command(
        &f,
        "check",
        "agent-chosen-correction",
        shell(if cfg!(windows) {
            "Set-Content -LiteralPath 'ready.flag' -Value 'ready'"
        } else {
            "touch ready.flag"
        }),
    );
    assert_eq!(correction["exit_code"], 0);
    assert_eq!(f.snapshot()["operations"][0]["state"], "repairing");
    let recheck = command(
        &f,
        "check",
        "actual-recheck",
        check("check", "src/", true)["initial"].clone(),
    );
    assert_eq!(finish(&f, "check", 1, &recheck, "r1")["state"], "passed");
    assert_eq!(finish(&f, "check", 1, &recheck, "r1")["duplicate"], true);
    let repaired = f.snapshot();
    assert_eq!(
        repaired["operations"][0]["repair"]["work_stages_charged"],
        1
    );
    assert_eq!(
        repaired["operations"][0]["repair"]["commands"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(
        repaired["operations"][0]["repair"]["commands"][0]["exit_code"],
        7
    );
    shutdown(&f, &mut server);
    assert!(f.call(&["run", "--run", "demo"]).status.success());
}

#[test]
fn cycles_and_command_membership_survive_new_handles_and_controller_restart() {
    let f = Fixture::new();
    import(&f, json!([check("check", "src/", true)]));
    assert_eq!(f.call(&["run", "--run", "demo"]).status.code(), Some(3));
    let mut server = serve(&f);
    let mut early = check("check", "src/", true)["initial"].clone();
    early["request_id"] = json!("bypass");
    early["run"] = json!("demo");
    early["operation"] = json!("check");
    early["cwd"] = json!(f.root);
    let path = f.root.join("bypass.json");
    fs::write(&path, serde_json::to_vec(&early).unwrap()).unwrap();
    refused(
        &f,
        &["exec", "start", "--request", path.to_str().unwrap()],
        "active repair stage",
    );
    begin(&f, "check", "first");
    shutdown(&f, &mut server);
    let mut server = serve(&f);
    assert_eq!(begin(&f, "check", "first")["duplicate"], true);
    refused(
        &f,
        &[
            "operations",
            "repair-begin",
            "--run",
            "demo",
            "--operation",
            "check",
            "--worker",
            "A",
            "--request-id",
            "replacement-request",
        ],
        "repair stage already active",
    );
    let first = command(
        &f,
        "check",
        "new-command-one",
        check("check", "src/", true)["initial"].clone(),
    );
    assert_eq!(finish(&f, "check", 1, &first, "r1")["state"], "failed");
    shutdown(&f, &mut server);
    let mut server = serve(&f);
    assert_eq!(begin(&f, "check", "second")["cycle"], 2);
    let path = report(&f, "check", 2, &first, "r1");
    refused(
        &f,
        &["operations", "repair-finish", "--report", &path],
        "this operation correction stage",
    );
    let second = command(
        &f,
        "check",
        "new-command-two",
        check("check", "src/", true)["initial"].clone(),
    );
    assert_ne!(first["command_id"], second["command_id"]);
    assert_eq!(finish(&f, "check", 2, &second, "r1")["state"], "failed");
    shutdown(&f, &mut server);
    let mut server = serve(&f);
    refused(
        &f,
        &[
            "operations",
            "repair-begin",
            "--run",
            "demo",
            "--operation",
            "check",
            "--worker",
            "A",
            "--request-id",
            "third",
        ],
        "allowance exhausted",
    );
    assert_eq!(
        f.snapshot()["operations"][0]["repair"]["work_stages_charged"],
        2
    );
    shutdown(&f, &mut server);
    assert_eq!(f.call(&["run", "--run", "demo"]).status.code(), Some(3));
}

#[test]
fn task_local_failure_defaults_to_its_own_worker_without_relaunching_development() {
    let f = Fixture::new();
    let mut op = check("local", "src/", true);
    op["stage"] = json!({"kind":"task","task":"A"});
    op.as_object_mut().unwrap().remove("repair_task");
    let path = f.root.join("plan.json");
    fs::write(&path,serde_json::to_vec(&json!({"schema_version":1,"completion":"judgment","operation_placement":"task","tasks":[operator_repairs(task("A",&[],"completed","candidate"))],"operations":[op]})).unwrap()).unwrap();
    call(&f, &["import", path.to_str().unwrap(), "--run", "demo"]);
    assert_eq!(f.call(&["run", "--run", "demo"]).status.code(), Some(3));
    let before = f.snapshot();
    assert_eq!(before["tasks"][0]["state"], "verification_pending");
    assert_eq!(before["operations"][0]["repair_task"], "A");
    let mut server = serve(&f);
    begin(&f, "local", "local-stage");
    command(
        &f,
        "local",
        "local-correction",
        shell(if cfg!(windows) {
            "Set-Content -LiteralPath 'ready.flag' -Value 'ready'"
        } else {
            "touch ready.flag"
        }),
    );
    let recheck = command(
        &f,
        "local",
        "local-recheck",
        check("local", "src/", true)["initial"].clone(),
    );
    finish(&f, "local", 1, &recheck, "r1");
    shutdown(&f, &mut server);
    assert!(f.call(&["run", "--run", "demo"]).status.success());
    assert_eq!(
        f.snapshot()["tasks"][0]["attempts"],
        before["tasks"][0]["attempts"]
    );
}

#[test]
fn declared_input_change_invalidates_only_affected_checks_and_transitive_dependents() {
    let f = Fixture::new();
    let mut dependent = check("downstream", "generated/", false);
    dependent["depends_on"] = json!([{"kind":"operation","id":"changed"}]);
    import(
        &f,
        json!([
            check("changed", "src/", false),
            dependent,
            check("unrelated", "tests/", false)
        ]),
    );
    assert!(f.call(&["run", "--run", "demo"]).status.success());
    let original = f.snapshot();
    let mut server = serve(&f);
    let change = call(
        &f,
        &[
            "operations",
            "inputs-changed",
            "--run",
            "demo",
            "--request-id",
            "input-change",
            "--revision",
            "r2",
            "--input",
            "src/lib.rs",
            "--reason",
            "agent corrected a declared producer",
        ],
    );
    assert_eq!(change["invalidated"], json!(["changed", "downstream"]));
    let snapshot = f.snapshot();
    assert_eq!(snapshot["operations"][0]["state"], "invalidated");
    assert_eq!(snapshot["operations"][1]["state"], "invalidated");
    assert_eq!(snapshot["operations"][2]["state"], "passed");
    assert_eq!(
        snapshot["operations"][2]["command_id"],
        original["operations"][2]["command_id"]
    );
    refused(
        &f,
        &[
            "operations",
            "repair-begin",
            "--run",
            "demo",
            "--operation",
            "downstream",
            "--worker",
            "A",
            "--request-id",
            "too-soon",
        ],
        "dependency",
    );
    begin(&f, "changed", "changed-stage");
    let recheck = command(
        &f,
        "changed",
        "changed-recheck",
        check("changed", "src/", false)["initial"].clone(),
    );
    let stale = report(&f, "changed", 1, &recheck, "r1");
    refused(
        &f,
        &["operations", "repair-finish", "--report", &stale],
        "stale check input revision",
    );
    finish(&f, "changed", 1, &recheck, "r2");
    begin(&f, "downstream", "dependent-stage");
    let recheck = command(
        &f,
        "downstream",
        "dependent-recheck",
        check("downstream", "generated/", false)["initial"].clone(),
    );
    finish(&f, "downstream", 1, &recheck, "r2");
    shutdown(&f, &mut server);
    assert!(f.call(&["run", "--run", "demo"]).status.success());
    let after = f.snapshot();
    assert_eq!(
        after["operations"][2]["repair"]["commands"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        after["operations"][2]["command_id"],
        original["operations"][2]["command_id"]
    );
}

#[test]
fn ambiguous_declared_inputs_are_rejected_before_runtime_or_selective_invalidation() {
    for input in [
        "src/../tests",
        "../src",
        "/src",
        "C:\\src",
        "src/**",
        " src",
    ] {
        let f = Fixture::new();
        let op = check("check", input, false);
        let path = f.root.join("invalid-plan.json");
        fs::write(&path,serde_json::to_vec(&json!({"schema_version":1,"completion":"judgment","operation_placement":"final","tasks":[task("A",&[],"completed","done")],"operations":[op]})).unwrap()).unwrap();
        refused(
            &f,
            &["validate", path.to_str().unwrap()],
            "checkout-relative paths",
        );
        assert!(!f.data.exists());
    }
    let f = Fixture::new();
    import(&f, json!([check("check", "src/", false)]));
    assert!(f.call(&["run", "--run", "demo"]).status.success());
    let mut server = serve(&f);
    refused(
        &f,
        &[
            "operations",
            "inputs-changed",
            "--run",
            "demo",
            "--request-id",
            "traversal",
            "--revision",
            "r2",
            "--input",
            "src/../tests",
            "--reason",
            "changed",
        ],
        "checkout-relative paths",
    );
    assert_eq!(f.snapshot()["operations"][0]["state"], "passed");
    shutdown(&f, &mut server);
}

fn rerun(f: &Fixture, op: &str, request: &str, reason: &str) -> Value {
    call(
        f,
        &[
            "operations",
            "rerun",
            "--run",
            "demo",
            "--operation",
            op,
            "--reason",
            reason,
            "--request-id",
            request,
        ],
    )
}
fn rerun_args<'a>(op: &'a str, request: &'a str) -> [&'a str; 10] {
    [
        "operations",
        "rerun",
        "--run",
        "demo",
        "--operation",
        op,
        "--reason",
        "machine was saturated",
        "--request-id",
        request,
    ]
}
fn ready(f: &Fixture) {
    fs::write(f.root.join("ready.flag"), "ready").unwrap();
}

#[test]
fn environmental_rerun_charges_infrastructure_requeues_and_unblocks_dependents() {
    let f = Fixture::new();
    let mut dependent = check("downstream", "generated/", false);
    dependent["depends_on"] = json!([{"kind":"operation","id":"check"}]);
    import(&f, json!([check("check", "src/", true), dependent]));
    assert_eq!(f.call(&["run", "--run", "demo"]).status.code(), Some(3));
    let before = f.snapshot();
    assert_eq!(before["operations"][0]["state"], "failed");
    assert_eq!(before["operations"][1]["state"], "blocked");
    let failed_command = before["operations"][0]["command_id"].clone();
    let ledger = before["operations"][0]["repair"]["shared_ledger"].clone();
    refused(
        &f,
        &rerun_args("downstream", "dependent-alone"),
        "only a failed or invalidated operation",
    );
    ready(&f);
    let receipt = rerun(&f, "check", "env-rerun", "spawnSync ETIMEDOUT at 100% CPU");
    assert_eq!(receipt["charged"], "infrastructure");
    assert_eq!(receipt["task"], "A");
    assert_eq!(receipt["unblocked"], json!(["downstream"]));
    assert_eq!(receipt["status"], "requires_foreground_resume");
    assert_eq!(receipt["previous_command_id"], failed_command);
    assert_eq!(receipt["previous_exit_code"], 7);
    assert_eq!(receipt["history_preserved"], true);
    assert_eq!(receipt["duplicate"], false);
    assert_eq!(receipt["shared_ledger"]["work"], ledger["work"]);
    assert_eq!(
        receipt["shared_ledger"]["infrastructure"],
        ledger["infrastructure"].as_u64().unwrap() + 1
    );
    let requeued = f.snapshot();
    assert_eq!(requeued["operations"][0]["state"], "pending");
    assert_eq!(requeued["operations"][0]["command_id"], Value::Null);
    assert_eq!(requeued["operations"][1]["state"], "pending");
    let repair = &requeued["operations"][0]["repair"];
    assert_eq!(repair["infrastructure_reruns_charged"], 1);
    assert_eq!(repair["work_stages_charged"], 0);
    assert_eq!(
        repair["reruns"][0]["reason"],
        "spawnSync ETIMEDOUT at 100% CPU"
    );
    assert_eq!(repair["commands"].as_array().unwrap().len(), 1);
    // The same request replays its receipt without charging again.
    let replay = rerun(&f, "check", "env-rerun", "spawnSync ETIMEDOUT at 100% CPU");
    assert_eq!(replay["duplicate"], true);
    assert_eq!(replay["rerun_request_id"], receipt["rerun_request_id"]);
    refused(
        &f,
        &rerun_args("check", "env-rerun"),
        "conflicting operation rerun request id",
    );
    assert_eq!(
        f.snapshot()["operations"][0]["repair"]["shared_ledger"],
        receipt["shared_ledger"]
    );
    // The next explicit run executes the original invocation, then its dependent.
    assert!(f.call(&["run", "--run", "demo"]).status.success());
    let after = f.snapshot();
    assert_eq!(after["operations"][0]["state"], "passed");
    assert_eq!(after["operations"][1]["state"], "passed");
    assert_ne!(after["operations"][0]["command_id"], failed_command);
    let commands = after["operations"][0]["repair"]["commands"]
        .as_array()
        .unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0]["command_id"], failed_command);
    assert_eq!(commands[0]["exit_code"], 7);
    assert_eq!(commands[1]["exit_code"], 0);
    assert_eq!(
        after["operations"][0]["repair"]["reruns"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        after["tasks"][0]["attempts"],
        before["tasks"][0]["attempts"]
    );
    assert_eq!(
        after["operations"][0]["repair"]["shared_ledger"],
        receipt["shared_ledger"]
    );
    refused(&f, &rerun_args("check", "after-pass"), "already passed");
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The observed case: a final gate failed by work after its repair task completed.
/// The operator fixes the tree, records the change and has the controller recheck
/// the invalidated gates, without a worker attempt and without spending allowances.
#[test]
fn operator_fix_rechecks_invalidated_final_gates_without_a_worker() {
    let f = Fixture::new();
    let mut gate = check("docker", "src/", true);
    gate["depends_on"] = json!([{"kind":"operation","id":"check"}]);
    let mut last = check("dotnet", "src/", false);
    last["depends_on"] = json!([{"kind":"operation","id":"docker"}]);
    import(&f, json!([check("check", "src/", false), gate, last]));
    let first = f.call(&["run", "--run", "demo"]);
    assert_eq!(first.status.code(), Some(3));
    let explained = stderr(&first);
    assert!(
        explained.contains("required operation docker failed (exit 7"),
        "{explained}"
    );
    assert!(
        explained.contains("operations rerun --run demo --operation docker"),
        "{explained}"
    );
    assert!(
        explained.contains(
            "required operation dotnet is blocked. It waits for operation docker (failed)"
        ),
        "{explained}"
    );
    assert!(
        explained.contains("The controller repairs no check of A by itself (its `recovery.repair_failed_checks` is false)."),
        "{explained}"
    );
    let before = f.snapshot();
    assert_eq!(before["tasks"][0]["state"], "completed");
    let ledger = before["operations"][1]["repair"]["shared_ledger"].clone();
    refused(
        &f,
        &["retry", "--run", "demo", "--reason", "fixed", "A"],
        "completed work cannot be retried",
    );
    // The operator fixes the work, then records it without any live controller.
    ready(&f);
    let change = |revision: &str, request: &str| {
        f.call(&[
            "operations",
            "inputs-changed",
            "--run",
            "demo",
            "--request-id",
            request,
            "--revision",
            revision,
            "--input",
            "src/fix.rs",
            "--reason",
            "operator fixed the work after docker failed",
        ])
    };
    let same = change("r1", "same-revision");
    assert!(!same.status.success());
    assert!(
        stderr(&same).contains("operation check is already at revision r1"),
        "{}",
        stderr(&same)
    );
    let receipt = change("r2", "operator-fix");
    assert!(receipt.status.success(), "{}", stderr(&receipt));
    let receipt: Value = serde_json::from_slice(&receipt.stdout).unwrap();
    assert_eq!(receipt["invalidated"], json!(["check", "docker", "dotnet"]));
    let changed = f.snapshot();
    assert_eq!(changed["operations"][0]["state"], "invalidated");
    assert_eq!(changed["operations"][1]["state"], "invalidated");
    assert_eq!(changed["operations"][2]["state"], "pending");
    // Nothing reruns invalidated checks by itself; run says so and what to do.
    let stalled = f.call(&["run", "--run", "demo"]);
    assert_eq!(stalled.status.code(), Some(3));
    let explained = stderr(&stalled);
    assert!(
        explained.contains("required operation check is invalidated")
            && explained.contains("operations rerun --run demo --operation check"),
        "{explained}"
    );
    assert!(
        explained.contains(
            "docker is invalidated (inputs changed) and is requeued when operation check is rerun"
        ),
        "{explained}"
    );
    refused(
        &f,
        &rerun_args("docker", "behind-check"),
        "depends on operation check, which is invalidated",
    );
    let rerun = rerun(&f, "check", "recheck-r2", "operator fixed the work");
    assert_eq!(rerun["charged"], "none");
    assert_eq!(rerun["previous_state"], "invalidated");
    assert_eq!(rerun["revision"], "r2");
    assert_eq!(rerun["requeued"], json!(["docker"]));
    assert_eq!(rerun["shared_ledger"], ledger);
    let requeued = f.snapshot();
    for index in 0..3 {
        assert_eq!(requeued["operations"][index]["state"], "pending");
    }
    let finished = f.call(&["run", "--run", "demo"]);
    assert!(finished.status.success(), "{}", stderr(&finished));
    let after = f.snapshot();
    for index in 0..3 {
        assert_eq!(after["operations"][index]["state"], "passed");
    }
    assert_eq!(
        after["tasks"][0]["attempts"],
        before["tasks"][0]["attempts"]
    );
    let repair = &after["operations"][0]["repair"];
    assert_eq!(repair["infrastructure_reruns_charged"], 0);
    assert_eq!(repair["reruns"].as_array().unwrap().len(), 1);
    assert_eq!(repair["shared_ledger"], ledger);
    assert_eq!(
        after["operations"][1]["repair"]["commands"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    refused(&f, &rerun_args("check", "after-pass"), "already passed");
}

#[test]
fn rerun_refuses_worker_scope_running_checks_and_exhausted_infrastructure() {
    let f = Fixture::new();
    let mut slow = shell(if cfg!(windows) {
        "while (-not (Test-Path -LiteralPath 'release.flag')) { Start-Sleep -Milliseconds 50 }; exit 9"
    } else {
        "while [ ! -f release.flag ]; do sleep 0.05; done; exit 9"
    });
    slow["cwd"] = json!(".");
    let path = f.root.join("plan.json");
    let mut owner = task("A", &[], "completed", "implementation finished");
    owner["recovery"] = json!({"infrastructure_retries":1,"repair_failed_checks":false});
    fs::write(&path,serde_json::to_vec(&json!({"schema_version":1,"completion":"judgment","operation_placement":"final","tasks":[owner],"operations":[{"id":"check","stage":{"kind":"final","tasks":["A"]},"required":true,"revision":"r1","inputs":["src/"],"initial":slow,"repair_task":"A"}]})).unwrap()).unwrap();
    call(&f, &["import", path.to_str().unwrap(), "--run", "demo"]);
    let mut controller = Server(
        f.command()
            .args(["run", "--run", "demo"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    f.await_status(|s| s["operations"][0]["state"] == "running");
    // The live controller answers through its command endpoint and refuses.
    refused(&f, &rerun_args("check", "while-running"), "running");
    fs::write(f.root.join("release.flag"), "go").unwrap();
    assert_eq!(controller.0.wait().unwrap().code(), Some(3));
    assert_eq!(f.snapshot()["operations"][0]["state"], "failed");
    let worker = f
        .command()
        .env("JTASKS_ATTEMPT_ID", "attempt-1")
        .args(rerun_args("check", "from-worker"))
        .output()
        .unwrap();
    assert!(!worker.status.success());
    assert!(String::from_utf8_lossy(&worker.stderr).contains("worker attempt"));
    rerun(&f, "check", "first-rerun", "machine was saturated");
    assert_eq!(f.call(&["run", "--run", "demo"]).status.code(), Some(3));
    refused(
        &f,
        &rerun_args("check", "second-rerun"),
        "infrastructure allowance exhausted",
    );
    let snapshot = f.snapshot();
    assert_eq!(snapshot["operations"][0]["state"], "failed");
    assert_eq!(
        snapshot["operations"][0]["repair"]["reruns"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        snapshot["operations"][0]["repair"]["commands"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        snapshot["operations"][0]["repair"]["shared_ledger"]["work"],
        0
    );
}

fn final_plan(f: &Fixture, owner: Value, operations: Value) {
    let path = f.root.join("plan.json");
    fs::write(&path,serde_json::to_vec(&json!({"schema_version":1,"completion":"judgment","operation_placement":"final","tasks":[owner],"operations":operations})).unwrap()).unwrap();
    call(f, &["import", path.to_str().unwrap(), "--run", "demo"]);
}
fn decisions(f: &Fixture) -> String {
    let output = f.call(&["decisions", "list", "--run", "demo"]);
    assert!(output.status.success(), "{}", stderr(&output));
    String::from_utf8_lossy(&output.stdout).into_owned()
}
fn commands(snapshot: &Value, index: usize) -> usize {
    snapshot["operations"][index]["repair"]["commands"]
        .as_array()
        .unwrap()
        .len()
}

/// The case observed on 2026-12-04, now handled by the controller itself: the final
/// gates check -> test -> e2e -> docker -> dotnet, docker fails because of the work
/// after the repair task completed. The controller starts a repair attempt of that
/// task, charged as one work retry; the repaired tree passes, and docker and the
/// gate it blocked run again. The gates that had passed are not rerun.
#[test]
fn controller_starts_a_repair_attempt_for_a_gate_failed_by_the_work() {
    let f = Fixture::new();
    let mut gates = Vec::new();
    let names = ["check", "test", "e2e", "docker", "dotnet"];
    for (index, id) in names.iter().enumerate() {
        let mut gate = check(id, "src/", *id == "docker");
        if index > 0 {
            gate["depends_on"] = json!([{"kind":"operation","id":names[index - 1]}]);
        }
        gates.push(gate);
    }
    let mut owner = task("A", &[], "completed", "review finished");
    // Long enough for this test to fix the tree while the repair attempt works.
    owner["executor"]["delay_ms"] = json!(1500);
    final_plan(&f, owner, json!(gates));
    let mut controller = Server(
        f.command()
            .args(["run", "--run", "demo"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let repairing = f.await_status(|s| {
        s["tasks"][0]["attempts"].as_array().unwrap().len() == 2
            && s["tasks"][0]["state"] == "running"
    });
    assert_eq!(repairing["operations"][2]["state"], "passed");
    assert_eq!(repairing["operations"][3]["state"], "failed");
    assert_eq!(repairing["operations"][4]["state"], "blocked");
    let failed = repairing["operations"][3]["command_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let automatic = &repairing["operations"][3]["repair"]["automatic"];
    assert_eq!(automatic[0]["state"], "repairing");
    assert_eq!(automatic[0]["failed_command_id"], failed.as_str());
    assert_eq!(automatic[0]["charged"], "work");
    assert_eq!(
        repairing["operations"][3]["repair"]["shared_ledger"]["work"],
        1
    );
    // The worker's ticket names the check, its command and where its output is.
    let attempt = repairing["tasks"][0]["attempts"][1]["id"].as_str().unwrap();
    let ticket =
        fs::read_to_string(f.data.join("attempts").join(attempt).join("ticket.md")).unwrap();
    assert!(ticket.contains("## Failed checks to repair"), "{ticket}");
    assert!(ticket.contains("### Check `docker`"), "{ticket}");
    assert!(
        ticket.contains(&format!("Failed: exit 7 (command {failed})")),
        "{ticket}"
    );
    assert!(
        ticket.contains(&format!(
            "jtasks exec output {failed} --stream stderr --text"
        )),
        "{ticket}"
    );
    assert!(ticket.contains("stderr.log"), "{ticket}");
    assert!(!ticket.contains("### Check `dotnet`"), "{ticket}");
    // The repair attempt fixes the work.
    ready(&f);
    assert_eq!(controller.0.wait().unwrap().code(), Some(0));
    let after = f.snapshot();
    for index in 0..5 {
        assert_eq!(
            after["operations"][index]["state"], "passed",
            "{}",
            names[index]
        );
    }
    assert_eq!(after["tasks"][0]["state"], "completed");
    assert_eq!(after["tasks"][0]["attempts"].as_array().unwrap().len(), 2);
    assert_eq!(after["tasks"][0]["attempts"][1]["outcome"], "completed");
    let repair = &after["operations"][3]["repair"];
    assert_eq!(repair["shared_ledger"]["work"], 1);
    assert_eq!(repair["shared_ledger"]["infrastructure"], 0);
    assert_eq!(repair["automatic"].as_array().unwrap().len(), 1);
    assert_eq!(repair["automatic"][0]["state"], "passed");
    assert_eq!(commands(&after, 3), 2);
    assert_eq!(
        after["operations"][3]["repair"]["commands"][0]["exit_code"],
        7
    );
    assert_eq!(
        after["operations"][3]["repair"]["commands"][1]["exit_code"],
        0
    );
    for index in [0, 1, 2, 4] {
        assert_eq!(commands(&after, index), 1, "{}", names[index]);
    }
    let decisions = decisions(&f);
    assert!(
        decisions.contains("\"actor\":\"controller\""),
        "{decisions}"
    );
    assert!(
        decisions
            .contains("Start a repair attempt of A (work retry 1 of 2), then run docker again"),
        "{decisions}"
    );
}

/// With the shared work allowance spent, the controller starts no further repair
/// attempt and exits 3 saying so; the 2.3.0 operator path still finishes the run.
#[test]
fn exhausted_repair_allowance_stops_with_the_explanation() {
    let f = Fixture::new();
    let mut last = check("dotnet", "src/", false);
    last["depends_on"] = json!([{"kind":"operation","id":"docker"}]);
    final_plan(
        &f,
        task("A", &[], "completed", "review finished"),
        json!([check("docker", "src/", true), last]),
    );
    let first = f.call(&["run", "--run", "demo"]);
    assert_eq!(first.status.code(), Some(3));
    let explained = stderr(&first);
    assert!(
        explained.contains("required operation docker failed (exit 7"),
        "{explained}"
    );
    assert!(
        explained.contains(
            "The controller started no repair attempt: the work allowance of A is spent (2/2)."
        ),
        "{explained}"
    );
    assert!(
        explained.contains("operations rerun --run demo --operation docker"),
        "{explained}"
    );
    let before = f.snapshot();
    assert_eq!(before["tasks"][0]["state"], "completed");
    // The initial attempt and two repair attempts, one work retry each.
    assert_eq!(before["tasks"][0]["attempts"].as_array().unwrap().len(), 3);
    assert_eq!(before["operations"][0]["state"], "failed");
    assert_eq!(before["operations"][1]["state"], "blocked");
    let repair = &before["operations"][0]["repair"];
    assert_eq!(repair["shared_ledger"]["work"], 2);
    let states: Vec<&str> = repair["automatic"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["state"].as_str().unwrap())
        .collect();
    assert_eq!(states, ["failed", "failed", "exhausted"]);
    assert_eq!(repair["automatic"][2]["charged"], "none");
    assert_eq!(commands(&before, 0), 3);
    assert!(decisions(&f).contains("Start no repair attempt"));
    // A second run decides nothing new and starts nothing.
    assert_eq!(f.call(&["run", "--run", "demo"]).status.code(), Some(3));
    let again = f.snapshot();
    assert_eq!(
        again["tasks"][0]["attempts"],
        before["tasks"][0]["attempts"]
    );
    assert_eq!(
        again["operations"][0]["repair"]["automatic"],
        repair["automatic"]
    );
    // The operator fixes the tree and has the controller check it again.
    ready(&f);
    let change = f.call(&[
        "operations",
        "inputs-changed",
        "--run",
        "demo",
        "--request-id",
        "operator-fix",
        "--revision",
        "r2",
        "--input",
        "src/fix.rs",
        "--reason",
        "operator fixed the work",
    ]);
    assert!(change.status.success(), "{}", stderr(&change));
    let receipt = rerun(&f, "docker", "recheck-r2", "operator fixed the work");
    assert_eq!(receipt["charged"], "none");
    assert_eq!(receipt["controller_repair"], Value::Null);
    let finished = f.call(&["run", "--run", "demo"]);
    assert!(finished.status.success(), "{}", stderr(&finished));
    let after = f.snapshot();
    assert_eq!(after["operations"][0]["state"], "passed");
    assert_eq!(after["operations"][1]["state"], "passed");
    assert_eq!(
        after["tasks"][0]["attempts"],
        before["tasks"][0]["attempts"]
    );
    assert_eq!(after["operations"][0]["repair"]["shared_ledger"]["work"], 2);
}
