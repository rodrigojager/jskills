use crate::controller::commands::{self, Action as ControlAction, Endpoint};
use crate::{
    read::projections::{self, Request, View},
    resources::ControllerGuard,
    storage::{Store, Workspace},
};
use anyhow::{Result, ensure};
use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Args)]
pub struct Operations {
    #[command(subcommand)]
    pub action: Action,
}
#[derive(Subcommand)]
pub enum Action {
    /// Validate and show exactly the authored initial invocations before execution.
    Preview { plan: PathBuf },
    /// Read existing operation outcomes without launching or repairing anything.
    Status {
        #[arg(long)]
        run: String,
    },
    /// Enter one charged corrective work stage for the declared responsible task.
    RepairBegin {
        #[arg(long)]
        run: String,
        #[arg(long)]
        operation: String,
        #[arg(long)]
        worker: String,
        #[arg(long)]
        request_id: String,
    },
    /// Designate a retired managed command as the matching original check.
    RepairFinish {
        #[arg(long)]
        report: PathBuf,
    },
    /// Record changed declared inputs; invalidate only matching checks and dependents.
    ///
    /// The revision must be new for every affected check. A worker's own repair
    /// stage rechecks an invalidated check; otherwise the operator requeues it with
    /// `operations rerun`. Works with or without a live controller of the run.
    InputsChanged {
        #[arg(long)]
        run: String,
        #[arg(long)]
        request_id: String,
        #[arg(long)]
        revision: String,
        #[arg(long, required = true)]
        input: Vec<String>,
        #[arg(long)]
        reason: String,
    },
    /// Operator only: run a failed or invalidated check's original invocation again.
    ///
    /// A failed check whose failure came from the environment charges the
    /// responsible task's shared infrastructure allowance, never a work retry. An
    /// invalidated check (its inputs changed under a new revision recorded with
    /// `operations inputs-changed`, for example after you fixed the tree) is
    /// rechecked at that revision and charges nothing. The invocation runs under a
    /// fresh command request on the next `jtasks run` (at once when this run's
    /// controller is live), launches no worker and keeps all history. Invalidated
    /// dependents are requeued with it and blocked dependents become pending.
    /// Refused for running, repairing or passed operations, while the controller
    /// holds one of its commands, inside a worker attempt, for an invalidated
    /// check while its repair task has a live attempt or behind an upstream check
    /// that is itself invalidated, failed or blocked (rerun that one).
    Rerun {
        #[arg(long)]
        run: String,
        #[arg(long)]
        operation: String,
        /// Why the failure was environmental; journaled with the rerun.
        #[arg(long)]
        reason: String,
        /// Replay this exact request safely if its receipt was lost.
        #[arg(long)]
        request_id: Option<String>,
    },
}
pub fn execute(workspace: &Workspace, command: Operations) -> Result<i32> {
    // The named run's own controller when it is live, otherwise the standalone `exec serve` one.
    let control = |run: &str, action| -> Result<i32> {
        let endpoint: Endpoint = commands::endpoint_for(&workspace.data, Some(run))?;
        println!("{}", commands::send(&endpoint, action)?);
        Ok(0)
    };
    match command.action {
        Action::Preview { plan } => {
            let plan = super::load_plan(&plan)?;
            println!(
                "{}",
                serde_json::json!({"completion":plan.completion,"operation_placement":plan.operation_placement,"operations":plan.operations})
            );
            Ok(0)
        }
        Action::Status { run } => {
            let snapshot =
                projections::read(workspace, &Request::new(View::Operations, Some(&run)))?;
            println!("{}", snapshot);
            Ok(if snapshot["verification_complete"] == true {
                0
            } else {
                3
            })
        }
        Action::RepairBegin {
            run,
            operation,
            worker,
            request_id,
        } => control(
            &run.clone(),
            ControlAction::RepairBegin {
                run,
                operation,
                worker,
                request_id,
            },
        ),
        Action::RepairFinish { report } => {
            let report: crate::domain::operation_lineage::Recheck =
                serde_json::from_slice(&std::fs::read(report)?)?;
            control(&report.run.clone(), ControlAction::RepairFinish { report })
        }
        Action::InputsChanged {
            run,
            request_id,
            revision,
            input,
            reason,
        } => {
            ensure!(
                workspace.database().is_file(),
                "no runtime database; import first"
            );
            // Without a live controller the writer lock is free: record it directly.
            match ControllerGuard::acquire(&workspace.git_dir) {
                Ok(guard) => {
                    let store = Store::open(workspace, &guard)?;
                    store.check_checkout(&run, &workspace.checkout)?;
                    store
                        .conn
                        .execute_batch(crate::controller::operation_repair::SCHEMA)?;
                    let receipt = crate::controller::operation_repair::invalidate(
                        &store,
                        &run,
                        &request_id,
                        &revision,
                        &input,
                        &reason,
                    )?;
                    println!("{receipt}");
                    Ok(0)
                }
                Err(_) => control(
                    &run.clone(),
                    ControlAction::InputsChanged {
                        run,
                        request_id,
                        revision,
                        inputs: input,
                        reason,
                    },
                ),
            }
        }
        Action::Rerun {
            run,
            operation,
            reason,
            request_id,
        } => {
            ensure!(
                std::env::var_os("JTASKS_ATTEMPT_ID").is_none_or(|value| value.is_empty()),
                "operations rerun is an operator command; it is refused inside a worker attempt"
            );
            ensure!(
                workspace.database().is_file(),
                "no runtime database; import first"
            );
            let request = request_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            match ControllerGuard::acquire(&workspace.git_dir) {
                Ok(guard) => {
                    let store = Store::open(workspace, &guard)?;
                    let receipt = crate::controller::operation_repair::rerun(
                        workspace, &store, &run, &operation, &reason, &request, false,
                    )?;
                    println!("{receipt}");
                    Ok(0)
                }
                Err(_) => control(
                    &run.clone(),
                    ControlAction::OperationRerun {
                        run,
                        operation,
                        reason,
                        request_id: request,
                    },
                ),
            }
        }
    }
}
