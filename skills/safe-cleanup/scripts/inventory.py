"""Read-only inventory of deletion candidates: every check that code can make, per item, with a verdict.

Usage:
  python -I inventory.py PATH [PATH ...] [--search-root DIR ...] [--protect DIR ...] [--out inventory.json]

Verdicts: BLOCK (must not be deleted as is), REVIEW (needs the user's eyes), CLEAR (no check found a reason to
keep it). CLEAR is not permission: the user still approves the final list. This script never deletes anything.

Folders the user declared untouchable are given with --protect (repeatable) or in the environment variable
SAFE_CLEANUP_PROTECT (separated like PATH). They and everything inside them are BLOCK.

Works on Windows, macOS and Linux. Python 3.8+, standard library only; uses git and ripgrep when installed.
"""
import argparse
import csv
import datetime
import json
import os
import shutil
import subprocess
import sys

HOME = os.path.expanduser("~")
AGENT_AND_KEY_FOLDERS = (".claude", ".codex", ".agents", ".config", ".ssh", ".gnupg")
WINDOWS_SYSTEM_VARIABLES = ("SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData")
POSIX_SYSTEM_FOLDERS = ("/bin", "/boot", "/etc", "/lib", "/sbin", "/usr", "/var", "/opt", "/System", "/Library", "/Applications")
SKIPPED_FOLDERS = {".git", "node_modules", "target", "__pycache__"}
SCAN_FILE_LIMIT = 30000
SCAN_BYTES_LIMIT = 2_000_000


def run(command, cwd=None, timeout=60):
    """(exit code, stdout, stderr). A command that cannot start reports exit code 99 and the reason as stderr."""
    try:
        result = subprocess.run(command, cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=timeout)
        return result.returncode, result.stdout.strip(), result.stderr.strip()
    except Exception as error:
        return 99, "", str(error)


def same(a, b):
    return os.path.normcase(os.path.normpath(a)) == os.path.normcase(os.path.normpath(b))


def inside(path, folder):
    folder = os.path.normcase(os.path.normpath(folder))
    return os.path.normcase(os.path.normpath(path)).startswith(folder.rstrip(os.sep) + os.sep)


def system_locations():
    places = [os.path.join(HOME, name) for name in AGENT_AND_KEY_FOLDERS]
    if os.name == "nt":
        places += [os.environ.get(name, "") for name in WINDOWS_SYSTEM_VARIABLES]
    else:
        places += list(POSIX_SYSTEM_FOLDERS)
    return [os.path.abspath(place) for place in places if place]


def declared_locations(flags):
    from_environment = os.environ.get("SAFE_CLEANUP_PROTECT", "").split(os.pathsep)
    return [os.path.abspath(place) for place in list(flags) + from_environment if place.strip()]


def link_info(path):
    try:
        if os.path.islink(path):
            return "symlink", os.readlink(path)
        if hasattr(os.path, "isjunction") and os.path.isjunction(path):
            return "junction", os.path.realpath(path)
    except OSError:
        pass
    return None, None


def size_of(path, limit=200000):
    total = count = 0
    if os.path.isfile(path):
        return os.path.getsize(path), 1, False
    for root, dirs, files in os.walk(path):
        dirs[:] = [d for d in dirs if not os.path.islink(os.path.join(root, d))]
        for name in files:
            try:
                total += os.path.getsize(os.path.join(root, name))
            except OSError:
                pass
            count += 1
            if count >= limit:
                return total, count, True
    return total, count, False


def newest(path, limit=200000):
    latest = os.path.getmtime(path)
    seen = 0
    if os.path.isdir(path):
        for root, dirs, files in os.walk(path):
            dirs[:] = [d for d in dirs if d != ".git" and not os.path.islink(os.path.join(root, d))]
            for name in files:
                try:
                    latest = max(latest, os.path.getmtime(os.path.join(root, name)))
                except OSError:
                    pass
                seen += 1
                if seen >= limit:
                    return latest
    return latest


def registered_worktree(top):
    """The row of the jskills worktree register (written by the arena skill) that names this worktree, with its main repository."""
    code, common, _ = run(["git", "-C", top, "rev-parse", "--git-common-dir"])
    if code != 0 or not common:
        return None, None
    common = os.path.normpath(common if os.path.isabs(common) else os.path.join(top, common))
    register = os.path.join(common, "jskills-worktrees.tsv")
    main_repository = os.path.dirname(common)
    if not os.path.isfile(register):
        return None, main_repository
    with open(register, encoding="utf-8", newline="") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            if row.get("path") and same(os.path.realpath(row["path"]), os.path.realpath(top)):
                return row, main_repository
    return None, main_repository


