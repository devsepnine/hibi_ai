"""Exercise the checks and evaluation tools shipped with repository skills."""

import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


SKILLS = Path(__file__).resolve().parents[1] / "src" / "skills"


class BlenderGuideChecks(unittest.TestCase):
    def test_both_languages_include_every_pinned_upstream_document(self):
        fixture = Path(__file__).with_name("fixtures") / "blender-skills-v1.3.0.txt"
        upstream = {
            Path(line) for line in fixture.read_text(encoding="utf-8").splitlines()
            if line and not line.startswith("#")
        }
        self.assertEqual(len(upstream), 269)
        refs = SKILLS / "blender/references"
        actual = {path.relative_to(refs) for path in refs.rglob("*.md")}
        for suffix in (".md", "-ko.md"):
            with self.subTest(suffix=suffix):
                expected = {path.with_name(path.stem + suffix) for path in upstream}
                self.assertEqual(expected - actual, set())

    def test_visual_match_report_has_ten_distinct_categories(self):
        refs = SKILLS / "blender/references/shared"
        for name in ("visual-match-checklist.md", "visual-match-checklist-ko.md"):
            path = refs / name
            with self.subTest(path=path):
                report = path.read_text(encoding="utf-8").split("```markdown\n", 1)[1].split("```", 1)[0]
                rows = [line.split("|")[1].strip() for line in report.splitlines() if line.startswith("|")]
                categories = rows[2:]
                self.assertEqual(len(categories), 10)
                self.assertEqual(len(set(categories)), 10)

    def test_catalog_lists_all_specialists_as_references_to_one_skill(self):
        skill = SKILLS / "blender"
        self.assertEqual(list(skill.rglob("SKILL.md")), [skill / "SKILL.md"])
        refs = skill / "references"
        for suffix in (".md", "-ko.md"):
            with self.subTest(suffix=suffix):
                filename = "guide" + suffix
                guides = {path.relative_to(refs).as_posix() for path in refs.glob("*/" + filename)}
                self.assertEqual(len(guides), 94)
                index = (refs / ("index" + suffix)).read_text(encoding="utf-8")
                links = re.findall(r"\]\(([^)]+/" + re.escape(filename) + r")\)", index)
                self.assertCountEqual(links, guides)

    def test_every_document_is_reachable_in_its_own_language(self):
        skill = SKILLS / "blender"
        for korean in (False, True):
            expected = {path for path in skill.rglob("*.md") if path.stem.endswith("-ko") == korean}
            pending = [skill / ("SKILL-ko.md" if korean else "SKILL.md")]
            visited = set()
            while pending:
                path = pending.pop()
                if path in visited:
                    continue
                visited.add(path)
                for href in re.findall(r"\]\(([^)\s]+)\)", path.read_text(encoding="utf-8")):
                    if href.startswith(("https://", "http://")):
                        continue
                    target = (path.parent / href).resolve()
                    self.assertTrue(target.is_file(), f"{path}: {href}")
                    if target.suffix == ".md":
                        pending.append(target)
            self.assertEqual(visited, expected)


class TriggerChecks(unittest.TestCase):
    def test_negative_measurement_requires_clean_exit(self):
        run_query = runpy.run_path(str(SKILLS / "eval-harness/scripts/trigger_eval.py"))["run_query"]
        success = b'{"type":"result","subtype":"success"}\n'
        for status, expected in [(0, "PASS"), (7, "INCONCLUSIVE")]:
            process = subprocess.CompletedProcess([], status, success, b"")
            with self.subTest(status=status), patch("subprocess.run", return_value=process):
                self.assertEqual(run_query("sample", False, "how", Path("."), 10, 6).verdict, expected)
        with patch("subprocess.run", side_effect=subprocess.TimeoutExpired("claude", 10, output=success)):
            self.assertEqual(run_query("sample", False, "how", Path("."), 10, 6).verdict, "INCONCLUSIVE")


