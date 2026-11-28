"""Tests of the architect-it lint. Each failing case is modelled on an incident of a real run.

Usage:
  python -m unittest scripts/test_architecture_lint.py
"""

import copy
import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("architecture", ROOT / "skills/architect-it/scripts/architecture.py")
architecture = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(architecture)

FIELD_ORDER = architecture.FIELDS

GOOD = {
    "shape": "`StepAction::Tool` carries a tool call that is not a surface action.",
    "seams": [
        ("`src/routes/mod.rs`", "one line that mounts its router", "A1 (`orders.rs`, `billing.rs`)", "A2, A3",
         "each depends on A1"),
    ],
    "slices": {
        "A1": {"title": "Skeleton", "depends": "-", "fields": {
            "Delivers": "UC1", "Shape": "`build_app()`; it provides `OrderTotal`.",
            "Files": "`src/app.rs`, `src/routes/mod.rs`, `tests/app.rs`", "Wires in": "nothing", "Reuses": "nothing",
            "Needs": "nothing", "Must not change": "nothing", "Decided here": "a stub per route.",
            "Check": "`tests/app.rs` passes.", "Size": "S. Small."}},
        "A2": {"title": "Orders", "depends": "A1", "fields": {
            "Delivers": "UC2", "Shape": "`orders_router()`.", "Files": "`src/routes/orders.rs`, `tests/orders.rs`",
            "Wires in": "`src/routes/mod.rs`", "Reuses": "`src/app.rs`",
            "Needs": "`OrderTotal` from A1; `StepAction::Tool` from the Shared shape",
            "Must not change": "`build_app()`.", "Decided here": "one router.", "Check": "`tests/orders.rs` passes.",
            "Size": "M. One module."}},
        "A3": {"title": "Billing", "depends": "A1, A2", "fields": {
            "Delivers": "UC3", "Shape": "`billing_router()`.", "Files": "`src/routes/billing.rs`, `tests/billing.rs`",
            "Wires in": "`src/routes/mod.rs`", "Reuses": "nothing", "Needs": "`orders_router()` from A2",
            "Must not change": "nothing", "Decided here": "one router.", "Check": "`tests/billing.rs` passes.",
            "Size": "M. One module."}},
    },
}


def render(spec):
    lines = ["# Architecture: demo", "", "## Shared shape", "", spec["shape"], ""]
    if spec.get("seams") is not None:
        lines += ["## Shared seams", ""]
        if spec["seams"]:
            lines += ["| Seam | What a slice adds | Created by | Added to by | Kept in order by |", "| --- | --- | --- | --- | --- |"]
            lines += ["| " + " | ".join(row) + " |" for row in spec["seams"]]
        else:
            lines += ["None: no file is changed by more than one slice."]
        lines += [""]
    lines += ["## Slices", "", "| ID | Slice | Depends on | Writes | Size |", "| --- | --- | --- | --- | --- |"]
    for slice_id, item in spec["slices"].items():
        lines.append(f"| {slice_id} | {item['title']} | {item['depends']} | - | S |")
    lines.append("")
    for slice_id, item in spec["slices"].items():
        lines += [f"## {item.get('heading', slice_id + ': ' + item['title'])}", ""]
        lines += [f"- {name}: {item['fields'][name]}" for name in FIELD_ORDER if name in item["fields"]]
        lines.append("")
    return "\n".join(lines)


