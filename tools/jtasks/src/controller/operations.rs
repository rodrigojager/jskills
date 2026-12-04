//! Declared operations share command custody; their outcomes never fabricate task reports.
use crate::{
    domain::{
        operations::{Dependency, Operation, Stage},
        types::Plan,
    },
    execution::commands::CommandSpec,
    storage::{Store, Workspace},
};
use anyhow::Result;
use rusqlite::{Connection, params};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize)]
pub struct OperationStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkpoint: Option<serde_json::Value>,
    pub id: String,
    pub state: String,
    pub required: bool,
    pub revision: String,
    pub inputs: Vec<String>,
    pub stage: Stage,
    pub repair_task: Option<String>,
    pub command_id: Option<String>,
    pub exit_code: Option<i32>,
    pub initial: crate::domain::operations::Invocation,
    pub repair: serde_json::Value,
}

pub fn read(conn: &Connection, run: &str) -> Result<Vec<OperationStatus>> {
    read_page(conn, run, 0, i64::MAX)
}

/// Only the requested page is loaded from storage.
pub fn read_page(
    conn: &Connection,
    run: &str,
    after: i64,
    limit: i64,
) -> Result<Vec<OperationStatus>> {
    let mut statement = conn.prepare(
        "SELECT id,state,spec,command_id,revision FROM operations WHERE run_id=?1 ORDER BY ordinal LIMIT ?2 OFFSET ?3",
    )?;
    let rows = statement
        .query_map(params![run, limit, after], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(|(id, state, spec, command_id, revision)| {
            let op: Operation = serde_json::from_str(&spec)?;
            let exit_code = if let Some(command) = &command_id {
                conn.query_row(
                    "SELECT exit_code FROM managed_commands WHERE id=?1",
                    [command],
                    |r| r.get(0),
                )?
            } else {
                None
            };
            let repair = super::operation_repair::facts(conn, run, &id)?;
            let repair_task = op.repair_task.clone().or_else(|| match &op.stage {
                Stage::Task { task } => Some(task.clone()),
                _ => None,
            });
            Ok(OperationStatus {
                checkpoint: op
                    .checkpoint
                    .as_ref()
                    .map(|declaration| super::checkpoints::status(conn, run, &id, declaration))
                    .transpose()?,
                id,
                state,
                required: op.required,
                revision,
                inputs: op.inputs,
                stage: op.stage,
                repair_task,
                command_id,
                exit_code,
                initial: op.initial,
                repair,
            })
        })
        .collect()
}

fn plan(store: &Store, run: &str) -> Result<Plan> {
    let json: String = store
        .conn
        .query_row("SELECT plan FROM runs WHERE id=?1", [run], |r| r.get(0))?;
    Ok(serde_json::from_str(&json)?)
}
fn states(store: &Store, run: &str, table: &str) -> Result<HashMap<String, String>> {
    // Table names are internal constants, never user input.
    let mut statement = store
        .conn
        .prepare(&format!("SELECT id,state FROM {table} WHERE run_id=?1"))?;
    Ok(statement
        .query_map([run], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?)
}
pub fn task_ready(store: &Store, run: &str, task: &str) -> Result<bool> {
    let operations = states(store, run, "operations")?;
    Ok(plan(store,run)?.operations.iter().all(|op| !matches!(&op.stage, Stage::Prerequisite { consumers } if consumers.iter().any(|id| id == task)) || operations.get(&op.id).is_some_and(|state|state == "passed")))
}

fn candidate(state: &str) -> bool {
    matches!(state, "completed" | "verification_pending")
}
fn impossible(state: &str) -> bool {
    matches!(state, "failed" | "blocked" | "needs_intervention")
}

/// Reconcile command outcomes even when explicit stop has disabled admission.
pub fn reconcile(store: &Store, run: &str) -> Result<bool> {
    Ok(store.conn.execute("UPDATE operations SET state=CASE (SELECT state FROM managed_commands WHERE id=operations.command_id) WHEN 'exited' THEN CASE WHEN (SELECT exit_code FROM managed_commands WHERE id=operations.command_id)=0 THEN 'passed' ELSE 'failed' END WHEN 'unknown' THEN 'blocked' ELSE 'failed' END WHERE run_id=?1 AND state='running' AND (SELECT state FROM managed_commands WHERE id=operations.command_id) IN ('exited','launch_failed','stopped','unknown')", [run])? > 0)
}

/// Why an unfinished run cannot go on by itself: one line per required check
/// that has not passed and per unfinished task, each naming its state and the
/// command an operator can use. Read only; printed when `jtasks run` exits 3.
pub fn explain(conn: &Connection, run: &str) -> Result<Vec<String>> {
    let json: String = conn.query_row("SELECT plan FROM runs WHERE id=?1", [run], |r| r.get(0))?;
    let plan: Plan = serde_json::from_str(&json)?;
    let state_of = |table: &str| -> Result<HashMap<String, String>> {
        let mut statement =
            conn.prepare(&format!("SELECT id,state FROM {table} WHERE run_id=?1"))?;
        Ok(statement
            .query_map([run], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?)
    };
    let operations = state_of("operations")?;
    let tasks = state_of("tasks")?;
    let state = |map: &HashMap<String, String>, id: &str| {
        map.get(id).cloned().unwrap_or_else(|| "unknown".into())
    };
    let mut lines = Vec::new();
    for op in plan.operations.iter().filter(|op| op.required) {
        let current = state(&operations, &op.id);
        let repair = op.repair_task.clone().or_else(|| match &op.stage {
            Stage::Task { task } => Some(task.clone()),
            _ => None,
        });
        let repair = repair.as_deref().unwrap_or("its task");
        let upstream: Vec<String> = op
            .depends_on
            .iter()
            .filter_map(|dependency| match dependency {
                Dependency::Operation { id } => {
                    let s = state(&operations, id);
                    (s != "passed").then(|| format!("operation {id} ({s})"))
                }
                Dependency::TaskCandidate { id } | Dependency::TaskCompleted { id } => {
                    let s = state(&tasks, id);
                    (s != "completed").then(|| format!("task {id} ({s})"))
                }
            })
            .chain(match &op.stage {
                Stage::Group { tasks: producers } | Stage::Final { tasks: producers } => producers
                    .iter()
                    .filter_map(|id| {
                        let s = state(&tasks, id);
                        (s != "completed").then(|| format!("task {id} ({s})"))
                    })
                    .collect::<Vec<_>>(),
                _ => Vec::new(),
            })
            .collect();
        let waiting = if upstream.is_empty() {
            String::new()
        } else {
            format!(" It waits for {}.", upstream.join(", "))
        };
        let line = match current.as_str() {
            "passed" => continue,
            "failed" => {
                let (command, exit): (Option<String>, Option<i32>) = conn.query_row(
                    "SELECT o.command_id,(SELECT exit_code FROM managed_commands m WHERE m.id=o.command_id) FROM operations o WHERE o.run_id=?1 AND o.id=?2",
                    [run, op.id.as_str()],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                let exit =
                    exit.map_or_else(|| "no exit code".to_owned(), |code| format!("exit {code}"));
                let command = command.as_deref().unwrap_or("none");
                let controller = super::check_repair::explain(conn, run, op)?
                    .map(|note| format!(" {note}"))
                    .unwrap_or_default();
                format!(
                    "required operation {id} failed ({exit}, command {command}); its repair task {repair} is {task_state}.{controller} Environment fault: `jtasks operations rerun --run {run} --operation {id} --reason \"<what was wrong>\"`. Work fault fixed in the tree: `jtasks operations inputs-changed --run {run} --request-id <new id> --revision <new revision> --input <changed path> --reason \"<the fix>\"`, then `jtasks operations rerun --run {run} --operation <first invalidated check> --reason \"<the fix>\"`.",
                    id = op.id,
                    task_state = state(&tasks, repair),
                )
            }
            "invalidated" => {
                let blocked_upstream =
                    op.depends_on
                        .iter()
                        .find_map(|dependency| match dependency {
                            Dependency::Operation { id }
                                if matches!(
                                    state(&operations, id).as_str(),
                                    "invalidated" | "failed" | "blocked"
                                ) =>
                            {
                                Some(id.clone())
                            }
                            _ => None,
                        });
                match blocked_upstream {
                    Some(upstream) => format!(
                        "required operation {id} is invalidated (inputs changed) and is requeued when operation {upstream} is rerun.",
                        id = op.id
                    ),
                    None => format!(
                        "required operation {id} is invalidated (inputs changed); nothing runs it again by itself: `jtasks operations rerun --run {run} --operation {id} --reason \"<what changed>\"` requeues it and its invalidated dependents without a worker.",
                        id = op.id
                    ),
                }
            }
            "repairing" => format!(
                "required operation {id} has an open corrective stage of {repair}; its worker finishes it with `jtasks operations repair-finish`.",
                id = op.id
            ),
            other => format!("required operation {id} is {other}.{waiting}", id = op.id),
        };
        lines.push(line);
    }
    let mut unfinished: Vec<String> = plan
        .tasks
        .iter()
        .filter_map(|task| {
            let s = state(&tasks, &task.id);
            (!matches!(s.as_str(), "completed" | "superseded"))
                .then(|| format!("{} ({s})", task.id))
        })
        .collect();
    unfinished.sort();
    if !unfinished.is_empty() {
        lines.push(format!(
            "unfinished tasks: {}. Read `jtasks status --run {run}` and the last attempt of each; `jtasks retry --run {run} --reason \"<what changed>\" <task>` starts a new attempt of a task that is not complete.",
            unfinished.join(", ")
        ));
    }
    Ok(lines)
}

/// Runs only from the foreground controller after process observations, before admission.
pub fn tick(
    workspace: &Workspace,
    store: &Store,
    run: &str,
    commands: &mut super::commands::Service,
) -> Result<bool> {
    let plan = plan(store, run)?;
    if plan.operations.is_empty() {
        return Ok(false);
    }
    // Bind exactly one stable initial request to each logical operation. A restart
    // reuses the persisted handle; unknown custody remains blocked for intervention.
    let mut progressed = reconcile(store, run)?;
    // A required check failed by the work starts a repair of its responsible
    // task; a completed repair requeues the check. Both before the maps below.
    progressed |= super::check_repair::tick(workspace, store, run, &plan)?;
    let mut operations = states(store, run, "operations")?;
    // Blocked only by producer states (no command ever started): such an
    // operation becomes pending again once no need is impossible any more.
    let producer_blocked: std::collections::HashSet<String> = store
        .conn
        .prepare(
            "SELECT id FROM operations WHERE run_id=?1 AND state='blocked' AND command_id IS NULL",
        )?
        .query_map([run], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut tasks = states(store, run, "tasks")?;
    for (id, state) in &mut tasks {
        if state == "verification_pending"
            && crate::domain::operations::task_checks(&plan, id)
                .all(|op| operations.get(&op.id).is_some_and(|s| s == "passed"))
        {
            store.conn.execute("UPDATE tasks SET state='completed' WHERE run_id=?1 AND id=?2 AND state='verification_pending'", [run,id.as_str()])?;
            *state = "completed".into();
            progressed = true;
        }
    }
    for operation in &plan.operations {
        let blocked = producer_blocked.contains(&operation.id)
            && operations
                .get(&operation.id)
                .is_some_and(|s| s == "blocked");
        if !blocked
            && operations
                .get(&operation.id)
                .is_none_or(|state| state != "pending")
        {
            continue;
        }
        let mut needs: Vec<(String, bool)> = Vec::new();
        match &operation.stage {
            Stage::Prerequisite { .. } => {}
            Stage::Task { task } => needs.push((tasks[task].clone(), true)),
            Stage::Group { tasks: producers } | Stage::Final { tasks: producers } => {
                for id in producers {
                    needs.push((tasks[id].clone(), false));
                }
            }
        }
        for dependency in &operation.depends_on {
            match dependency {
                Dependency::Operation { id } => needs.push((operations[id].clone(), false)),
                Dependency::TaskCandidate { id } => needs.push((tasks[id].clone(), true)),
                Dependency::TaskCompleted { id } => needs.push((tasks[id].clone(), false)),
            }
        }
        if needs.iter().any(|(state, _)| impossible(state)) {
            if !blocked {
                store.conn.execute(
                    "UPDATE operations SET state='blocked' WHERE run_id=?1 AND id=?2",
                    [run, &operation.id],
                )?;
                operations.insert(operation.id.clone(), "blocked".into());
                progressed = true;
            }
            continue;
        }
        if blocked {
            store.conn.execute(
                "UPDATE operations SET state='pending' WHERE run_id=?1 AND id=?2 AND state='blocked' AND command_id IS NULL",
                [run, &operation.id],
            )?;
            operations.insert(operation.id.clone(), "pending".into());
            progressed = true;
        }
        if !needs.iter().all(|(state, is_candidate)| {
            if *is_candidate {
                candidate(state)
            } else {
                matches!(state.as_str(), "completed" | "passed")
            }
        }) {
            continue;
        }
        let request: String = store.conn.query_row(
            "SELECT request_id FROM operations WHERE run_id=?1 AND id=?2",
            [run, &operation.id],
            |r| r.get(0),
        )?;
        let invocation = &operation.initial;
        let spec = CommandSpec {
            request_id: request,
            run: run.into(),
            task: None,
            attempt: None,
            operation: Some(operation.id.clone()),
            program: invocation.program.clone(),
            args: invocation.args.clone(),
            script: invocation.script.clone(),
            cwd: if invocation.cwd.is_absolute() {
                invocation.cwd.clone()
            } else {
                workspace.checkout.join(&invocation.cwd)
            },
            environment_refs: invocation.environment_refs.clone(),
            resources: invocation.resources.clone(),
            deadline_ms: invocation.deadline_ms,
        };
        // Malformed/missing directories fail this declared invocation without
        // inventing setup commands, or stopping independent development.
        match commands.start(store, spec) {
            Ok(receipt) => {
                store.conn.execute(
                    "UPDATE operations SET state='running',command_id=?3 WHERE run_id=?1 AND id=?2",
                    params![run, operation.id, receipt["command_id"].as_str()],
                )?;
            }
            Err(_) => {
                store.conn.execute(
                    "UPDATE operations SET state='failed' WHERE run_id=?1 AND id=?2",
                    [run, &operation.id],
                )?;
            }
        }
        progressed = true;
    }
    Ok(progressed)
}
