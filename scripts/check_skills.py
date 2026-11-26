"""Check the skills of this repository for structural problems. Reads only; changes nothing.

Usage:
  python scripts/check_skills.py

Checks every skill folder under skills/ and the skills the tools ship:
- SKILL.md has front matter with a `name` equal to the folder name and a `description`;
- every relative Markdown link in a skill resolves to a file;
- every sibling skill a pack skill names in backticks exists in the collection;
- the installer catalog (Rust and Python) lists exactly the same optional and standard skills,
  and every listed skill exists;
- files that must stay identical are identical;
- the handoff template jproject embeds has the sections of the resume-note template.

Exit code 1 when a problem is found.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SKILLS = ROOT / "skills"
LINK = re.compile(r"\[[^\]]*\]\(([^)#\s]+)(?:#[^)]*)?\)")
BACKTICK = re.compile(r"`([a-z][a-z0-9]*(?:-[a-z0-9]+)*)`")
IDENTICAL = [
    ("skills/adr-update/references/ADR-FORMAT.md", "skills/grill-with-docs/references/ADR-FORMAT.md"),
    ("skills/improve-by-metric/references/stop-rules.md", "skills/improve-by-reference/references/stop-rules.md"),
    ("skills/improve-by-metric/references/stop-rules.md", "skills/improve-by-critics/references/stop-rules.md"),
]
# The note `jproject new handoff` creates and the template of the resume-note skill are one model.
# They differ only in the two values jproject fills in.
RESUME_TEMPLATE = "skills/resume-note/RESUME.template.md"
HANDOFF_TEMPLATE = "tools/jproject/templates/items/HANDOFF.md"
HANDOFF_FILLED = (("{{name}}", "<workstream>"), ("{{date}}", "<YYYY-MM-DD>"))
# Folders whose links are checked. Vendored or generated trees are skipped.
SKIPPED_PARTS = {"node_modules", ".vendor", "target", "__pycache__", ".test-output", "vendor"}


def front_matter(path):
    text = path.read_text(encoding="utf-8-sig").replace("\r\n", "\n")
    if not text.startswith("---\n"):
        return None
    end = text.find("\n---\n", 4)
    if end < 0:
        return None
    fields = {}
    for line in text[4:end].split("\n"):
        key, separator, value = line.partition(":")
        if separator and re.fullmatch(r"[A-Za-z][A-Za-z0-9_-]*", key):
            fields[key] = value.strip().strip('"').strip("'")
    return fields


def quoted_list(text, name):
    """The quoted strings of one constant: a Rust array or a Python tuple, to its closing bracket."""
    match = re.search(rf"\b{name}\b[^=\n]*=\s*[\[(](.*?)[\])];?", text, re.DOTALL)
    return re.findall(r'"([^"]+)"', match.group(1)) if match else None


def main():
    problems = []
    skill_dirs = {path.parent.name: path.parent for path in SKILLS.glob("*/SKILL.md")}
    shipped = dict(skill_dirs)
    for path in (ROOT / "tools").glob("*/skills/**/SKILL.md"):
        shipped.setdefault(path.parent.name, path.parent)

    for name, folder in sorted(skill_dirs.items()):
        fields = front_matter(folder / "SKILL.md")
        if fields is None:
            problems.append(f"{name}: SKILL.md has no front matter")
            continue
        if fields.get("name") != name:
            problems.append(f"{name}: front matter name is '{fields.get('name')}'")
        if len(fields.get("description", "")) < 40:
            problems.append(f"{name}: description is missing or too short to say what and when")
        for document in folder.rglob("*.md"):
            if SKIPPED_PARTS & set(document.relative_to(folder).parts):
                continue
            fenced = False
            for number, line in enumerate(document.read_text(encoding="utf-8-sig").split("\n"), 1):
                if line.lstrip().startswith("```"):
                    fenced = not fenced
                if fenced:
                    continue
                for target in LINK.findall(re.sub(r"`[^`]*`", "", line)):
                    if re.match(r"[a-z][a-z0-9+.-]*:", target) or target.startswith("<"):
                        continue
                    if not (document.parent / target).exists():
                        problems.append(f"{document.relative_to(ROOT)}:{number}: link to missing file {target}")

    rust = (ROOT / "installer" / "catalog.rs").read_text(encoding="utf-8")
    python = (ROOT / "scripts" / "install_skills.py").read_text(encoding="utf-8")
    for label, rust_name, python_name in (("standard", "STANDARD", "SKILLS"), ("jmode", "JMODE", "JMODE")):
        in_rust, in_python = quoted_list(rust, rust_name), quoted_list(python, python_name)
        if in_rust is None or in_python is None:
            problems.append(f"catalog: could not read the {label} list from catalog.rs or install_skills.py")
            continue
        if sorted(in_rust) != sorted(in_python):
            problems.append(f"catalog: the {label} list differs between catalog.rs and install_skills.py")
        for skill in in_rust:
            if skill not in skill_dirs:
                problems.append(f"catalog: {label} skill '{skill}' has no folder under skills/")
        if label == "jmode":
            pack = set(in_rust)
            for skill in sorted(pack):
                folder = skill_dirs.get(skill)
                if not folder:
                    continue
                for document in folder.rglob("*.md"):
                    for number, line in enumerate(document.read_text(encoding="utf-8-sig").split("\n"), 1):
                        if "skill" not in line:
                            continue
                        for mention in BACKTICK.findall(line):
                            if mention.endswith(("-skill", "-facts")) or mention in shipped or "-" not in mention:
                                continue
                            if re.search(rf"`{re.escape(mention)}`(?: skill|'s)", line) or re.search(
                                rf"(?:skill|skills|with|run|use|Use|Run) `{re.escape(mention)}`", line
                            ):
                                problems.append(
                                    f"{document.relative_to(ROOT)}:{number}: names the skill `{mention}`, which is not in the collection"
                                )

    for first, second in IDENTICAL:
        a, b = ROOT / first, ROOT / second
        if not a.is_file() or not b.is_file():
            problems.append(f"identical files: {first} or {second} is missing")
        elif a.read_bytes().replace(b"\r\n", b"\n") != b.read_bytes().replace(b"\r\n", b"\n"):
            problems.append(f"identical files: {second} differs from {first}; copy the first over the second")

    resume, handoff = ROOT / RESUME_TEMPLATE, ROOT / HANDOFF_TEMPLATE
    if not resume.is_file() or not handoff.is_file():
        problems.append(f"resume note: {RESUME_TEMPLATE} or {HANDOFF_TEMPLATE} is missing")
    else:
        expected = resume.read_text(encoding="utf-8-sig").replace("\r\n", "\n")
        created = handoff.read_text(encoding="utf-8-sig").replace("\r\n", "\n")
        for placeholder, value in HANDOFF_FILLED:
            created = created.replace(placeholder, value)
        if created != expected:
            problems.append(
                f"resume note: {HANDOFF_TEMPLATE} differs from {RESUME_TEMPLATE} beyond the name and the date; "
                "make the jproject template follow the skill's"
            )

    for problem in problems:
        print(f"problem: {problem}")
    print(f"{len(skill_dirs)} skills checked, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
