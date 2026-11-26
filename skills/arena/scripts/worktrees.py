"""Create git worktrees for parallel candidates and keep a register of them, so none is left behind.

Usage:
  python worktrees.py add    --run NAME --count N [--repo DIR] [--base REF] [--parent DIR] [--purpose TEXT]
  python worktrees.py list   [--repo DIR]
  python worktrees.py remove (--run NAME | --all) [--repo DIR] [--force]
  python worktrees.py audit  [--repo DIR]

Every worktree made by `add` is written to a register inside the repository's git folder
(<git-dir>/jskills-worktrees.tsv). `list` shows what exists and how much disk it uses, `remove` deletes
the worktree, its branch and its row, and `audit` reports worktrees git knows that the register does not,
and rows whose folder is gone. Python 3.10+, standard library only, git on PATH.
"""

import argparse
import csv
import os
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

FIELDS = ["created", "run", "path", "branch", "base", "purpose"]


def git(repo, *args, check=True):
    result = subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, encoding="utf-8")
    if check and result.returncode != 0:
        raise SystemExit(f"error: git {' '.join(args)}: {result.stderr.strip() or result.stdout.strip()}")
    return result


def same(a, b):
    return os.path.normcase(str(Path(a).resolve())) == os.path.normcase(str(Path(b).resolve()))


def register_path(repo):
    common = Path(git(repo, "rev-parse", "--git-common-dir").stdout.strip())
    return (common if common.is_absolute() else Path(repo) / common).resolve() / "jskills-worktrees.tsv"


def read_rows(repo):
    path = register_path(repo)
    if not path.is_file():
        return []
    with path.open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle, delimiter="\t"))


def write_rows(repo, rows):
    path = register_path(repo)
    with path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=FIELDS, delimiter="\t")
        writer.writeheader()
        writer.writerows(rows)


def default_parent(repo):
    top = Path(git(repo, "rev-parse", "--show-toplevel").stdout.strip())
    container = top.parent
    if (container / "_work" / "WORKSPACE.md").is_file():  # a jproject container: scratch output goes to its work folder
        return container / "_work" / "00-tmp" / "worktrees"
    return container / f"{top.name}.worktrees"


def megabytes(folder):
    total = 0
    for root, _, files in os.walk(folder):
        for name in files:
            try:
                total += os.path.getsize(os.path.join(root, name))
            except OSError:
                pass
    return total / (1024 * 1024)


def known_to_git(repo):
    paths, main = [], True
    for line in git(repo, "worktree", "list", "--porcelain").stdout.splitlines():
        if line.startswith("worktree "):
            if not main:
                paths.append(line[len("worktree "):])
            main = False
    return paths


def add(args):
    rows = read_rows(args.repo)
    if any(row["run"] == args.run for row in rows):
        raise SystemExit(f"error: run '{args.run}' is already registered; remove it first or pick another name")
    parent = (args.parent or default_parent(args.repo)).resolve()
    parent.mkdir(parents=True, exist_ok=True)
    base = git(args.repo, "rev-parse", args.base).stdout.strip()
    stamp = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    for number in range(1, args.count + 1):
        path, branch = parent / f"{args.run}-{number}", f"wt/{args.run}/{number}"
        git(args.repo, "worktree", "add", "-b", branch, str(path), base)
        rows.append({"created": stamp, "run": args.run, "path": str(path), "branch": branch, "base": base[:12], "purpose": args.purpose})
        write_rows(args.repo, rows)  # after each one, so that an interrupted run still leaves a register
        print(path)
    return 0


def listing(args):
    rows = read_rows(args.repo)
    if not rows:
        print("No registered worktrees.")
        return 0
    total = 0.0
    for row in rows:
        path = Path(row["path"])
        if not path.is_dir():
            state, size = "missing", 0.0
        else:
            dirty = git(path, "status", "--porcelain", check=False).stdout.strip()
            state, size = ("uncommitted changes" if dirty else "clean"), megabytes(path)
        total += size
        print(f"{row['run']}\t{row['branch']}\t{state}\t{size:.0f} MB\t{row['path']}\t{row['purpose']}")
    print(f"{len(rows)} worktrees, {total:.0f} MB")
    return 0


def remove(args):
    rows = read_rows(args.repo)
    chosen = [row for row in rows if args.all or row["run"] == args.run]
    if not chosen:
        print("Nothing to remove.")
        return 0
    kept, freed, refused = [row for row in rows if row not in chosen], 0.0, 0
    for row in chosen:
        path = Path(row["path"])
        if path.is_dir():
            if git(path, "status", "--porcelain", check=False).stdout.strip() and not args.force:
                print(f"kept: {path} has uncommitted changes; save them as a patch, or pass --force to discard them")
                kept.append(row)
                refused += 1
                continue
            freed += megabytes(path)
            git(args.repo, "worktree", "remove", "--force", str(path))
        git(args.repo, "worktree", "prune")
        if git(args.repo, "rev-parse", "--verify", "--quiet", f"refs/heads/{row['branch']}", check=False).returncode == 0:
            git(args.repo, "branch", "-D", row["branch"])
        print(f"removed: {row['path']} and branch {row['branch']}")
    write_rows(args.repo, kept)
    print(f"{len(chosen) - refused} removed, {refused} kept, {freed:.0f} MB freed")
    return 1 if refused else 0


def audit(args):
    rows, problems = read_rows(args.repo), []
    live = known_to_git(args.repo)
    for row in rows:
        if not Path(row["path"]).is_dir():
            problems.append(f"registered but its folder is gone: {row['path']} (run `remove --run {row['run']}` to clear the row and the branch)")
    for path in live:
        if not any(same(path, row["path"]) for row in rows):
            problems.append(f"known to git but not registered: {path} (not created by this tool; ask before removing it)")
    for problem in problems:
        print(f"problem: {problem}")
    print(f"{len(rows)} registered, {len(live)} known to git, {len(problems)} problems")
    return 1 if problems else 0


def main():
    parser = argparse.ArgumentParser(description="Create and clean up registered git worktrees.")
    commands = parser.add_subparsers(dest="command", required=True)
    for name, handler in (("add", add), ("list", listing), ("remove", remove), ("audit", audit)):
        command = commands.add_parser(name)
        command.add_argument("--repo", type=Path, default=Path.cwd())
        command.set_defaults(handler=handler)
        if name == "add":
            command.add_argument("--run", required=True, help="A short name for this set of worktrees.")
            command.add_argument("--count", type=int, required=True)
            command.add_argument("--base", default="HEAD")
            command.add_argument("--parent", type=Path, help="Folder that will hold the worktrees.")
            command.add_argument("--purpose", default="", help="Why they exist, shown by `list`.")
        if name == "remove":
            group = command.add_mutually_exclusive_group(required=True)
            group.add_argument("--run")
            group.add_argument("--all", action="store_true")
            command.add_argument("--force", action="store_true", help="Also discard uncommitted changes.")
    args = parser.parse_args()
    return args.handler(args)


if __name__ == "__main__":
    sys.exit(main())
