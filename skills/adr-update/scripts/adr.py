"""List and lint a folder of ADRs kept as current intent.

Usage:
  python adr.py index <adr-dir> [--json]
  python adr.py lint  <adr-dir> [--refs FILE ...] [--strict]
  python adr.py next  <adr-dir>

Python 3.10+, standard library only. `lint` exits 1 on errors (and on warnings with --strict).
"""

import argparse
import json
import re
import sys
from pathlib import Path

FILE_NAME = re.compile(r"^(\d{4})-[a-z0-9]+(?:-[a-z0-9]+)*\.md$")
HEADING = re.compile(r"^# ADR-(\d{4}): (.+)$")
STATUS = re.compile(r"^Status:\s*(.+?)\s*$", re.IGNORECASE)
COVERS = re.compile(r"^Covers:\s*(.+?)\s*$", re.IGNORECASE)
REFERENCE = re.compile(r"\bADR-(\d{4})\b")
STATUSES = ("proposed", "accepted")
NOT_ADRS = ("AGENTS.md", "README.md")
SECTIONS = ("## Decision", "## Why")

# Wording that tells the history of a decision instead of the decision.
HISTORY = [
    r"previously", r"formerly", r"originally", r"initially", r"at first", r"no longer", r"any ?more",
    r"used to", r"supersed\w+", r"deprecat\w+", r"replaced (?:by|with)", r"migrat\w+ (?:from|away)",
    r"switch\w* (?:from|to|away)", r"mov\w+ away from", r"changed? (?:from|to)", r"in the past",
    r"back then", r"since then", r"rolled back", r"reverted",
]
# Wording that often tells history; a person or an agent must read the line.
SUSPECT = [
    r"now", r"old", r"new", r"legacy", r"we tried", r"turned out", r"learned", r"realized",
    r"discovered", r"decided to (?:stop|drop|abandon)", r"(?:19|20)\d{2}",
]
HISTORY_RE = re.compile(r"\b(?:" + "|".join(HISTORY) + r")\b", re.IGNORECASE)
SUSPECT_RE = re.compile(r"\b(?:" + "|".join(SUSPECT) + r")\b", re.IGNORECASE)


def read(path):
    return path.read_text(encoding="utf-8-sig").replace("\r\n", "\n").split("\n")


def prose(lines):
    """Yield (line number, text) outside fenced code blocks and inline code."""
    fenced = False
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, re.sub(r"`[^`]*`", "", line)


def load(directory):
    records = []
    for path in sorted(directory.glob("*.md")):
        if path.name in NOT_ADRS:
            continue
        lines = read(path)
        heading = next((line for line in lines if line.startswith("# ")), "")
        match = HEADING.match(heading)
        named = FILE_NAME.match(path.name)
        status = next((m.group(1) for line in lines if (m := STATUS.match(line))), "")
        covers = next((m.group(1) for line in lines if (m := COVERS.match(line))), "")
        records.append({
            "file": path.name,
            "path": path,
            "lines": lines,
            "number": named.group(1) if named else "",
            "heading": heading,
            "heading_number": match.group(1) if match else "",
            "title": match.group(2) if match else heading.lstrip("# ").strip(),
            "status": status,
            "covers": covers,
        })
    return records


def index(records, as_json):
    rows = [{key: record[key] for key in ("number", "status", "title", "covers", "file")} for record in records]
    if as_json:
        print(json.dumps(rows, indent=2))
        return 0
    if not rows:
        print("No ADRs.")
        return 0
    for row in rows:
        number = f"ADR-{row['number']}" if row["number"] else row["file"]
        print(f"{number} | {row['status'] or '-'} | {row['title'] or '-'} | covers: {row['covers'] or '-'}")
    return 0


def lint(records, refs, strict):
    errors, warnings = [], []
    numbers = {}
    for record in records:
        name = record["file"]
        if not record["number"]:
            errors.append(f"{name}: file name is not NNNN-short-title.md; only ADRs belong in this folder")
            continue
        if record["number"] in numbers:
            errors.append(f"{name}: number {record['number']} is also used by {numbers[record['number']]}")
        else:
            numbers[record["number"]] = name
        if not record["heading_number"]:
            errors.append(f"{name}: the first heading is not '# ADR-NNNN: <title>'")
        elif record["number"] and record["heading_number"] != record["number"]:
            errors.append(f"{name}: the heading says ADR-{record['heading_number']}")
        status = record["status"].lower()
        if not status:
            errors.append(f"{name}: no 'Status:' line (proposed or accepted)")
        elif status not in STATUSES:
            errors.append(
                f"{name}: status '{record['status']}' is not allowed; fold the decision into the ADR "
                "that covers its subject, under Decided against"
            )
        if not record["covers"]:
            errors.append(f"{name}: no 'Covers:' line saying what the decision governs")
        for section in SECTIONS:
            if section not in record["lines"]:
                errors.append(f"{name}: no '{section}' section")
        for number, text in prose(record["lines"]):
            if STATUS.match(text):
                continue
            for match in HISTORY_RE.finditer(text):
                errors.append(f"{name}:{number}: history wording '{match.group(0)}'; state the current decision")
            for match in SUSPECT_RE.finditer(text):
                warnings.append(f"{name}:{number}: '{match.group(0)}' may tell history; read the line")
    sources = [(record["file"], record["lines"]) for record in records]
    for path in refs:
        if path.is_file():
            sources.append((path.name, read(path)))
        else:
            errors.append(f"{path}: file not found")
    for name, lines in sources:
        for number, text in enumerate(lines, 1):
            for match in REFERENCE.finditer(text):
                if match.group(1) not in numbers and not HEADING.match(text):
                    errors.append(f"{name}:{number}: ADR-{match.group(1)} does not exist")
    for line in errors:
        print(f"error: {line}")
    for line in warnings:
        print(f"warning: {line}")
    print(f"{len(records)} ADRs, {len(errors)} errors, {len(warnings)} warnings")
    return 1 if errors or (strict and warnings) else 0


def next_number(records):
    used = [int(record["number"]) for record in records if record["number"]]
    print(f"{max(used, default=0) + 1:04d}")
    return 0


def main():
    parser = argparse.ArgumentParser(description="List and lint ADRs kept as current intent.")
    commands = parser.add_subparsers(dest="command", required=True)
    listing = commands.add_parser("index", help="One line per ADR: number, status, title, what it covers.")
    listing.add_argument("directory", type=Path)
    listing.add_argument("--json", action="store_true")
    checking = commands.add_parser("lint", help="Check format, history wording, statuses and references.")
    checking.add_argument("directory", type=Path)
    checking.add_argument("--refs", type=Path, nargs="+", default=[], help="Files whose ADR-NNNN mentions must exist.")
    checking.add_argument("--strict", action="store_true", help="Exit 1 on warnings too.")
    following = commands.add_parser("next", help="Print the next free ADR number.")
    following.add_argument("directory", type=Path)
    args = parser.parse_args()
    if not args.directory.is_dir():
        if args.command == "next":
            print("0001")
            return 0
        if args.command == "index":
            print("No ADRs." if not args.json else "[]")
            return 0
        print(f"error: {args.directory} is not a directory")
        return 1
    records = load(args.directory)
    if args.command == "index":
        return index(records, args.json)
    if args.command == "lint":
        return lint(records, args.refs, args.strict)
    return next_number(records)


if __name__ == "__main__":
    sys.exit(main())