def git_checks(path, block, review, facts):
    folder = path if os.path.isdir(path) else os.path.dirname(path)
    code, top, error = run(["git", "-C", folder, "rev-parse", "--show-toplevel"])
    if code != 0:
        # A repository git refuses to read must not pass as "not a repository": its commits may exist nowhere else.
        if os.path.lexists(os.path.join(folder, ".git")) or "dubious ownership" in error:
            reason = error.splitlines()[0] if error else "git gave no reason"
            block.append(f"a git repository whose state could not be read ({reason}); make git able to read it and run the inventory again")
        return
    top = os.path.normpath(top)
    facts["git_repo"] = top
    if not same(top, path):
        _, tracked, _ = run(["git", "-C", top, "ls-files", "--", path])
        if tracked:
            review.append(f"tracked by git in {top} (deleting changes the repository)")
        return
    if os.path.isfile(os.path.join(top, ".git")):
        facts["git_worktree"] = True
        row, main_repository = registered_worktree(top)
        if row:
            facts["worktree_run"] = row.get("run", "")
            review.append(
                f"a registered git worktree of run '{row.get('run', '')}': remove it with "
                f"`python <arena skill>/scripts/worktrees.py remove --repo \"{main_repository}\" --run {row.get('run', '')}`, "
                "which also removes its branch and its row in the register"
            )
        else:
            review.append("a git worktree: remove it with `git worktree remove`, then `git worktree prune`, not by deleting the folder")
    _, status, _ = run(["git", "-C", top, "status", "--porcelain"])
    if status:
        block.append(f"uncommitted changes ({len(status.splitlines())} files)")
    _, remotes, _ = run(["git", "-C", top, "remote"])
    if not remotes:
        block.append("git repository without a remote: it may be the only copy")
    else:
        _, ahead, _ = run(["git", "-C", top, "log", "--branches", "--not", "--remotes", "--oneline"])
        if ahead:
            block.append(f"{len(ahead.splitlines())} commits not pushed to any remote")
    _, stash, _ = run(["git", "-C", top, "stash", "list"])
    if stash:
        block.append(f"{len(stash.splitlines())} stash entries")


def running_processes():
    """(pid, name, executable and command line) of every running process, or None when they cannot be listed."""
    if os.name == "nt":
        command = "Get-CimInstance Win32_Process | Select-Object ProcessId,Name,ExecutablePath,CommandLine | ConvertTo-Json -Compress"
        code, out, _ = run(["powershell", "-NoProfile", "-Command", command], timeout=120)
        if code != 0 or not out:
            return None
        try:
            listed = json.loads(out)
        except ValueError:
            return None
        return [
            (entry.get("ProcessId"), entry.get("Name") or "", ((entry.get("ExecutablePath") or "") + " " + (entry.get("CommandLine") or "")).replace("/", "\\"))
            for entry in (listed if isinstance(listed, list) else [listed])
        ]
    code, out, _ = run(["ps", "-A", "-ww", "-o", "pid=", "-o", "args="], timeout=60)
    if code != 0 or not out:
        return None
    processes = []
    for line in out.splitlines():
        pid, _, text = line.strip().partition(" ")
        if pid.isdigit():
            processes.append((int(pid), os.path.basename(text.split(" ")[0]), text))
    return processes


def working_directories():
    """pid -> working directory, where the system exposes it (Linux)."""
    found = {}
    if not os.path.isdir("/proc"):
        return found
    for entry in os.listdir("/proc"):
        if entry.isdigit():
            try:
                found[int(entry)] = os.readlink(f"/proc/{entry}/cwd")
            except OSError:
                pass
    return found


def processes_using(paths):
    """Map each path to the running processes whose executable, command line or working directory is in it."""
    hits = {path: [] for path in paths}
    processes = running_processes()
    if processes is None:
        return hits, False
    own = {os.getpid(), os.getppid()}
    folders = working_directories()
    for pid, name, text in processes:
        if pid in own or "inventory.py" in text:
            continue
        for path in paths:
            if os.path.normcase(os.path.normpath(path)) in os.path.normcase(text):
                hits[path].append(f"{name} (pid {pid})")
            elif pid in folders and (same(folders[pid], path) or inside(folders[pid], path)):
                hits[path].append(f"{name} (pid {pid}, working directory)")
    return hits, True


