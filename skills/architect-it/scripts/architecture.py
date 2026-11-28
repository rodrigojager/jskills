#!/usr/bin/env python3
"""Lint a PLAN-architecture.md written by architect-it. Reads only; changes nothing.

Usage:
  python architecture.py lint <PLAN-architecture.md> [--repo <checkout>]

Checks:
  table        the Slices table exists, its IDs are unique, every row has a section with that exact
               heading and every slice section has a row
  fields       every slice section has all its fields, none empty
  depends      every dependency names a slice of the table, and there is no cycle
  seams        the Shared seams section exists (a table, or a line that starts with "None")
  wires-in     every file under Wires in is a row of Shared seams, created by this slice or by one it
               depends on, and this slice is listed among the ones that add to it
  stub-name    when a seam row names its stubs (file names in backticks under Created by), each slice that
               adds to it owns one of those files
  shared-path  a path two slices write is a row of Shared seams, or one of the two depends on the other
  needs        every need names its provider (the Shared shape or a slice this one depends on), and the
               symbol it asks for appears in that provider's text
  check        a test file the Check names is among the slice's Files
  name         a file name does not look like a versioned copy (_v2, _final, _old, _copy)
  reuses       with --repo: a path under Reuses exists in the checkout

A warning marks a Check that runs a whole-project command: only a slice that runs alone may.
Exit code 1 when an error is found. Needs Python 3.10+ and nothing else.
"""
import argparse
import re
import sys
from pathlib import Path

FIELDS = ("Delivers", "Shape", "Files", "Wires in", "Reuses", "Needs", "Must not change", "Decided here",
          "Check", "Size")
SEAM_COLUMNS = ("Seam", "What a slice adds", "Created by", "Added to by", "Kept in order by")
NOTHING = re.compile(r"^(nothing|none)\b", re.I)
BACKTICK = re.compile(r"`([^`]+)`")
EXTENSION = re.compile(r"\.[A-Za-z0-9]{1,6}$")
COPY_NAME = re.compile(r"[_-](v\d+|final|old|copy|bak|new)$", re.I)
EVERY = re.compile(r"\b(every|any|all)\b", re.I)
WHOLE_PROJECT = re.compile(
    r"cargo\s+(test|clippy|build|check)\b[^`\n]*--workspace|\bnpm\s+run\s+verify\b|\bnpm\s+test\b(?!\s+--)|"
    r"\bpnpm\s+(-r|--recursive)\b|\btsc\s+(-b|--build)\b", re.I)
RUNS_ALONE = re.compile(r"runs alone|nothing else (runs|is running)", re.I)


class Problems:
    def __init__(self):
        self.errors, self.warnings = [], []

    def error(self, rule, where, message):
        self.errors.append(f"error[{rule}] {where}: {message}")

    def warning(self, rule, where, message):
        self.warnings.append(f"warning[{rule}] {where}: {message}")


def cells(line):
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def is_separator(line):
    return bool(re.fullmatch(r"\s*\|?[\s:|-]+\|?\s*", line)) and "-" in line


def path_like(token):
    """A backticked token that names a file or a folder, not a symbol or a command."""
    if " " in token or token.startswith(("-", "http://", "https://", "/api", "<")):
        return False
    return "/" in token or bool(EXTENSION.search(token))


def normal(path):
    return path.replace("\\", "/").strip().rstrip("/")


GROUP = re.compile(r"`([^`\s]+/)`\s*\(((?:[^()`]*`[^`]+`)+[^()`]*)\)")


def paths_in(text):
    """The paths a text names in backticks. "`src/web/` (`mod.rs`, `driver.rs`)" names the two files in
    that folder, not two files called mod.rs and driver.rs."""
    found = []

    def expand(match):
        folder = normal(match.group(1))
        names = [token for token in BACKTICK.findall(match.group(2)) if path_like(token)]
        found.extend(f"{folder}/{normal(name)}" if "/" not in name else normal(name) for name in names)
        if not names:
            found.append(folder)
        return " "

    rest = GROUP.sub(expand, text)
    return found + [normal(token) for token in BACKTICK.findall(rest) if path_like(token)]