class DocumentChecks(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory(prefix="skill review ")
        self.addCleanup(work.cleanup)
        self.repo = Path(work.name)
        (self.repo / "docs/features").mkdir(parents=True)
        (self.repo / "source files").mkdir()

    def run_check(self, script, *args):
        return subprocess.run([sys.executable, SKILLS / script, *args], cwd=self.repo,
                              capture_output=True, text=True, encoding="utf-8")

    def test_audit_inventory_preserves_distinct_owners(self):
        fixture = SKILLS / "skill-audit/evals/fixtures/dispatch.json"
        for name, content in json.loads(fixture.read_text(encoding="utf-8")).items():
            path = self.repo / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        catalog = self.repo / "catalog"
        contract = catalog / "dispatch-export/references/status.md"
        shutil.copyfile(contract, contract.with_name("status-ko.md"))
        (catalog / "incomplete").mkdir()
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        names = [entry["folder"] for entry in report["skills"]]
        self.assertEqual(names, ["dispatch-export", "dispatch-review"])
        self.assertEqual(report["directories_without_entry"], ["incomplete"])
        self.assertEqual(report["matching_bodies"], [[
            "dispatch-export/references/status.md", "dispatch-review/references/status.md",
        ]])

    def test_audit_inventory_distinguishes_empty_and_unreadable(self):
        script = "skill-audit/scripts/inventory.py"
        catalog = self.repo / "catalog"
        catalog.mkdir()
        self.assertEqual(self.run_check(script, catalog).returncode, 1)
        skill = catalog / "broken"
        skill.mkdir()
        (skill / "SKILL.md").write_bytes(b"\xff")
        result = self.run_check(script, catalog)
        self.assertEqual(result.returncode, 2)
        self.assertIn("SKILL.md", result.stderr)
        self.assertEqual(result.stdout, "")

    def test_audit_inventory_reports_unreadable_reference_directory(self):
        script = "skill-audit/scripts/inventory.py"
        skill = self.repo / "catalog/sample"
        nested = skill / "references/nested"
        nested.mkdir(parents=True)
        (skill / "SKILL.md").write_text("Entry", encoding="utf-8")
        (nested / "record.md").write_text("Record", encoding="utf-8")
        nested.chmod(0)
        self.addCleanup(nested.chmod, 0o700)
        if os.access(nested, os.R_OK):
            self.skipTest("directory permissions do not restrict this account")
        result = self.run_check(script, skill.parent)
        self.assertEqual(result.returncode, 2)
        self.assertIn("nested", result.stderr)
        self.assertEqual(result.stdout, "")
        nested.chmod(0o700)
        result = self.run_check(script, skill.parent)
        self.assertEqual(result.returncode, 0, result.stderr)
        files = json.loads(result.stdout)["skills"][0]["instruction_files"]
        self.assertIn("sample/references/nested/record.md", files)

    @unittest.skipUnless(shutil.which("bash"), "the documented grader uses Bash")
    def test_documented_grader_propagates_failure(self):
        src = self.repo / "src"
        src.mkdir()
        for guide in ("SKILL.md", "SKILL-ko.md"):
            text = (SKILLS / "eval-harness" / guide).read_text(encoding="utf-8")
            grader = next(block for block in re.findall(r"^```bash\n(.*?)^```", text, re.M | re.S)
                          if "src/auth.ts" in block)
            for content, expected in [("", 1), ("export function handleAuth", 0)]:
                with self.subTest(guide=guide, expected=expected):
                    (src / "auth.ts").write_text(content, encoding="utf-8")
                    result = subprocess.run(["bash", "-c", "npm() { return 0; }\n" + grader],
                                            cwd=self.repo, capture_output=True)
                    self.assertEqual(result.returncode, expected)

    def test_architecture_fields_belong_to_each_rule(self):
        document = self.repo / "docs/ARCHITECTURE.md"
        fields = "".join(f"- **{key}**: example\n" for key in
                         ("Level", "Rule", "Why", "Evidence", "Exceptions", "Enforced by"))
        checker = "architecture-rules/scripts/check_rules.py"
        first = "### `arch-first`\n" + fields
        second = "### `arch-second`\n" + fields
        document.write_text(first + second, encoding="utf-8")
        self.assertEqual(self.run_check(checker).returncode, 0)
        document.write_text(first + "- **Why**: duplicate\n" + second.replace("- **Why**: example\n", ""),
                            encoding="utf-8")
        result = self.run_check(checker)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("FIELD arch-first: Why occurs 2 times", result.stdout)
        self.assertIn("FIELD arch-second: Why occurs 0 times", result.stdout)
        document.write_text(first.replace("**Why**: example", "**Why**:  ")
                            .replace("**Evidence**: example", "**Evidence**:\n  measured import count"),
                            encoding="utf-8")
        result = self.run_check(checker)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout.splitlines(), ["FIELD arch-first: Why is empty"])
        document.write_text("## Rules\n", encoding="utf-8")
        self.assertNotEqual(self.run_check(checker).returncode, 0)

    def test_feature_text_must_appear_outside_the_map(self):
        checker = "feature-map/scripts/check_map.py"
        index = self.repo / "docs/FEATURES.md"
        index.write_text("# Index\n", encoding="utf-8")
        (self.repo / "docs/features/split map.md").write_text('- **UI 문구**: "열기"\n', encoding="utf-8")
        result = self.run_check(checker, ".")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("MISSING-STRING 열기", result.stdout)
        (self.repo / "source files/ui.txt").write_text("열기", encoding="utf-8")
        self.assertEqual(self.run_check(checker, "source files").returncode, 0)
        self.assertNotEqual(self.run_check(checker, "absent directory").returncode, 0)
        index.unlink()
        self.assertNotEqual(self.run_check(checker, "source files").returncode, 0)

    def test_feature_symbol_path_with_spaces(self):
        doc = self.repo / "docs/FEATURES.md"
        doc.write_text("- Source: `source files/screen.py` → `render`\n", encoding="utf-8")
        source = self.repo / "source files/screen.py"
        source.write_text("def renderLegacy(): pass\n", encoding="utf-8")
        checker = "feature-map/scripts/check_map.py"
        result = self.run_check(checker, source)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("MISSING-SYMBOL source files/screen.py → render", result.stdout)
        source.write_text("def render(): pass\n", encoding="utf-8")
        self.assertEqual(self.run_check(checker, source).returncode, 0)

    def test_feature_symbol_in_root_file(self):
        doc = self.repo / "docs/FEATURES.md"
        doc.write_text("`Sidebar.tsx` → `$collapsed`\n", encoding="utf-8")
        source = self.repo / "Sidebar.tsx"
        source.write_text("const $collapsedLegacy = true", encoding="utf-8")
        checker = "feature-map/scripts/check_map.py"
        self.assertIn("MISSING-SYMBOL Sidebar.tsx → $collapsed", self.run_check(checker, source).stdout)
        source.write_text("const $collapsed = true", encoding="utf-8")
        self.assertEqual(self.run_check(checker, source).returncode, 0)


if __name__ == "__main__":
    unittest.main()
