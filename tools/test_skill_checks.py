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

    def test_audit_inventory_finds_shared_prose_in_distinct_bodies(self):
        catalog = self.repo / "catalog"
        for name, paragraph in [("one", "Review all paths."), ("two", "Review all\npaths.")]:
            folder = catalog / name
            folder.mkdir(parents=True)
            body = f"# {name}\n{paragraph}\n\n~~~~text\nExample only.\n~~~\n~~~~\n"
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(report["matching_bodies"], [])
        self.assertEqual(report["matching_paragraphs"], [
            {"paragraph": "Review all paths.", "files": ["one/SKILL.md", "two/SKILL.md"]},
        ])

    def test_audit_inventory_matches_individual_list_items(self):
        catalog = self.repo / "catalog"
        for name, marker, text in [("one", "-", "Review affected\n  paths."), ("two", "2)", "Review affected paths.")]:
            folder = catalog / name
            folder.mkdir(parents=True)
            body = f"# {name}\n\n1. Check {name}.\n{marker} {text}\n- Finish {name}.\n"
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["matching_paragraphs"], [
            {"paragraph": "Review affected paths.", "files": ["one/SKILL.md", "two/SKILL.md"]},
        ])

    def test_audit_inventory_matches_shared_rule_body_across_names_and_formats(self):
        catalog = self.repo / "catalog"
        documents = {
            "plain": "**Always** review all affected paths.\n\n**Never** publish a draft.\n",
            "heading": "## Scope for each pass\n\n**Always** review all affected paths.\n\n"
                       "## Publication errors\n\n**If publishing fails, retain the draft.** Report the failure.\n",
            "named": "**Review `src/*` scope.** **Always** review all affected\npaths.\n\n"
                     "**Check the files.** Check the proof path.\n\n"
                     "**Preserve drafts.** **If publishing fails, retain the draft.** Report the failure.\n",
            "listed": "- [ ] **Check the change and its callers.**\n  **Always** review all affected paths.\n"
                      "- [ ] **Check the files.** Check the proof path.\n",
            "literal": "**Check `literal.** text` before review.** **Always** review all affected paths.\n",
            "reference": "**Review [src/**] first.** **Always** review all affected paths.\n\n"
                         "[src/**]: guide.md\n",
            "hard-break": "**Scope after a hard break.**\\\n**Always** review all affected paths.\n",
            "unnamed-task": "- [x] **Always** review all affected paths.\n",
            "other": "**Only today** publish a draft.\n\n"
                     "**Different scope.** Review changed files only.\n\n"
                     "[x] **Ordinary prose.** **Always** review all affected paths.\n",
            "same-file": "**First label.** Check the owner.\n\n**Second label.** Check the owner.\n",
            "unchecked": "- [ ] **Check delivery.** Verify the file is present.\n",
            "checked": "- [x] **Check delivery.** Verify the file is present.\n",
        }
        for name, body in documents.items():
            folder = catalog / name
            folder.mkdir(parents=True)
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(report["matching_rule_bodies"], [{
            "paragraph": "**Always** review all affected paths.",
            "files": [
                f"{name}/SKILL.md"
                for name in ("hard-break", "heading", "listed", "literal", "named", "plain", "reference", "unnamed-task")
            ],
        }, {
            "paragraph": "**If publishing fails, retain the draft.** Report the failure.",
            "files": ["heading/SKILL.md", "named/SKILL.md"],
        }, {
            "paragraph": "Check the proof path.",
            "files": ["listed/SKILL.md", "named/SKILL.md"],
        }])
        self.assertEqual(report["matching_paragraphs"], [{
            "paragraph": "**Always** review all affected paths.",
            "files": ["heading/SKILL.md", "plain/SKILL.md"],
        }])

    def test_audit_inventory_compares_rendered_rule_bodies(self):
        catalog = self.repo / "catalog"
        documents = {
            "spaces": "**Check the export.** Verify the file.  \n"
                      "__Always__ keep the record in `output.csv`. See [policy](guide.md).\n",
            "backslash": "**Verify before handoff.** Verify the file.\\\n"
                         "**Always** keep the record in `output.csv`. See [policy][guide].\n\n"
                         "[guide]: guide.md\n",
            "other-code": "**Other file.** Verify the file.\\\n"
                          "**Always** keep the record in `private.csv`. See [policy](guide.md).\n",
            "other-link": "**Other policy.** Verify the file.\\\n"
                          "**Always** keep the record in `output.csv`. See [policy](old.md).\n",
            "other-break": "**One line.** Verify the file. "
                           "**Always** keep the record in `output.csv`. See [policy](guide.md).\n",
        }
        for name, body in documents.items():
            folder = catalog / name
            folder.mkdir(parents=True)
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(
            [match["files"] for match in report["matching_rule_bodies"]],
            [["backslash/SKILL.md", "spaces/SKILL.md"]],
        )
        self.assertEqual(report["matching_paragraphs"], [])

    def test_audit_inventory_preserves_matched_body_spelling(self):
        catalog = self.repo / "catalog"
        for name, soft, literal in [
            ("one", "Inspect the  references.", "output record"),
            ("two", "Inspect the\t\nreferences.", "output  record"),
            ("three", "Inspect the&#32;\nreferences.", "output   record"),
        ]:
            folder = catalog / name
            folder.mkdir(parents=True)
            body = (
                f"**{name} hard break.** Inspect the  \nreferences.\n\n"
                f"**{name} soft wrap.** {soft}\n\n"
                f"**{name} literal.** Read <code>{literal}</code>.\n"
            )
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["matching_rule_bodies"], [
            {"paragraph": "Inspect the  \nreferences.", "files": ["one/SKILL.md", "three/SKILL.md", "two/SKILL.md"]},
            {"paragraph": "Inspect the  references.", "files": ["one/SKILL.md", "three/SKILL.md", "two/SKILL.md"]},
        ])

    def test_audit_inventory_distinguishes_groups_with_the_same_source_spelling(self):
        catalog = self.repo / "catalog"
        urls = ["https://example.com/one", "https://example.com/two"]
        for name, url, other in [("one", *urls), ("two", *reversed(urls))]:
            folder = catalog / name
            folder.mkdir(parents=True)
            body = (
                f"**{name} policy.** Follow [this policy][ref].\n\n"
                f"Follow [this policy]({other}).\n\n[ref]: {url}\n"
            )
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        matches = json.loads(result.stdout)["matching_rule_bodies"]
        self.assertEqual(len(matches), 2)
        for match, url in zip(matches, urls):
            self.assertEqual(match["paragraph"], "Follow [this policy][ref].")
            self.assertEqual(match["files"], ["one/SKILL.md", "two/SKILL.md"])
            self.assertIn(f'href="{url}"', match["rendered_body"])

    def test_audit_inventory_handles_quoted_lists_and_fences(self):
        catalog = self.repo / "catalog"
        for name in ("one", "two"):
            folder = catalog / name
            folder.mkdir(parents=True)
            body = (
                f"# {name}\n\n```{name}``` is inline code.\n\n"
                f"> > - Shared instruction.\n> > - Finish {name}.\n\n"
                "> ~~~text\n> example only\n> ~~~\n"
            )
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["matching_paragraphs"], [
            {"paragraph": "Shared instruction.", "files": ["one/SKILL.md", "two/SKILL.md"]},
        ])

    def test_audit_inventory_preserves_fence_indentation(self):
        catalog = self.repo / "catalog"
        for name in ("one", "two"):
            folder = catalog / name
            folder.mkdir(parents=True)
            body = (
                f"# {name}\n\n    ```example\n\nInspect the result.\n\n"
                ">     ~~~example\n\nRead the output.\n\n"
                "   ```text\n    ```\nExample only.\n   ```\n"
            )
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        paragraphs = json.loads(result.stdout)["matching_paragraphs"]
        self.assertEqual([match["paragraph"] for match in paragraphs], [
            "Inspect the result.", "Read the output.",
        ])

    def test_audit_inventory_joins_lazy_quotes_and_skips_thematic_breaks(self):
        catalog = self.repo / "catalog"
        for name, prefix in [("one", "> > "), ("two", "")]:
            folder = catalog / name
            folder.mkdir(parents=True)
            body = (
                f"# {name}\n\n> > Review the result\n{prefix}before publishing.\n"
                "- Check the owner.\n\n---\n\n* * *\n\n> ___\n\n"
                f"Finish {name}.\n"
            )
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        matches = json.loads(result.stdout)["matching_paragraphs"]
        self.assertEqual([match["paragraph"] for match in matches], [
            "Check the owner.", "Review the result before publishing.",
        ])

    def test_audit_inventory_reports_only_paragraph_blocks(self):
        catalog = self.repo / "catalog"
        body = (
            "Shared title\n------------\n\n> Other title\n> ===\n\n"
            "Column | Description\n:------ | ----------:\nx | y\n\n"
            "| Column | Detail |\n| --- | --- |\n| A | B |\n\n"
            "<!-- internal note -->\n\n[reference]: /example\n\n"
            "#literal text\n\n| ordinary prose\n\n"
            "- > Follow this\n  > instruction.\n\nKeep this.\n* * *\n"
        )
        for name in ("one", "two"):
            folder = catalog / name
            folder.mkdir(parents=True)
            (folder / "SKILL.md").write_text(body, encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        matches = json.loads(result.stdout)["matching_paragraphs"]
        self.assertEqual([match["paragraph"] for match in matches], [
            "#literal text", "Follow this instruction.", "Keep this.", "| ordinary prose",
        ])

    def test_audit_inventory_distinguishes_metadata_from_thematic_breaks(self):
        catalog = self.repo / "catalog"
        for name in ("one", "two"):
            folder = catalog / name
            refs = folder / "references"
            refs.mkdir(parents=True)
            (folder / "SKILL.md").write_text(
                f"---\nname: {name}\ndescription: |\n  Shared metadata.\n---\nUse {name}.\n",
                encoding="utf-8",
            )
            (refs / "plain.md").write_text(
                f"---\n\n# Rules\n\nCheck the selected revision.\n\n---\n\nEnd {name}.\n",
                encoding="utf-8",
            )
            (refs / "metadata.md").write_text(
                "---\nlabels: [alpha, beta]\n---\nCheck the selected revision.\n",
                encoding="utf-8",
            )
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(report["matching_paragraphs"], [{
            "paragraph": "Check the selected revision.",
            "files": [f"{owner}/references/{file}.md"
                      for owner in ("one", "two") for file in ("metadata", "plain")],
        }])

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
