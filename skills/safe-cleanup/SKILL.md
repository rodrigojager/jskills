---
name: safe-cleanup
description: Delete files, folders, worktrees, caches or old versions safely, with checks made by code on each item and the user's approval of the exact final list, sending items to the system trash (Recycle Bin on Windows, Trash on macOS and Linux) so that every removal can be undone. Use whenever anything is to be deleted or disk space freed, including leftovers an agent generated; never delete without it.
---

# Safe cleanup

Deleting is the one action that cannot be taken back by asking again. A wrong deletion costs data and days of recovery. These rules have no exceptions, not even inside an automatic run.

## Hard rules

1. **Never delete anything that has not been checked item by item.** A pattern, a glob or "everything older than X" is a way to build the candidate list, never a permission to delete it.
2. **The user approves the exact final list**: full paths, one per line, with the verdict of each. Approval of an idea ("clean the old worktrees") is not approval of a list. Nobody can give this approval in the user's name: in an automatic run (a jtasks run, a goal run), delete nothing, and put the candidates with their verdicts in the resume note.
3. **Only items this conversation can account for.** Do not delete what another agent, another project or the user may be using. Outside the current project folder, ask even for items that look like yours.
4. **Recoverable first.** Use `scripts/recycle.py`, which sends items to the system trash and refuses what the trash cannot hold. Permanent deletion only when the user asks for it explicitly for that list (for example, a cache too large for the Recycle Bin), and then with the command they approve.
5. **Links are removed as links.** A symlink or a junction is unlinked, never deleted recursively: that would empty its target. `scripts/recycle.py` does this.
6. **During data recovery, write nothing to the affected disk**, not even temporary files.
7. If anything is unclear, the item is not deleted. Stop and ask.

## Steps

1. **Collect candidates** with read-only commands (a listing, `git worktree list`, `git branch --merged`, sizes). Never `rm`, `del`, `Remove-Item` or `git clean` at this stage.
2. **Run the inventory** on every candidate, with search roots where references could live (the project, the user's tool folders):

   ```text
   python -I <skill>/scripts/inventory.py PATH [PATH ...] --search-root DIR [--search-root DIR] [--protect DIR] --out <tmp>/inventory.json
   ```

   For each item it checks: existence; link and target; protected locations; size, file count, newest change; git (uncommitted changes, unpushed commits, stashes, no remote, a state git cannot read, worktree, tracked files); running processes that use it; files that mention its path. Verdicts: `BLOCK` (must not be deleted as is), `REVIEW` (the user must look), `CLEAR` (no check found a reason to keep it, which is still not a permission).

   Pass `--protect DIR` for every folder the user's instructions name as never to be changed. The environment variable `SAFE_CLEANUP_PROTECT` (folders separated like `PATH`) does the same for every run on the machine. Such a folder and everything inside it are `BLOCK`.
3. **Resolve what code cannot judge**: is it the only copy of something (a shared asset, a reference image, a source)? Does a remote the repository names still exist? Is it in another project's plan? Were the user's items named as protected? Add your findings per item.
4. **Present the list** (in the `decision-brief` form when that skill is installed): what each item is, its verdict and reasons, size, and the consequence of deleting it. `BLOCK` items are listed apart, with what would make them deletable (push, commit, stop the process). Total space to be freed.
5. **Delete only what the user approved, by exact path**:

   ```text
   python -I <skill>/scripts/recycle.py --inventory <tmp>/inventory.json --approve PATH [PATH ...] --dry-run   # preview
   python -I <skill>/scripts/recycle.py --inventory <tmp>/inventory.json --approve PATH [PATH ...]
   ```

   It refuses items not in the inventory, not approved, with verdict `BLOCK`, or changed since the inventory (run the inventory again for those), and items the system trash cannot take.
6. **Report**: `removed: N items, X GB; refused: M (reasons)`. Delete the inventory file afterwards.

## Git worktrees

A worktree is never removed by deleting its folder, and only after the inventory showed no uncommitted or unpushed work in it.

- **A registered worktree** (made by `arena` or `break-it`; the inventory says so and prints the command): `python <arena skill>/scripts/worktrees.py remove --repo <repo> --run <run>`. It removes the worktree, its branch and its row in the register. Finish with that script's `audit`, which must report no problem.
- **Any other worktree**: `git worktree remove <path>`, then `git worktree prune`.
