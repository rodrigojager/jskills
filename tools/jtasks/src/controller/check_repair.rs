//! Controller-started repair of required checks that failed because of the work.
//!
//! When a required check fails after its responsible (repair) task completed,
//! nothing else would ever start a worker for it. The controller starts one new
//! attempt of that task itself, charged as a work retry of the task lineage's
//! shared allowance, and its ticket names the failed checks. When that attempt
//! completes, the original checks run again and their blocked or invalidated
//! dependents are requeued. With the allowance exhausted, or with
//! `recovery.repair_failed_checks` false, the check stays failed for an operator.
use crate::{
    domain::{
        operations::{Operation, Stage},
        recovery::Policy,
        types::Plan,
    },
    storage::{Store, Workspace},
};
use anyhow::{Result, bail};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn responsible(op: &Operation) -> Option<&str> {
    op.repair_task.as_deref().or(match &op.stage {
        Stage::Task { task } => Some(task.as_str()),
        _ => None,
    })
}

fn recorded(conn: &Connection) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='operation_repair_attempts')",
        [],
        |r| r.get(0),
    )?)
}

/// The responsible lineage's policy as recorded at import.
fn policy(conn: &Connection, run: &str, task: &str) -> Result<Policy> {
    let root = super::graph::root(conn, run, task)?;
    let policy: Option<String> = conn
        .query_row(
            "SELECT policy FROM recovery_lineages WHERE run_id=?1 AND task_id=?2",
            [run, root.as_str()],
            |r| r.get(0),
        )
        .optional()?;
    Ok(policy
        .map(|policy| serde_json::from_str(&policy))
        .transpose()?
        .unwrap_or_default())
}

/// A check failed by what it checked: a nonzero exit, or its own deadline. A
/// launch failure, an explicit stop or unknown custody says nothing about the work.
fn failed_by_work(conn: &Connection, command: &str) -> Result<Option<Option<i32>>> {
    let row: Option<(String, Option<i32>, Option<String>)> = conn
        .query_row(
            "SELECT state,exit_code,reason FROM managed_commands WHERE id=?1",
            [command],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    Ok(match row {
        Some((state, exit, _)) if state == "exited" && exit != Some(0) => Some(exit),
        Some((state, exit, reason))
            if state == "stopped" && reason.as_deref() == Some("command_deadline") =>
        {
            Some(exit)
        }
        _ => None,
    })
}

fn task_state(conn: &Connection, run: &str, task: &str) -> Result<String> {
    Ok(conn.query_row(
        "SELECT state FROM tasks WHERE run_id=?1 AND id=?2",
        [run, task],
        |r| r.get(0),
    )?)
}

fn live_attempt(conn: &Connection, run: &str, task: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM attempts WHERE run_id=?1 AND task_id=?2 AND state IN ('launch_intent','running','uncertain'))",
        [run, task],
        |r| r.get(0),
    )?)
}

/// Old custody blocks a new attempt: a live or uncertain attempt of the task,
/// a command it owns, a command of the check itself, or an open repair stage.
fn custody_clear(conn: &Connection, run: &str, task: &str, operation: &str) -> Result<bool> {
    if live_attempt(conn, run, task)? || super::recovery::live_commands(conn, run, task)? {
        return Ok(false);
    }
    let command: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM managed_commands WHERE run_id=?1 AND json_extract(spec,'$.operation')=?2 AND state IN ('queued','intent','running','stopping','unknown'))",
        [run, operation],
        |r| r.get(0),
    )?;
    let stage: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM operation_repair_cycles WHERE run_id=?1 AND operation_id=?2 AND outcome IS NULL)",
        [run, operation],
        |r| r.get(0),
    )?;
    Ok(!command && !stage)
}

struct Failure {
    operation: String,
    command: String,
    exit: Option<i32>,
}

/// Runs in the controller's operation tick, the only writer. Returns whether
/// anything changed that admission or the operation scheduler must see.
pub fn tick(workspace: &Workspace, store: &Store, run: &str, plan: &Plan) -> Result<bool> {
    if !recorded(&store.conn)? {
        return Ok(false);
    }
    let mut progressed = settle(store, run)?;
    progressed |= recheck(store, run)?;
    progressed |= decide(workspace, store, run, plan)?;
    Ok(progressed)
}

