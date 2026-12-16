"""Copy the jskills collection into one supported agent's skills directory."""

import argparse
import os
from pathlib import Path
import shutil

ROOT = Path(__file__).resolve().parents[1]
HOME = Path.home()
SKILLS = (
    "council",
    "decision-brief",
    "existing-solutions-scout",
    "fix-tool",
    "grill-with-docs",
    "plan-to-html",
    "safe-cleanup",
    "ship-release",
    "to-plan",
)
TASK_SKILLS = ("estimate-jtasks", "jtasks", "to-jtasks")
JMODE = (
    "adr-update", "architect-it", "arena", "benchmark-checklist", "blast-radius", "break-it", "bro", "bugfix",
    "register-changelog", "code-standards", "codebase-design", "correct", "formal-verification", "improve-by-reference", "improve-by-metric", "how",
    "improve-codebase-architecture", "jmode", "pre-merge-review", "pr-preflight", "prototype", "research", "resume-note", "learn-from-session",
    "sharpen", "improve-by-critics", "teach", "strict-code-audit", "why",
)
# Each optional key and the skill folders it installs.
OPTIONAL_SKILLS = {
    "excaliflow": ("excaliflow",),
    "jdeslop": ("jdeslop",),
    "jjuicer": ("juice-it-up",),
    "jmode": JMODE,
}
IGNORED = shutil.ignore_patterns(
    ".git", ".vendor", "__pycache__", "*.pyc", ".test-output", "node_modules",
    ".juice-it-up", "target", ".build",
)
# Paths inside a skill that are not installed: its tests and the files of an earlier implementation.
# The same list as installer/build.rs, so that both installers install the same files.
NOT_INSTALLED = {
    "jdeslop": ("scripts", "review/scripts", "review/tests", "cli/src/windows.rs"),
    "juice-it-up": ("scripts/jiu.mjs", "scripts/jiu.test.mjs"),
}


def ignore_for(skill: Path):
    skipped = NOT_INSTALLED.get(skill.name, ())

    def ignore(directory, names):
        relative = Path(directory).relative_to(skill)
        ignored = set(IGNORED(directory, names))
        ignored.update(name for name in names if (relative / name).as_posix() in skipped)
        return ignored

    return ignore


def agent_directory(agent: str) -> Path:
    defaults = {
        "claude": Path(os.environ.get("CLAUDE_CONFIG_DIR") or HOME / ".claude"),
        "codex": Path(os.environ.get("CODEX_HOME") or HOME / ".codex"),
        "opencode": Path(os.environ.get("XDG_CONFIG_HOME") or HOME / ".config") / "opencode",
    }
    return defaults[agent] / "skills"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("agent", choices=("claude", "codex", "opencode"))
    parser.add_argument(
        "--optional", nargs="+", action="extend", choices=OPTIONAL_SKILLS,
        help="Install only the named optional skills. Omit this option for the standard collection.",
    )
    parser.add_argument("--destination", type=Path, help="Override the agent's skills directory.")
    parser.add_argument("--dry-run", action="store_true", help="List the destinations without writing.")
    args = parser.parse_args()
    destination = (args.destination or agent_directory(args.agent)).expanduser().resolve()
    if args.optional:
        sources = [ROOT / "skills" / skill for name in dict.fromkeys(args.optional) for skill in OPTIONAL_SKILLS[name]]
    else:
        sources = [ROOT / "skills" / name for name in SKILLS]
        sources.append(ROOT / "tools" / "jproject" / "skills" / "jproject")
        sources.extend(ROOT / "tools" / "jtasks" / "skills" / args.agent / name for name in TASK_SKILLS)

    if destination.exists() and not destination.is_dir():
        parser.error(f"The destination is not a directory: {destination}")
    for source in sources:
        if not (source / "SKILL.md").is_file():
            parser.error(f"The source skill is missing: {source}")
    conflicts = [destination / source.name for source in sources if os.path.lexists(destination / source.name)]
    if conflicts and not args.dry_run:
        parser.error("Choose another skills directory. These entries already exist:\n" + "\n".join(map(str, conflicts)))

    for source in sorted(sources):
        target = destination / source.name
        if args.dry_run:
            state = "already exists" if target in conflicts else "ready"
            print(f"{target} ({state})")
        else:
            shutil.copytree(source, target, ignore=ignore_for(source))
            print(f"Installed {target}")


if __name__ == "__main__":
    main()