class LintCase(unittest.TestCase):
    def lint(self, spec, repo=None):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "PLAN-architecture.md"
            path.write_text(render(spec), encoding="utf-8")
            return architecture.lint(path, repo)

    def assertRule(self, problems, rule, where, fragment=""):
        hits = [e for e in problems.errors if e.startswith(f"error[{rule}] {where}:") and fragment in e]
        self.assertTrue(hits, f"expected error[{rule}] {where} containing {fragment!r}; got {problems.errors}")

    def spec(self):
        return copy.deepcopy(GOOD)

    def test_good_document_passes(self):
        problems = self.lint(self.spec())
        self.assertEqual(problems.errors, [])
        self.assertEqual(problems.warnings, [])

    def test_no_seams_is_stated(self):
        spec = self.spec()
        spec["seams"] = []
        for slice_id in ("A2", "A3"):
            spec["slices"][slice_id]["fields"]["Wires in"] = "nothing"
        spec["slices"]["A1"]["fields"]["Files"] = "`src/app.rs`, `tests/app.rs`"
        self.assertEqual(self.lint(spec).errors, [])

    # A task needed a module declaration in a crate root that no slice and no stub provided, and blocked.
    def test_registration_file_nobody_listed(self):
        spec = self.spec()
        spec["slices"]["A2"]["fields"]["Wires in"] = "`src/routes/mod.rs`, `src/agents/lib.rs`"
        self.assertRule(self.lint(spec), "wires-in", "A2", "`src/agents/lib.rs` is in no row of Shared seams")

    # The seam exists but was created by a slice this one does not depend on.
    def test_seam_created_by_a_slice_not_depended_on(self):
        spec = self.spec()
        spec["slices"]["A2"]["depends"] = "-"
        spec["slices"]["A2"]["fields"]["Needs"] = "`StepAction::Tool` from the Shared shape"
        self.assertRule(self.lint(spec), "wires-in", "A2", "does not depend on")

    # Three slices edited one function of one file with no order between them.
    def test_three_slices_write_one_file_with_no_order(self):
        spec = self.spec()
        for slice_id in ("A2", "A3"):
            spec["slices"][slice_id]["depends"] = "A1"
            spec["slices"][slice_id]["fields"]["Files"] += ", `src/core/executor.ts`"
        spec["slices"]["A3"]["fields"]["Needs"] = "nothing"
        self.assertRule(self.lint(spec), "shared-path", "A2, A3", "`src/core/executor.ts`")

    # "`src/web/` (`mod.rs`, `driver.rs`)" names files of that folder, not shared files.
    def test_file_names_listed_after_their_folder(self):
        spec = self.spec()
        spec["slices"]["A2"]["depends"] = "A1"
        spec["slices"]["A3"]["depends"] = "A1"
        spec["slices"]["A3"]["fields"]["Needs"] = "nothing"
        spec["slices"]["A2"]["fields"]["Files"] += ", `src/web/` (`mod.rs`, `driver.rs`)"
        spec["slices"]["A3"]["fields"]["Files"] += ", `src/cli/` (`mod.rs`, `driver.rs`)"
        self.assertEqual(self.lint(spec).errors, [])

    def test_shared_file_is_fine_when_one_depends_on_the_other(self):
        spec = self.spec()
        for slice_id in ("A2", "A3"):
            spec["slices"][slice_id]["fields"]["Files"] += ", `src/core/executor.ts`"
        self.assertEqual(self.lint(spec).errors, [])

    # An interface slice needed a result the core slices never promised, and blocked.
    def test_need_that_no_provider_mentions(self):
        spec = self.spec()
        spec["slices"]["A3"]["fields"]["Needs"] = "`rateHint` from A2"
        self.assertRule(self.lint(spec), "needs", "A3", "`rateHint` appears nowhere in A2")

    # Every tool call had to be a step, and the shared step type had no variant for it.
    def test_need_missing_from_the_shared_shape(self):
        spec = self.spec()
        spec["shape"] = "`StepAction` models surface actions."
        self.assertRule(self.lint(spec), "needs", "A2", "`StepAction::Tool` appears nowhere in the Shared shape")

    def test_need_without_a_provider(self):
        spec = self.spec()
        spec["slices"]["A3"]["fields"]["Needs"] = "the patch message of the worker"
        self.assertRule(self.lint(spec), "needs", "A3", "names no provider")

    def test_need_from_a_slice_not_depended_on(self):
        spec = self.spec()
        spec["slices"]["A2"]["fields"]["Needs"] = "`billing_router()` from A3"
        self.assertRule(self.lint(spec), "needs", "A2", "needs something from A3 and does not depend on it")

    # A slice named its file differently from the stub that existed for it.
    def test_file_name_differs_from_the_stub(self):
        spec = self.spec()
        spec["slices"]["A2"]["fields"]["Files"] = "`src/routes/queue.rs`, `tests/orders.rs`"
        self.assertRule(self.lint(spec), "stub-name", "A2", "billing.rs, orders.rs")

    # A file named like a versioned copy trips the container lint on every later task.
    def test_versioned_file_name(self):
        spec = self.spec()
        spec["slices"]["A2"]["fields"]["Files"] += ", `src/project_v1.rs`"
        self.assertRule(self.lint(spec), "name", "A2", "`src/project_v1.rs`")

    # The acceptance check needed a test file that the slice did not own.
    def test_check_names_a_file_the_slice_does_not_own(self):
        spec = self.spec()
        spec["slices"]["A2"]["fields"]["Check"] = "`tests/ui/filter.spec.ts` shows the filter label."
        self.assertRule(self.lint(spec), "check", "A2", "`tests/ui/filter.spec.ts`")

    # The plan reused a file under one name; the checkout had it under another.
    def test_reused_path_that_does_not_exist(self):
        spec = self.spec()
        spec["slices"]["A2"]["fields"]["Reuses"] = "`src/run-store.ts`"
        with tempfile.TemporaryDirectory() as repo:
            (Path(repo) / "src/state").mkdir(parents=True)
            (Path(repo) / "src/state/run.ts").write_text("", encoding="utf-8")
            self.assertRule(self.lint(spec, repo), "reuses", "A2", "`src/run-store.ts`")
            spec["slices"]["A2"]["fields"]["Reuses"] = "`src/state/run.ts`"
            self.assertEqual(self.lint(spec, repo).errors, [])

    # Whole-tree checks failed while other slices were editing the same checkout.
    def test_whole_project_check_is_a_warning(self):
        spec = self.spec()
        spec["slices"]["A2"]["fields"]["Check"] = "`cargo test --workspace` passes."
        problems = self.lint(spec)
        self.assertEqual(problems.errors, [])
        self.assertTrue(any("warning[check] A2" in w for w in problems.warnings), problems.warnings)
        spec["slices"]["A2"]["fields"]["Decided here"] = "this slice runs alone, after the gate."
        self.assertEqual(self.lint(spec).warnings, [])

    def test_missing_field(self):
        spec = self.spec()
        del spec["slices"]["A2"]["fields"]["Wires in"]
        self.assertRule(self.lint(spec), "fields", "A2", "`Wires in` is missing")

    def test_missing_seams_section(self):
        spec = self.spec()
        spec["seams"] = None
        self.assertRule(self.lint(spec), "seams", "Shared seams", "no `## Shared seams` section")

    def test_heading_differs_from_the_table(self):
        spec = self.spec()
        spec["slices"]["A2"]["heading"] = "A2: Order routes"
        self.assertRule(self.lint(spec), "table", "A2", "no section with the exact heading")

    def test_unknown_dependency_and_cycle(self):
        spec = self.spec()
        spec["slices"]["A2"]["depends"] = "A9"
        self.assertRule(self.lint(spec), "depends", "A2", "`A9`")
        spec = self.spec()
        spec["slices"]["A1"]["depends"] = "A3"
        self.assertRule(self.lint(spec), "depends", "A1", "cycle")


if __name__ == "__main__":
    unittest.main()