def covers(owner, path):
    """True when `path` is `owner` or lies under the folder `owner`."""
    return path == owner or path.startswith(owner + "/")


class Document:
    def __init__(self, text):
        self.lines = text.replace("\r\n", "\n").split("\n")
        self.sections = {}  # heading text -> (first body line, end line), for level-2 headings
        self.order = []
        fenced, current = False, None
        for index, line in enumerate(self.lines):
            if line.lstrip().startswith("```"):
                fenced = not fenced
            match = None if fenced else re.match(r"## +(.+?)\s*$", line)
            if match:
                if current is not None:
                    self.sections[current] = (self.sections[current][0], index)
                current = match.group(1)
                self.sections[current] = (index + 1, len(self.lines))
                self.order.append(current)

    def body(self, heading):
        start, end = self.sections[heading]
        return self.lines[start:end]

    def table(self, heading):
        """The first Markdown table of a section: (header cells, rows as dicts). None when there is none."""
        body = self.body(heading)
        for index, line in enumerate(body[:-1]):
            if line.lstrip().startswith("|") and is_separator(body[index + 1]):
                header = cells(line)
                rows = []
                for row in body[index + 2:]:
                    if not row.lstrip().startswith("|"):
                        break
                    values = cells(row)
                    rows.append({name: (values[i] if i < len(values) else "") for i, name in enumerate(header)})
                return header, rows
        return None

    def fields(self, heading):
        """The `- Name: value` items of a slice section. A value runs until the next field."""
        found, name = {}, None
        for line in self.body(heading):
            match = re.match(r"- +(%s): ?(.*)$" % "|".join(re.escape(f) for f in FIELDS), line)
            if match:
                name = match.group(1)
                found[name] = match.group(2)
            elif name is not None and line.strip() and not line.startswith("- "):
                found[name] += "\n" + line
            elif line.startswith("- "):
                name = None
        return {key: value.strip() for key, value in found.items()}


def closure(slice_id, depends):
    seen, stack = set(), list(depends.get(slice_id, []))
    while stack:
        item = stack.pop()
        if item not in seen and item in depends:
            seen.add(item)
            stack.extend(depends[item])
    return seen


def ids_in(text, known):
    return [item for item in known if re.search(r"(?<![\w-])%s(?![\w-])" % re.escape(item), text)]


