# Starting and supervising a run

For the agent the user asks to start a run and keep it going. A worker inside an attempt does not need this file.

## Before the first `run`

- Use one `jtasks` executable for everything, by its full path when it is not the one on PATH. The controller gives its own path to every worker as `JTASKS_BIN`, so workers call the same version. Never change PATH for this: other runs on the machine may use another version.
- `validate` and `operations preview` the intent with that executable, then `import <plan.json> --run <id>`.
- `profiles show <alias> --resolved` shows the values an alias resolves to. It does not show the native command line. When an argument must reach the harness in an exact position, check the first attempt: the worker's process is a child of the controller, and its command line is the proof.

## Where the controller lives

- `run --run <id>` is a foreground process that must outlive any single tool call of yours. Start it as its own process, detached from your shell, with its output sent to files in the workspace's scratch folder (in a jproject container, `_work/00-tmp/`), and keep its process identifier.
- Do not poll it. Wait for that process to exit, with a long fallback.
- Never stop or signal a `jtasks` process you did not start.

## When the controller exits

Exit code 3 means unfinished or intervention. Before it exits, `run` writes to stderr why nothing more can start by itself: each required check that has not passed with its state and the command you can use, and the unfinished tasks.

A required check that fails because of the work after its repair task completed does not stop the run by itself: the controller starts a repair attempt of that task (one work retry of its shared allowance, `recovery.work_retries`, 2 by default), whose ticket names the failed check, its command and its output, and runs the check again when that attempt completes. `decisions list` shows each such decision with `"actor":"controller"`, and `operations status` lists them under the check's `repair.automatic`. The run stops for you only when that allowance is spent (stderr says so) or when the plan set `"recovery": {"repair_failed_checks": false}` on that task.

1. `status --run <id>`: the counts by state. For each task that is `blocked`, `failed` or `retry_exhausted`, read the `outcome` and the `summary` of its last attempt.
2. `decisions list --run <id>`: the records of those tasks, and every record whose deviation is not "none" since the last time you looked. A deliverable dropped in a deviation is yours to notice: the controller does not flag it. Both commands return one page of at most 100 records; a larger run also keeps `runs/<id>/decisions.md` in its data folder.
3. Decide what the stop needs:
   - **The plan was wrong or unclear.** Correct the plan file, compose again so that the read files change (the stored tickets point to them by path), and `retry --run <id> --reason "<what changed and what to do>" <task>`. The next attempt reads the reason as the operator's note.
   - **Something only the user can decide.** Ask the user. Do not answer in their name.
   - **A fault of the environment.** Fix it, then `retry` with what was fixed.
   - **A declared operation (check) failed because of the environment**, not the work: `operations status --run <id>` shows it `failed` and its dependents `blocked`, and its output shows timeouts from a saturated machine, a lost network or a similar cause; nothing in the work needs repairing. `operations rerun --run <id> --operation <op> --reason "<what was wrong and why it is gone>"` requeues the original invocation and its blocked dependents. It charges one infrastructure retry of the responsible task's shared allowance, never a work retry, and launches no worker. Rerun only the failed operation, never a blocked dependent. When the work itself is wrong, use the worker's `operations repair-begin` instead, which spends a work retry.
   - **A required check failed because of the work, its repair task is complete, and the controller started no repair attempt** (stderr says the work allowance is spent, or that the task's `repair_failed_checks` is false): nothing starts a worker for it, and `retry` refuses a completed task. Fix the tree yourself (or ask the user), then record the change: `operations inputs-changed --run <id> --request-id <new id> --revision <new revision> --input <changed path> --reason "<the fix>"`. The revision must be new; the receipt lists the invalidated checks and their dependents. Then `operations rerun --run <id> --operation <first invalidated check> --reason "<the fix>"`: the controller runs the original invocation at the new revision with no worker and no allowance spent, and requeues the invalidated checks that depend on it. Rerunning a check behind another invalidated one is refused and names the one to rerun. Both commands work with or without a live controller.
   - **The controller's repair attempt of the task did not complete** (the task is `retry_exhausted`, `blocked` or `failed`, and stderr says a repair attempt was started): read its last attempt, then `retry --run <id> --reason "<what changed>" <task>`; the next attempt still receives the failed checks, and they run again when it completes. Or fix the tree yourself as above: `operations rerun` takes the check over from the controller.
4. `run --run <id>` again, detached as before. A stopped controller is continued only by an explicit `run`.

Tell the user what stopped the run and what you decided, each time.

## A task that keeps starting new attempts

With an observer, the controller reviews an attempt at 1.5 times the task's `estimate_seconds`. That review stops the attempt and the commands it started (their recorded reason is "execution review requested stop"), the attempt ends as failed with "native final lacks a successful exact-thread terminal turn", and a recovery attempt starts from the checkout. Edits stay; a verification that was running does not.

- A gate or a review task whose full verification takes longer than what is left of that window never finishes: each attempt starts the verification again. Read `status` for a task with several failed attempts of the same length, and `read commands` for the stopped ones.
- The estimate of a task that is already in the run cannot be changed. What you can change is what the next attempt reads: put the rule in the plan (start the full verification once, first; recheck a fix with focused tests), compose again, and the read files change in place.
- When one verification cannot fit in the window at all, the task cannot finish in this run. Do not let it repeat: stop your own controller and tell the user what the verification takes and what the window is.
- The verification slows down with the machine: the same suite that takes minutes on an idle machine can take an hour while other runs share it. Look at the load before blaming the task.

## Changing the graph of a running run

- `graph revise --run <id> --add-tasks <composed intent> --depends <task>=<ids> --reason "<why>" --dry-run --output <file>`; read the proposal; then the same command without `--dry-run`. It needs a live controller.
- Only a pending task can have its dependencies replaced. When the task you wanted to hold has already started, make the new task depend on it, and make the tasks that follow it wait for the new one.
- A new task maps only to requirement IDs the run does not have yet.
- A revision that adds a task invalidates the run's prerequisite operation, and the controller queues it again. In the two revisions observed this happened also when the new task was not one of its consumers. Expect the prerequisite to repeat (a reinstall, for an install step), and prefer a moment when a repeat is harmless.