def scan_for(needles, roots, item):
    """Search without ripgrep: the files under the roots that contain one of the needles. (found, searched everything)."""
    wanted = [needle.lower().encode("utf-8") for needle in needles]
    found, seen = [], 0
    for root in roots:
        for folder, dirs, files in os.walk(root):
            dirs[:] = [d for d in dirs if d not in SKIPPED_FOLDERS and not os.path.islink(os.path.join(folder, d))]
            for name in files:
                file = os.path.join(folder, name)
                if name.endswith(".jsonl") or same(file, item) or inside(file, item):
                    continue
                seen += 1
                if seen > SCAN_FILE_LIMIT:
                    return sorted(set(found)), False
                try:
                    if os.path.getsize(file) > SCAN_BYTES_LIMIT:
                        continue
                    with open(file, "rb") as handle:
                        data = handle.read().lower()
                except OSError:
                    continue
                if any(needle in data for needle in wanted):
                    found.append(file)
    return sorted(set(found)), True


def references(path, roots):
    """Files under the search roots that mention the item's full path. (found, searched everything)."""
    if not roots:
        return [], True
    norm = os.path.normpath(path)
    needles = {norm, norm.replace("\\", "/"), norm.replace("\\", "\\\\")}
    if not shutil.which("rg"):
        found, complete = scan_for(needles, roots, norm)
        return found[:20], complete
    found = []
    case = ["-i"] if os.name == "nt" else []
    for needle in needles:
        code, out, _ = run(["rg", "-l", "-F", *case, "--max-count", "1", "-g", "!*.jsonl", "-g", "!node_modules", "--", needle] + roots, timeout=300)
        if code == 0 and out:
            found += [line for line in out.splitlines() if not same(line, norm) and not inside(line, norm)]
    return sorted(set(found))[:20], True


def main():
    parser = argparse.ArgumentParser(description="Read-only inventory of deletion candidates, with a verdict per item.")
    parser.add_argument("paths", nargs="+")
    parser.add_argument("--search-root", action="append", default=[], help="where to look for references to the items (repeatable)")
    parser.add_argument("--protect", action="append", default=[], help="a folder that must never be deleted, nor anything inside it (repeatable)")
    parser.add_argument("--out", help="write the inventory as JSON (the input of recycle.py)")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")

    items = [os.path.abspath(path) for path in args.paths]
    system, declared = system_locations(), declared_locations(args.protect)
    processes, processes_listed = processes_using(items)
    report = []
    for path in items:
        block, review, facts = [], [], {"path": path}
        if not os.path.lexists(path):
            report.append({**facts, "verdict": "BLOCK", "reasons": ["does not exist"]})
            continue
        kind, target = link_info(path)
        if kind:
            facts.update(link=kind, target=target)
            review.append(f"{kind} to {target}: only the link is removed, never the target")
        if os.path.dirname(path) == path:
            block.append("a drive or filesystem root")
        if same(path, HOME):
            block.append("the user's home folder")
        for place in declared:
            if same(path, place) or inside(path, place):
                block.append(f"declared protected: {place}")
        for place in system:
            if same(path, place):
                block.append(f"protected location itself: {place}")
            elif inside(path, place):
                review.append(f"inside agent or system configuration: {place}")
        if not kind:
            size, count, partial = size_of(path)
            facts.update(bytes=size, files=count, counted_partially=partial)
            facts["newest_change"] = datetime.datetime.fromtimestamp(newest(path)).isoformat(timespec="minutes")
            if (datetime.datetime.now() - datetime.datetime.fromisoformat(facts["newest_change"])).days < 1:
                review.append("changed in the last 24 hours: something may be using it")
            git_checks(path, block, review, facts)
        facts["mtime"] = os.lstat(path).st_mtime  # the item itself, not a link's target (recycle.py compares this)
        if processes[path]:
            block.append("in use by: " + ", ".join(processes[path][:5]))
        elif not processes_listed:
            review.append("could not check running processes")
        found, complete = references(path, args.search_root)
        if found:
            review.append(f"referenced by {len(found)} file(s): " + "; ".join(found[:5]))
            facts["referenced_by"] = found
        if not complete:
            review.append(f"the search for references stopped after {SCAN_FILE_LIMIT} files (install ripgrep for a full search)")
        verdict = "BLOCK" if block else "REVIEW" if review else "CLEAR"
        report.append({**facts, "verdict": verdict, "reasons": block + review})

    for entry in report:
        megabytes = f"{entry.get('bytes', 0) / 1e6:,.1f} MB" if "bytes" in entry else ""
        print(f"[{entry['verdict']:6}] {entry['path']}  {megabytes}  {entry.get('newest_change', '')}")
        for reason in entry["reasons"]:
            print(f"           - {reason}")
    if args.out:
        with open(args.out, "w", encoding="utf-8") as handle:
            json.dump({"created": datetime.datetime.now().isoformat(timespec="seconds"), "items": report}, handle, indent=2)
        print(f"\ninventory: {args.out}")


if __name__ == "__main__":
    main()