def lint(path, repo=None):
    problems = Problems()
    document = Document(Path(path).read_text(encoding="utf-8-sig"))

    # --- the Slices table and the sections ---
    if "Slices" not in document.sections or document.table("Slices") is None:
        problems.error("table", "Slices", "no `## Slices` section with a table")
        return problems
    header, rows = document.table("Slices")
    if not header or header[0] != "ID" or "Slice" not in header or "Depends on" not in header:
        problems.error("table", "Slices", "the table needs the columns ID, Slice and Depends on")
        return problems
    titles, depends = {}, {}
    for row in rows:
        slice_id = row["ID"]
        if slice_id in titles:
            problems.error("table", slice_id, "the ID appears twice in the Slices table")
        titles[slice_id] = row["Slice"]
        depends[slice_id] = [] if row["Depends on"] in ("", "-") else [d.strip() for d in row["Depends on"].split(",")]
    known = list(titles)
    for slice_id, title in titles.items():
        if f"{slice_id}: {title}" not in document.sections:
            problems.error("table", slice_id, f"no section with the exact heading `## {slice_id}: {title}`")
    for heading in document.order:
        prefix, separator, _ = heading.partition(": ")
        if separator and " " not in prefix and re.search(r"\d", prefix) and prefix not in titles:
            problems.error("table", prefix, f"the section `## {heading}` has no row in the Slices table")

    # --- dependencies ---
    for slice_id, needed in depends.items():
        for item in needed:
            if item not in titles:
                problems.error("depends", slice_id, f"depends on `{item}`, which is not a slice of the table")
    for slice_id in known:
        if slice_id in closure(slice_id, depends):
            problems.error("depends", slice_id, "is in a dependency cycle")
    closures = {slice_id: closure(slice_id, depends) for slice_id in known}

    # --- shared seams ---
    seams = []  # (path, row)
    if "Shared seams" not in document.sections:
        problems.error("seams", "Shared seams", "no `## Shared seams` section: write its table, or one line that "
                                                "starts with \"None\" when no file is changed by more than one slice")
    else:
        table = document.table("Shared seams")
        text = "\n".join(document.body("Shared seams")).strip()
        if table is None:
            if not NOTHING.match(text):
                problems.error("seams", "Shared seams", "the section has neither a table nor a line that starts with \"None\"")
        else:
            missing = [column for column in SEAM_COLUMNS if column not in table[0]]
            if missing:
                problems.error("seams", "Shared seams", f"the table lacks the column(s) {', '.join(missing)}")
            else:
                for row in table[1]:
                    found = paths_in(row["Seam"])
                    if not found:
                        problems.error("seams", "Shared seams", f"the row `{row['Seam']}` names no file in backticks")
                        continue
                    creators = ids_in(row["Created by"], known)
                    if not creators:
                        problems.error("seams", found[0], "the row names no slice of the table under Created by")
                    for seam in found:
                        seams.append((seam, row, creators))

    def seam_of(path):
        for seam, row, creators in seams:
            if covers(seam, path) or covers(path, seam):
                return seam, row, creators
        return None

    shared_shape = "\n".join(document.body("Shared shape")) if "Shared shape" in document.sections else ""
    shared_shape += "\n" + ("\n".join(document.body("Shared seams")) if "Shared seams" in document.sections else "")

    # --- each slice ---
    files_of, text_of = {}, {}
    for slice_id, title in titles.items():
        heading = f"{slice_id}: {title}"
        if heading not in document.sections:
            continue
        fields = document.fields(heading)
        text_of[slice_id] = "\n".join(document.body(heading))
        for name in FIELDS:
            if name not in fields:
                problems.error("fields", slice_id, f"the field `{name}` is missing")
            elif not fields[name]:
                problems.error("fields", slice_id, f"the field `{name}` is empty")
        files = paths_in(fields.get("Files", ""))
        files_of[slice_id] = files

        for file in files:
            stem = file.rsplit("/", 1)[-1]
            stem = stem.rsplit(".", 1)[0] if "." in stem else stem
            if COPY_NAME.search(stem):
                problems.error("name", slice_id, f"`{file}` looks like a versioned copy; name it for what it holds")

        wires = fields.get("Wires in", "")
        if wires and not NOTHING.match(wires):
            wired = paths_in(wires)
            if not wired:
                problems.error("wires-in", slice_id, "names no file in backticks; write the files, or \"nothing\"")
            for file in wired:
                match = seam_of(file)
                if match is None:
                    problems.error("wires-in", slice_id, f"`{file}` is in no row of Shared seams")
                    continue
                seam, row, creators = match
                if slice_id not in creators and not (set(creators) & closures[slice_id]):
                    problems.error("wires-in", slice_id, f"`{seam}` is created by {', '.join(creators) or 'no slice'}, "
                                                         f"which {slice_id} does not depend on")
                added = row["Added to by"]
                if slice_id not in creators and not EVERY.search(added) and slice_id not in ids_in(added, known):
                    problems.error("wires-in", slice_id, f"is not listed under Added to by in the row of `{seam}`")

        needs = fields.get("Needs", "")
        if needs and not NOTHING.match(needs):
            for item in [part.strip() for part in re.split(r";|\n", needs) if part.strip()]:
                providers = [p for p in ids_in(item, known) if p != slice_id]
                from_shape = bool(re.search(r"shared shape", item, re.I))
                if not providers and not from_shape:
                    problems.error("needs", slice_id, f"names no provider (a slice or the Shared shape): {item[:80]}")
                    continue
                for provider in providers:
                    if provider not in closures[slice_id]:
                        problems.error("needs", slice_id, f"needs something from {provider} and does not depend on it")
                for symbol in [token for token in BACKTICK.findall(item) if token not in known]:
                    places = [shared_shape] if from_shape else []
                    places += [text_of.get(provider, "") or "\n".join(
                        document.body(f"{provider}: {titles[provider]}")) if f"{provider}: {titles[provider]}" in document.sections
                        else "" for provider in providers]
                    if not any(symbol in place for place in places):
                        source = " or ".join((["the Shared shape"] if from_shape else []) + providers)
                        problems.error("needs", slice_id, f"`{symbol}` appears nowhere in {source}")

        check = fields.get("Check", "")
        for file in paths_in(check):
            if EXTENSION.search(file) and "/" in file and not any(covers(owner, file) for owner in files):
                problems.error("check", slice_id, f"the Check names `{file}`, which is not among its Files")
        if WHOLE_PROJECT.search(check) and not RUNS_ALONE.search(check + fields.get("Decided here", "")):
            problems.warning("check", slice_id, "the Check runs a whole-project command; only a slice that runs alone may")

        if repo is not None:
            for file in paths_in(fields.get("Reuses", "")):
                if not (Path(repo) / file).exists():
                    problems.error("reuses", slice_id, f"`{file}` under Reuses does not exist in {repo}")

    # --- paths two slices write ---
    unordered = {}  # path -> the slices that write it with no order between some pair of them
    for position, first in enumerate(known):
        for second in known[position + 1:]:
            if first not in files_of or second not in files_of:
                continue
            if first in closures[second] or second in closures[first]:
                continue
            for one in files_of[first]:
                for other in files_of[second]:
                    if (covers(one, other) or covers(other, one)) and seam_of(one) is None and seam_of(other) is None:
                        shared = other if covers(one, other) else one
                        unordered.setdefault(shared, set()).update((first, second))
    for shared, writers in unordered.items():
        ordered = [slice_id for slice_id in known if slice_id in writers]
        problems.error("shared-path", ", ".join(ordered),
                       f"write `{shared}` with no order between some of them, and it is no row of Shared seams")

    # --- stubs named by a seam ---
    for seam, row, creators in seams:
        # A stub named without a folder lives beside the seam.
        folder = seam.rsplit("/", 1)[0] + "/" if "/" in seam else ""
        stubs = {normal(token) if "/" in token else folder + normal(token)
                 for token in BACKTICK.findall(row["Created by"]) if EXTENSION.search(token)}
        if not stubs:
            continue
        for slice_id in ids_in(row["Added to by"], known):
            if slice_id not in creators and not (set(files_of.get(slice_id, [])) & stubs):
                problems.error("stub-name", slice_id, f"owns none of the stubs of `{seam}` "
                                                      f"({', '.join(sorted(s.rsplit('/', 1)[-1] for s in stubs))})")
    problems.slices = len(known)
    return problems


def main():
    parser = argparse.ArgumentParser(description="Lint a PLAN-architecture.md written by architect-it.")
    commands = parser.add_subparsers(dest="command", required=True)
    command = commands.add_parser("lint", help="check the document; exit 1 on errors")
    command.add_argument("document")
    command.add_argument("--repo", help="the checkout the paths refer to; adds the check of Reuses")
    arguments = parser.parse_args()
    if not Path(arguments.document).is_file():
        print(f"architecture: {arguments.document} is not a file", file=sys.stderr)
        return 2
    problems = lint(arguments.document, arguments.repo)
    for line in problems.errors + problems.warnings:
        print(line)
    print(f"{getattr(problems, 'slices', 0)} slices, {len(problems.errors)} errors, {len(problems.warnings)} warnings")
    return 1 if problems.errors else 0


if __name__ == "__main__":
    sys.exit(main())
