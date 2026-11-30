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
    /// Operator only: requeue a failed check whose failure came from the environment.
    ///
    /// The original invocation runs again under a fresh command request on the next
    /// `jtasks run` (at once when this run's controller is live). It charges the
    /// responsible task's shared infrastructure allowance, never a work retry, and
    /// keeps the failed command and all history. Blocked dependents become pending
    /// as a consequence. Refused for running, repairing or passed operations, while
    /// the controller holds one of its commands, and inside a worker attempt.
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
        } => control(
            &run.clone(),
            ControlAction::InputsChanged {
                run,
                request_id,
                revision,
                inputs: input,
                reason,
            },
        ),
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