/// A recheck ends when the check it requeued passes or fails again.
fn settle(store: &Store, run: &str) -> Result<bool> {
    Ok(store.conn.execute(
        "UPDATE operation_repair_attempts SET state=(SELECT o.state FROM operations o WHERE o.run_id=operation_repair_attempts.run_id AND o.id=operation_repair_attempts.operation_id) WHERE run_id=?1 AND state='rechecking' AND (SELECT o.state FROM operations o WHERE o.run_id=operation_repair_attempts.run_id AND o.id=operation_repair_attempts.operation_id) IN ('passed','failed')",
        [run],
    )? > 0)
}

/// Once the repair attempt completed, the original check runs again.
fn recheck(store: &Store, run: &str) -> Result<bool> {
    let rows: Vec<(String, String, String, i64)> = store
        .conn
        .prepare("SELECT operation_id,failed_command_id,task_id,baseline FROM operation_repair_attempts WHERE run_id=?1 AND state='repairing' ORDER BY rowid")?
        .query_map([run], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut progressed = false;
    for (operation, failed, task, baseline) in rows {
        if !matches!(
            task_state(&store.conn, run, &task)?.as_str(),
            "completed" | "verification_pending"
        ) {
            continue;
        }
        let repaired: Option<String> = store
            .conn
            .query_row(
                "SELECT id FROM attempts WHERE run_id=?1 AND task_id=?2 AND rowid>?3 AND outcome='completed' AND state NOT IN ('launch_intent','running','uncertain') ORDER BY rowid DESC LIMIT 1",
                params![run, task, baseline],
                |r| r.get(0),
            )
            .optional()?;
        let Some(attempt) = repaired else {
            continue;
        };
        let tx = store.conn.unchecked_transaction()?;
        let state: String = tx.query_row(
            "SELECT state FROM operations WHERE run_id=?1 AND id=?2",
            [run, operation.as_str()],
            |r| r.get(0),
        )?;
        let detail = if matches!(state.as_str(), "failed" | "invalidated") {
            let request = format!("operation-repair-recheck-{}", uuid::Uuid::new_v4());
            let (unblocked, requeued) =
                super::operation_repair::requeue(&tx, run, &operation, &request)?;
            tx.execute("UPDATE operation_repair_attempts SET state='rechecking' WHERE run_id=?1 AND operation_id=?2 AND failed_command_id=?3",[run,operation.as_str(),failed.as_str()])?;
            json!({"operation":operation,"task":task,"repair_attempt":attempt,"failed_command_id":failed,"recheck_request_id":request,"unblocked":unblocked,"requeued":requeued})
        } else {
            // Someone else already moved the check on; the repair has no check to rerun.
            tx.execute("UPDATE operation_repair_attempts SET state='superseded' WHERE run_id=?1 AND operation_id=?2 AND failed_command_id=?3",[run,operation.as_str(),failed.as_str()])?;
            json!({"operation":operation,"task":task,"repair_attempt":attempt,"failed_command_id":failed,"superseded_by_state":state})
        };
        tx.execute(
            "INSERT INTO journal(run_id,task_id,attempt_id,event,detail) VALUES(?1,?2,?3,'operation_repair_recheck',?4)",
            params![run, task, attempt, detail.to_string()],
        )?;
        tx.commit()?;
        progressed = true;
    }
    Ok(progressed)
}

/// A required check failed by the work, its responsible task complete and no
/// custody left: start a repair attempt, or record that the allowance is spent.
fn decide(workspace: &Workspace, store: &Store, run: &str, plan: &Plan) -> Result<bool> {
    let mut groups: BTreeMap<String, Vec<Failure>> = BTreeMap::new();
    for op in plan.operations.iter().filter(|op| op.required) {
        let Some(task) = responsible(op) else {
            continue;
        };
        let (state, command): (String, Option<String>) = store.conn.query_row(
            "SELECT state,command_id FROM operations WHERE run_id=?1 AND id=?2",
            [run, op.id.as_str()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let Some(command) = command.filter(|_| state == "failed") else {
            continue;
        };
        let Some(exit) = failed_by_work(&store.conn, &command)? else {
            continue;
        };
        let decided: bool = store.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM operation_repair_attempts WHERE run_id=?1 AND operation_id=?2 AND failed_command_id=?3)",
            [run, op.id.as_str(), command.as_str()],
            |r| r.get(0),
        )?;
        if decided
            || !matches!(
                task_state(&store.conn, run, task)?.as_str(),
                "completed" | "verification_pending"
            )
            || !policy(&store.conn, run, task)?.repair_failed_checks
            || !custody_clear(&store.conn, run, task, &op.id)?
        {
            continue;
        }
        groups.entry(task.to_owned()).or_default().push(Failure {
            operation: op.id.clone(),
            command,
            exit,
        });
    }
    let mut started = false;
    let decided = !groups.is_empty();
    for (task, failures) in groups {
        started |= start(store, run, &task, &failures)?;
    }
    if decided {
        super::questions::project(workspace, &store.conn, run)?;
    }
    Ok(started)
}

/// One transaction: the decision, the journal and the decisions list agree.
fn start(store: &Store, run: &str, task: &str, failures: &[Failure]) -> Result<bool> {
    let tx = store.conn.unchecked_transaction()?;
    let ledger = super::recovery::ledger(&tx, run, task)?;
    let root = super::graph::root(&tx, run, task)?;
    let previous = task_state(&tx, run, task)?;
    let (baseline, last): (i64, String) = tx.query_row(
        "SELECT rowid,id FROM attempts WHERE run_id=?1 AND task_id=?2 ORDER BY rowid DESC LIMIT 1",
        [run, task],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let checks: Vec<Value> = failures
        .iter()
        .map(|f| json!({"operation":f.operation,"failed_command_id":f.command,"exit_code":f.exit}))
        .collect();
    let names: Vec<&str> = failures.iter().map(|f| f.operation.as_str()).collect();
    let names = names.join(", ");
    let failed = failures
        .iter()
        .map(|f| {
            format!(
                "{} ({})",
                f.operation,
                f.exit
                    .map_or_else(|| "deadline".to_owned(), |code| format!("exit {code}"))
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let exhausted = ledger.work >= ledger.work_limit;
    let decision = json!({
        "task": task,
        "checks": checks,
        "charged": if exhausted { "none" } else { "work" },
        "work_used": ledger.work,
        "work_limit": ledger.work_limit,
        "previous_task_state": previous,
        "baseline_attempt": last,
    });
    let state = if exhausted { "exhausted" } else { "repairing" };
    for failure in failures {
        tx.execute("INSERT INTO operation_repair_attempts(run_id,operation_id,failed_command_id,task_id,state,baseline,previous_state,decision) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![run,failure.operation,failure.command,task,state,baseline,previous,decision.to_string()])?;
    }
    let (situation, choice) = if exhausted {
        (
            format!(
                "Required checks {failed} failed after task {task} completed; its work allowance is spent ({}/{}).",
                ledger.work, ledger.work_limit
            ),
            format!(
                "Start no repair attempt; {names} stay failed for an operator (`jtasks run` explains the commands)."
            ),
        )
    } else {
        (
            format!("Required checks {failed} failed after task {task} completed."),
            format!(
                "Start a repair attempt of {task} (work retry {} of {}), then run {names} again and the checks that wait for them.",
                ledger.work + 1,
                ledger.work_limit
            ),
        )
    };
    tx.execute(
        "INSERT INTO journal(run_id,task_id,attempt_id,event,detail) VALUES(?1,?2,?3,?4,?5)",
        params![
            run,
            task,
            last,
            if exhausted {
                "operation_repair_exhausted"
            } else {
                "operation_repair_started"
            },
            decision.to_string()
        ],
    )?;
    let request = format!(
        "controller-repair-{}",
        &uuid::Uuid::new_v4().simple().to_string()[..16]
    );
    let record = json!({"request_id":request,"actor":"controller","situation":situation,"decision":choice,"deviation":"none"});
    super::questions::record_controller(&tx, run, task, &last, &request, &record)?;
    if !exhausted {
        // The next admission starts the task again as a work retry, fresh session.
        tx.execute(
            "UPDATE recovery_lineages SET next_kind='work',resume_attempt=NULL WHERE run_id=?1 AND task_id=?2",
            [run, root.as_str()],
        )?;
        tx.execute(
            "UPDATE tasks SET state='pending' WHERE run_id=?1 AND id=?2",
            [run, task],
        )?;
    }
    tx.commit()?;
    Ok(!exhausted)
}

/// An operator rerun takes the check over from a controller-started repair. A
/// repair attempt that never launched is withdrawn (the task returns to its
/// completed state, nothing was charged); one that ran is superseded. A running
/// repair attempt is never preempted.
pub fn release_for_operator(tx: &Connection, run: &str, operation: &str) -> Result<Value> {
    if !recorded(tx)? {
        return Ok(Value::Null);
    }
    let rows: Vec<(String, String, i64, String)> = tx
        .prepare("SELECT failed_command_id,task_id,baseline,previous_state FROM operation_repair_attempts WHERE run_id=?1 AND operation_id=?2 AND state='repairing'")?
        .query_map([run, operation], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let Some((failed, task, baseline, previous)) = rows.into_iter().next_back() else {
        return Ok(Value::Null);
    };
    if live_attempt(tx, run, &task)? {
        bail!(
            "the controller's repair attempt of {task} for operation {operation} is running; let it finish, it reruns the check itself"
        );
    }
    let launched: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM attempts WHERE run_id=?1 AND task_id=?2 AND rowid>?3)",
        params![run, task, baseline],
        |r| r.get(0),
    )?;
    let others: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM operation_repair_attempts WHERE run_id=?1 AND task_id=?2 AND state='repairing' AND operation_id<>?3)",
        [run, task.as_str(), operation],
        |r| r.get(0),
    )?;
    let outcome = if !launched && !others {
        tx.execute(
            "UPDATE tasks SET state=?3 WHERE run_id=?1 AND id=?2 AND state='pending'",
            [run, task.as_str(), previous.as_str()],
        )?;
        "withdrawn"
    } else {
        "superseded"
    };
    tx.execute("UPDATE operation_repair_attempts SET state='superseded' WHERE run_id=?1 AND operation_id=?2 AND state='repairing'",[run,operation])?;
    let detail =
        json!({"operation":operation,"task":task,"failed_command_id":failed,"repair":outcome});
    tx.execute(
        "INSERT INTO journal(run_id,task_id,event,detail) VALUES(?1,?2,'operation_repair_released',?3)",
        params![run, task, detail.to_string()],
    )?;
    Ok(detail)
}

/// Controller repairs of one check, oldest first, for `operations status`.
pub fn facts(conn: &Connection, run: &str, operation: &str) -> Result<Vec<Value>> {
    if !recorded(conn)? {
        return Ok(Vec::new());
    }
    conn.prepare("SELECT failed_command_id,task_id,state,decision FROM operation_repair_attempts WHERE run_id=?1 AND operation_id=?2 ORDER BY rowid")?
        .query_map([run, operation], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
        })?
        .map(|row| {
            let (command, task, state, decision) = row?;
            let decision: Value = serde_json::from_str(&decision)?;
            Ok(json!({"failed_command_id":command,"task":task,"state":state,"charged":decision["charged"],"work_used":decision["work_used"],"work_limit":decision["work_limit"]}))
        })
        .collect()
}

/// What `jtasks run` adds when it exits 3 with this required check failed.
pub fn explain(conn: &Connection, run: &str, op: &Operation) -> Result<Option<String>> {
    let Some(task) = responsible(op) else {
        return Ok(None);
    };
    let latest: Option<(String, String)> = if recorded(conn)? {
        conn.query_row(
            "SELECT state,decision FROM operation_repair_attempts WHERE run_id=?1 AND operation_id=?2 ORDER BY rowid DESC LIMIT 1",
            [run, op.id.as_str()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
    } else {
        None
    };
    let initialized: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='recovery_lineages')",
        [],
        |r| r.get(0),
    )?;
    if initialized && !policy(conn, run, task)?.repair_failed_checks {
        return Ok(Some(format!(
            "The controller repairs no check of {task} by itself (its `recovery.repair_failed_checks` is false)."
        )));
    }
    Ok(match latest {
        Some((state, decision)) if state == "exhausted" => {
            let decision: Value = serde_json::from_str(&decision)?;
            Some(format!(
                "The controller started no repair attempt: the work allowance of {task} is spent ({}/{}).",
                decision["work_used"], decision["work_limit"]
            ))
        }
        Some((state, _)) if state == "repairing" => Some(format!(
            "The controller started a repair attempt of {task} for it, which did not complete; `jtasks retry --run {run} --reason \"<what changed>\" {task}` starts another one, and the check runs again when it completes."
        )),
        _ => None,
    })
}
