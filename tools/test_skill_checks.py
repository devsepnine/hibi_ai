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
from xml.etree import ElementTree

from markdown_it import MarkdownIt


SKILLS = Path(__file__).resolve().parents[1] / "src" / "skills"


class QaHandoffTemplateChecks(unittest.TestCase):
    def test_branch_table_shows_values_and_outcomes_in_both_languages(self):
        renderer = MarkdownIt("commonmark").enable("table")
        cases = [
            ("handoff-template.md", "QA checklist", "Shown", "Hidden"),
            ("handoff-template-ko.md", "QA 체크리스트", "표시", "숨김"),
        ]
        for name, heading, shown, hidden in cases:
            with self.subTest(name=name):
                template = (SKILLS / "qa-handoff/assets" / name).read_text(encoding="utf-8")
                checklist = template.split(f"## {heading}\n", 1)[1].split("\n## ", 1)[0]
                html = renderer.render(checklist)
                table = html[html.index("<table>"):html.index("</table>") + len("</table>")]
                rows = ElementTree.fromstring(table).findall("./tbody/tr")
                self.assertEqual(
                    [["".join(cell.itertext()) for cell in row.findall("td")] for row in rows],
                    [["review", shown], ["clear", hidden]],
                )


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

    @unittest.skipUnless(os.name == "posix", "fake Claude CLI uses a shebang")
    def test_trigger_queries_start_with_independent_fixture_copies(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            fixture = root / "fixture"
            fixture.mkdir()
            (fixture / "initial").touch()
            (fixture / "alias").symlink_to("initial")
            (fixture / "links").mkdir()
            (fixture / "links/chain").symlink_to("../alias")
            os.link(fixture / "initial", fixture / "hard")
            cli = root / "claude"
            cli.write_text(
                f"#!{sys.executable}\n"
                "import json, pathlib, subprocess, sys\n"
                "assert pathlib.Path('initial').is_file()\n"
                "assert pathlib.Path('alias').is_symlink()\n"
                "assert pathlib.Path('initial').read_text() == ''\n"
                "pathlib.Path('initial').write_text('updated')\n"
                "assert pathlib.Path('links/chain').read_text() == 'updated'\n"
                "assert pathlib.Path('hard').read_text() == 'updated'\n"
                "assert not pathlib.Path('previous').exists()\n"
                "pathlib.Path('previous').touch()\n"
                "if pathlib.Path('.git').is_dir():\n"
                "    assert not subprocess.check_output(['git', 'diff', '--cached', '--name-only'])\n"
                "    subprocess.run(['git', 'add', 'previous'], check=True)\n"
                "if sys.argv[2].startswith('how '):\n"
                "    print(json.dumps({'message': {'content': [{'type': 'tool_use', "
                "'name': 'Skill', 'input': {'skill': 'how'}}]}}))\n"
                "print(json.dumps({'type': 'result', 'subtype': 'success'}))\n",
                encoding="utf-8",
            )
            cli.chmod(0o755)
            queries = root / "queries.json"
            queries.write_text(json.dumps([{"query": q, "should_trigger": False}
                                           for q in ("first", "second")]), encoding="utf-8")
            for jobs in ("1", "2"):
                with self.subTest(jobs=jobs):
                    result = subprocess.run(
                        [sys.executable, SKILLS / "eval-harness/scripts/trigger_eval.py",
                         "--skill", "how", "--eval-set", queries, "--cwd", fixture, "--jobs", jobs],
                        env={**os.environ, "PATH": str(root) + os.pathsep + os.environ["PATH"]},
                        capture_output=True, text=True,
                    )
                    self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                    self.assertIn("2/2 PASS", result.stdout)
                    self.assertFalse((fixture / "previous").exists())

            def run_with_fixture(path, **environment):
                return subprocess.run(
                    [sys.executable, SKILLS / "eval-harness/scripts/trigger_eval.py",
                     "--skill", "how", "--eval-set", queries, "--cwd", path, "--jobs", "1"],
                    env={**os.environ, "PATH": str(root) + os.pathsep + os.environ["PATH"], **environment},
                    capture_output=True, text=True,
                )

            self.assertEqual((fixture / "initial").read_text(), "")
            for target in ("../outside", str(fixture / "initial")):
                (fixture / "external").symlink_to(target)
                rejected = run_with_fixture(fixture)
                self.assertEqual(rejected.returncode, 4)
                self.assertIn("fixture symlink", rejected.stderr)
                self.assertNotIn("PASS", rejected.stdout)
                (fixture / "external").unlink()
            missing = root / "typo"
            for invalid in (missing, fixture / "initial"):
                self.assertEqual(run_with_fixture(invalid).returncode, 4)
            self.assertFalse(missing.exists())
            subprocess.run(["git", "init", "-q", fixture], check=True)
            subprocess.run(["git", "-C", fixture, "-c", "user.name=Test",
                            "-c", "user.email=test@example.invalid", "commit",
                            "--allow-empty", "-qm", "initial"], check=True)
            index_path = fixture / ".git/index"
            self.assertEqual(run_with_fixture(fixture, GIT_INDEX_FILE=str(index_path)).returncode, 0)
            self.assertEqual(subprocess.check_output(["git", "-C", fixture, "diff",
                                                      "--cached", "--name-only"]), b"")
            nested = fixture / "nested"
            subprocess.run(["git", "init", "-q", nested], check=True)
            for repository in (fixture, nested):
                with self.subTest(repository=repository):
                    subprocess.run(["git", "-C", repository, "config", "core.worktree", repository],
                                   check=True)
                    failed = run_with_fixture(fixture)
                    self.assertEqual(failed.returncode, 4, failed.stdout + failed.stderr)
                    self.assertIn("points outside its copy", failed.stderr)
                    self.assertNotIn("PASS", failed.stdout)
                    subprocess.run(["git", "-C", repository, "config", "core.worktree", ".."],
                                   check=True)
                    self.assertEqual(run_with_fixture(fixture).returncode, 0)
            linked = root / "linked"
            subprocess.run(["git", "-C", fixture, "worktree", "add", "--detach", "-q", linked], check=True)
            (linked / "staged").touch()
            subprocess.run(["git", "-C", linked, "add", "staged"], check=True)
            for _ in range(2):
                rejected = run_with_fixture(linked)
                self.assertEqual(rejected.returncode, 4)
                self.assertIn("shared Git metadata", rejected.stderr)
                self.assertNotIn("PASS", rejected.stdout)
                index = subprocess.check_output(["git", "-C", linked, "diff", "--cached",
                                                 "--name-only"], text=True)
                self.assertEqual(index, "staged\n")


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

    def test_audit_inventory_preserves_markdown_whitespace(self):
        catalog = self.repo / "catalog"
        for name, body in {
            "indented": "    Run the check.",
            "plain": "Run the check.",
            "wrapped": "Run the\ncheck.",
            "hard": "Run the  \ncheck.",
            "hard-copy": "Run the  \ncheck.",
            "code": "Use `a b`.",
            "code-wrapped": "Use `a  \n  b`.",
            "html": "Use <code>a b</code>.",
            "html-wrapped": "Use <code>a  \n  b</code>.",
            "open-fence": "```\nvalue",
            "open-fence-blank": "```\nvalue\n",
        }.items():
            folder = catalog / name
            folder.mkdir(parents=True)
            (folder / "SKILL.md").write_text(body + "\n", encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(report["matching_bodies"], [["hard/SKILL.md", "hard-copy/SKILL.md"]])
        self.assertCountEqual(report["matching_paragraphs"], [
            {"paragraph": "Run the check.", "files": ["plain/SKILL.md", "wrapped/SKILL.md"]},
            {"paragraph": "Run the  \ncheck.", "files": ["hard-copy/SKILL.md", "hard/SKILL.md"]},
        ])

    def test_audit_inventory_keeps_distinct_literal_labels_for_shared_rule(self):
        catalog = self.repo / "catalog"
        for name, label in [("one", "Use `a b`"), ("two", "Use `a  \n  b`")]:
            folder = catalog / name
            folder.mkdir(parents=True)
            (folder / "SKILL.md").write_text(f"**{label}.** Review the result.\n", encoding="utf-8")
        result = self.run_check("skill-audit/scripts/inventory.py", catalog)
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(report["matching_paragraphs"], [])
        self.assertEqual(report["matching_rule_bodies"], [
            {"paragraph": "Review the result.", "files": ["one/SKILL.md", "two/SKILL.md"]},
        ])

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

    def test_escaped_table_cells_keep_citations_in_their_columns(self):
        fields = "".join(f"- **{key}**: example\n" for key in
                         ("Level", "Rule", "Why", "Evidence", "Exceptions", "Enforced by"))
        (self.repo / "a|b.md").touch()
        for doc, checker, extra, args in (
            ("ARCHITECTURE.md", "architecture-rules/scripts/check_rules.py", "\n### `arch-example`\n" + fields, ()),
            ("FEATURES.md", "feature-map/scripts/check_map.py", "", (".",)),
        ):
            content = ("| Unit \\| ID | Path | Detail \\| Notes |\n|---|---|---|\n"
                       "| Import \\| Export | `missing.md` | `unrelated` |\n"
                       "| Other | `a\\|b.md` | example |\n")
            path = self.repo / "docs" / doc
            path.write_text(content + extra, encoding="utf-8")
            result = self.run_check(checker, *args)
            self.assertEqual(result.returncode, 1)
            self.assertIn("MISSING missing.md", result.stdout)
            self.assertNotIn("a\\|b", result.stdout)
            (self.repo / "missing.md").touch()
            self.assertEqual(self.run_check(checker, *args).returncode, 0)
            (self.repo / "missing.md").unlink()

    def test_feature_map_reads_complete_quoted_labels(self):
        checker = "feature-map/scripts/check_map.py"
        doc = self.repo / "docs/FEATURES.md"
        source = self.repo / "screen.txt"
        label = r'Delete "Draft" from C:\tmp?'
        quoted = json.dumps(label)
        for field in ("UI strings", "Controls", "UI 문구", "컨트롤"):
            for spelling in (quoted, f"`{quoted}`"):
                doc.write_text(f'- **{field}**: {spelling} → `handler`, "Done"\n', encoding="utf-8")
                source.write_text(label + "\nDone", encoding="utf-8")
                self.assertEqual(self.run_check(checker, source).returncode, 0)
                source.write_text("Delete archive\nOpen?\nDone", encoding="utf-8")
                result = self.run_check(checker, source)
                self.assertIn("MISSING-STRING " + label, result.stdout)
            doc.write_text(f'- **{field}**: `"Done" · ko "완료"`, "Send" (untranslated)\n', encoding="utf-8")
            source.write_text("Done\n완료\nSend", encoding="utf-8")
            self.assertEqual(self.run_check(checker, source).returncode, 0)
            for malformed in ('"Delete "Draft"?"', '"Unclosed'):
                doc.write_text(f'- **{field}**: {malformed}\n', encoding="utf-8")
                self.assertIn("INVALID-LABEL", self.run_check(checker, source).stdout)

    def test_feature_map_checks_decoded_json_catalog_values(self):
        checker = "feature-map/scripts/check_map.py"
        document = self.repo / "docs/FEATURES.md"
        locales = self.repo / "locales"
        locales.mkdir()
        catalog = locales / "ko.json"
        labels = ['Delete "Draft"?', r'C:\tmp', '포맷', 'Ready']
        fields = ["UI strings", "Controls", "UI 문구", "컨트롤"]
        document.write_text("".join(
            f"- **{field}**: {json.dumps(label)}\n" for field, label in zip(fields, labels)
        ), encoding="utf-8")
        catalog.write_text(json.dumps({"screen": [None, {"labels": labels}, 2]}), encoding="utf-8-sig")
        self.assertEqual(self.run_check(checker, "locales").returncode, 0)

        catalog.write_text(json.dumps({"Ready": ["Already Ready", "Delete", "Draft"]}), encoding="utf-8")
        result = self.run_check(checker, "locales")
        self.assertEqual(result.returncode, 1)
        self.assertEqual(set(result.stdout.splitlines()), {f"MISSING-STRING {label}" for label in labels})

        (locales / "broken.json").write_text('{"status": "Ready"', encoding="utf-8")
        catalog.write_text(json.dumps(labels), encoding="utf-16")
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        (self.repo / ".gitignore").write_text("locales/ko.json\n", encoding="utf-8")
        self.assertEqual(self.run_check(checker, "locales").returncode, 1)
        subprocess.run(["git", "add", "-f", "locales/ko.json"], cwd=self.repo, check=True)
        self.assertEqual(self.run_check(checker, "locales").returncode, 0)
        catalog.write_text("[]", encoding="utf-8")
        self.assertEqual(self.run_check(checker, "locales").returncode, 1)
        (locales / "ui.txt").write_text("\n".join(labels), encoding="utf-8")
        self.assertEqual(self.run_check(checker, "locales").returncode, 0)

    def test_feature_map_requires_standard_json_numbers_in_catalogs(self):
        document = self.repo / "docs/FEATURES.md"
        document.write_text('- **UI strings**: "Ready"\n', encoding="utf-8")
        catalog = self.repo / "labels.json"
        checker = "feature-map/scripts/check_map.py"
        for constant in ("NaN", "Infinity", "-Infinity"):
            with self.subTest(constant=constant):
                catalog.write_text('{"label":"Ready","data":[' + constant + ']}', encoding="utf-8")
                result = self.run_check(checker, catalog)
                self.assertEqual(result.returncode, 1)
                self.assertEqual(result.stdout.strip(), "MISSING-STRING Ready")
                catalog.write_text(json.dumps([constant]), encoding="utf-8")
                document.write_text(f'- **UI strings**: "{constant}"\n', encoding="utf-8")
                self.assertEqual(self.run_check(checker, catalog).returncode, 0)
                document.write_text('- **UI strings**: "Ready"\n', encoding="utf-8")
        for number in ("0", "1e5000", "1" + "0" * 5000):
            catalog.write_text('["Ready",' + number + ']', encoding="utf-8")
            self.assertEqual(self.run_check(checker, catalog).returncode, 0)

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
        document.write_text("## Rules\n" + first + "### `arch_Bad`\n", encoding="utf-8")
        result = self.run_check(checker)
        self.assertEqual(result.returncode, 1)
        self.assertIn("INVALID rule heading: ### `arch_Bad`", result.stdout)
        for empty in ("", "## Rules\n"):
            document.write_text(empty, encoding="utf-8")
            result = self.run_check(checker)
            self.assertEqual(result.returncode, 1)
            self.assertEqual(result.stdout.strip(), "No architecture rule headings found")
            self.assertFalse(result.stderr)

    def test_architecture_paths_with_spaces(self):
        document = self.repo / "docs/ARCHITECTURE.md"
        fields = ("Level", "Rule", "Why", "Evidence", "Exceptions", "Enforced by")
        rule = "### `arch-first`\n" + "".join(f"- **{key}**: example\n" for key in fields)
        document.write_text(rule.replace("**Evidence**: example",
                                         "**Evidence**: `source files/evidence note.py` · `rg def src/`")
                            + "| `source files/main view.py` |\n", encoding="utf-8")
        checker = "architecture-rules/scripts/check_rules.py"
        result = self.run_check(checker)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("MISSING source files/main view.py", result.stdout)
        self.assertIn("MISSING source files/evidence note.py", result.stdout)
        (self.repo / "source files/evidence note.py").touch()
        (self.repo / "source files/main view.py").touch()
        self.assertEqual(self.run_check(checker).returncode, 0)

    def test_architecture_distinguishes_lint_ids_from_file_citations(self):
        document = self.repo / "docs/ARCHITECTURE.md"
        document.write_text("### `arch-cycles`\n- **Level**: MUST\n- **Rule**: Avoid cycles.\n"
                            "- **Why**: Imports must resolve.\n"
                            "- **Evidence**: `entry.ts` · `./tools/check`\n"
                            "- **Exceptions**: `legacy.ts`\n- **Enforced by**: `import/no-cycle`\n",
                            encoding="utf-8")
        checker = "architecture-rules/scripts/check_rules.py"
        result = self.run_check(checker)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stdout.splitlines(), ["MISSING entry.ts", "MISSING legacy.ts"])
        document.write_text(document.read_text().replace("`legacy.ts`", "\n  `Dockerfile`, `legacy`\n  `Procfile`, start `app/service`")
                            + "\n## Known violations\n\n| Path | Rule | Decision |\n|---|---|---|\n"
                            + "| `Makefile` | `arch-cycles` | accepted |\n")
        result = self.run_check(checker)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stdout.splitlines(), ["MISSING Dockerfile", "MISSING Makefile", "MISSING Procfile", "MISSING entry.ts"])
        for name in ("entry.ts", "Dockerfile", "Makefile", "Procfile"):
            (self.repo / name).touch()
        self.assertEqual(self.run_check(checker).returncode, 0)

        current = document.read_text()
        for legacy in ("`Dockerfile`, `no-second-file`, reason", "test files `missing.ts`, `other.ts`"):
            document.write_text(current.replace("`Dockerfile`, `legacy`", legacy))
            result = self.run_check(checker)
            self.assertEqual(result.returncode, 1)
            self.assertRegex(result.stdout, r"EXCEPTIONS line [0-9]+: write one `path`")
        document.write_text(current.replace("Exceptions**: \n  `Dockerfile`, `legacy`",
                                            "Exceptions**: `Dockerfile`, `another.ts`"))
        result = self.run_check(checker)
        self.assertEqual(result.returncode, 1)
        self.assertIn("EXCEPTIONS line", result.stdout)
        paths = ("app/items/[id]/page.tsx", "app/[...slug]/route.ts")
        document.write_text(current.replace("Dockerfile", paths[0]).replace("Makefile", paths[1]))
        result = self.run_check(checker)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(set(result.stdout.splitlines()), {f"MISSING {path}" for path in paths})
        for path in paths:
            target = self.repo / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.touch()
        self.assertEqual(self.run_check(checker).returncode, 0)

    def test_feature_exact_spelling_and_nonempty_pitfall_evidence(self):
        document = self.repo / "docs/FEATURES.md"
        (self.repo / "src").mkdir()
        (self.repo / "src/View.ts").touch()
        checker = "feature-map/scripts/check_map.py"
        for label, source in (("Pitfalls", "source"), ("함정", "근거")):
            with self.subTest(label=label):
                document.write_text(f"- UI: `sRc/View.ts`\n- UI: `src/view.ts`\n"
                                    f"- **{label}**: symptom → cause, {source}:  \t\n", encoding="utf-8")
                result = self.run_check(checker, "src")
                self.assertEqual(result.returncode, 1)
                self.assertIn("MISSING sRc/View.ts", result.stdout)
                self.assertIn("MISSING src/view.ts", result.stdout)
                self.assertIn("NO-CAUSE", result.stdout)
                document.write_text(f"- UI: `src/View.ts`\n"
                                    f"- **{label}**: symptom → cause, {source}: `src/View.ts`\n",
                                    encoding="utf-8")
                self.assertEqual(self.run_check(checker, "src").returncode, 0)

    def test_pr_template_lookup_at_the_target_revision(self):
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        templates = set()
        for directory in ("", "docs", ".github"):
            for name in ("pull_request_template.md", "PULL_REQUEST_TEMPLATE/change.md"):
                path = Path(directory) / name
                target = self.repo / path
                target.parent.mkdir(parents=True, exist_ok=True)
                target.touch()
                templates.add(path.as_posix())
        unrelated = self.repo / "example/pull_request_template.md"
        unrelated.parent.mkdir()
        unrelated.touch()
        subprocess.run(["git", "add", "."], cwd=self.repo, check=True)
        tree = subprocess.check_output(["git", "write-tree"], cwd=self.repo, text=True).strip()
        (self.repo / "pull_request_template.md").unlink()
        for name in ("SKILL.md", "SKILL-ko.md"):
            guide = (SKILLS / "pull-request" / name).read_text(encoding="utf-8")
            command = next(block.split("\n```", 1)[0] for block in guide.split("```bash\n")[1:]
                           if 'ls-tree -r --name-only "$DEFAULT_REF"' in block.split("\n```", 1)[0])
            for ref in (tree, "missing-template-ref"):
                with self.subTest(guide=name, ref=ref):
                    result = subprocess.run(["bash", "-c", command], cwd=self.repo,
                                            env={**os.environ, "DEFAULT_REF": ref},
                                            capture_output=True, text=True)
                    if ref == tree:
                        self.assertEqual(result.returncode, 0, result.stderr)
                        self.assertEqual(set(result.stdout.splitlines()), templates)
                    else:
                        self.assertNotEqual(result.returncode, 0)

    def test_feature_update_finds_tracked_and_untracked_routes(self):
        def git(*args):
            return subprocess.check_output(["git", *args], cwd=self.repo, text=True).strip()

        git("init", "-q")
        tracked = self.repo / "tracked.ts"
        tracked.touch()
        git("add", "tracked.ts")
        git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "initial")
        tracked.write_text("changed", encoding="utf-8")
        (self.repo / "new route.ts").touch()
        (self.repo / ".git/info/exclude").write_text("ignored.ts\n", encoding="utf-8")
        (self.repo / "ignored.ts").touch()
        for name in ("SKILL.md", "SKILL-ko.md"):
            guide = (SKILLS / "feature-map" / name).read_text(encoding="utf-8")
            for command, expected in (
                ("git diff --name-status -M <sha>", "M\ttracked.ts"),
                ("git ls-files --others --exclude-standard", "new route.ts"),
                ("git diff --name-status -M <sha>..<target_sha>", ""),
            ):
                with self.subTest(guide=name, command=command):
                    self.assertIn(f"`{command}`", guide)
                    self.assertEqual(git(*command.replace("<sha>", "HEAD").replace("<target_sha>", "HEAD").split()[1:]), expected)

    def test_feature_paths_and_all_listed_symbols(self):
        document = self.repo / "docs/FEATURES.md"
        document.write_text("- **Code path**: `Missing.ts`, `Second.ts`\n"
                            "- **Tests**: `Root.spec.ts`, `source files/my view.ts`\n"
                            "- UI: `Root.ts` → `first`, `second`\n"
                            "- UI: `src/Makefile` → `build`\n- Server: `Dockerfile`\n"
                            "| ID | File |\n|---|---|\n| `checkout` | `Procfile` |\n"
                            '- **UI strings**: "Open" → `screen.open`\n'
                            '- **Controls**: `"Open"` → `open`, `o` → `open`\n'
                            "Run `git show src/demo.ts` and request `GET /items/data.json`.\n",
                            encoding="utf-8")
        source = self.repo / "Root.ts"
        source.write_text("export const first = 'Open';", encoding="utf-8")
        checker = "feature-map/scripts/check_map.py"
        result = self.run_check(checker, source)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("MISSING Missing.ts", result.stdout)
        self.assertIn("MISSING Second.ts", result.stdout)
        self.assertIn("MISSING Root.spec.ts", result.stdout)
        self.assertIn("MISSING source files/my view.ts", result.stdout)
        self.assertIn("MISSING-SYMBOL Root.ts → second", result.stdout)
        self.assertIn("MISSING src/Makefile", result.stdout)
        self.assertIn("MISSING Dockerfile", result.stdout)
        self.assertIn("MISSING Procfile", result.stdout)
        (self.repo / "Procfile").touch()
        (self.repo / "Dockerfile").touch()
        makefile = self.repo / "src/Makefile"
        makefile.parent.mkdir()
        makefile.write_text("rebuild:", encoding="utf-8")
        self.assertIn("MISSING-SYMBOL src/Makefile → build", self.run_check(checker, source).stdout)
        makefile.write_text("build:", encoding="utf-8")
        (self.repo / "Missing.ts").touch()
        (self.repo / "Second.ts").touch()
        (self.repo / "Root.spec.ts").touch()
        (self.repo / "source files/my view.ts").touch()
        source.write_text("export const first = 'Open', second = 2;", encoding="utf-8")
        self.assertEqual(self.run_check(checker, source).returncode, 0)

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

    def test_feature_explicit_paths_and_table_symbols(self):
        checker = "feature-map/scripts/check_map.py"
        doc = self.repo / "docs/FEATURES.md"
        (self.repo / "ui.ts").write_text("const present = 1", encoding="utf-8")
        valid = ("| File | Detail |\n|---|---|\n| `ui.ts` → `present` | UI |\n"
                 "- **Where**: `/orders`\nSee `https://example.invalid/info`.\n")
        doc.write_text(valid + "Read `./Makefile`.\n- **Tests**: `/missing/t.ts`, `~/t.ts`\n",
                       encoding="utf-8")
        result = self.run_check(checker, ".")
        self.assertEqual(result.returncode, 1)
        self.assertEqual([line.split(" at ")[0] for line in result.stdout.splitlines()],
                         ["MISSING ./Makefile", "INVALID-PATH /missing/t.ts", "INVALID-PATH ~/t.ts"])
        (self.repo / "Makefile").touch()
        doc.write_text(valid + "Read `./Makefile`.\n", encoding="utf-8")
        self.assertEqual(self.run_check(checker, ".").returncode, 0)

    def test_feature_rejects_unfilled_file_citations(self):
        checker = "feature-map/scripts/check_map.py"
        doc = self.repo / "docs/FEATURES.md"
        doc.write_text("- **Tests**: `<path/to/test>`\n- UI: `<component>` → `render`\n"
                       "| File | Purpose |\n|---|---|\n| `src/<file>` | example |\n",
                       encoding="utf-8")
        result = self.run_check(checker, ".")
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stdout.count("PLACEHOLDER"), 3)
        doc.write_text("- **Tests**: `none`\n- UI: `docs/FEATURES.md`\n", encoding="utf-8")
        self.assertEqual(self.run_check(checker, ".").returncode, 0)

    def test_feature_checks_each_symbol_placeholder(self):
        doc = self.repo / "docs/FEATURES.md"
        (self.repo / "handler.ts").write_text("export function handle() {}", encoding="utf-8")
        for sequence, diagnostic in [
            ("`handle`", None),
            ("`missing`", "MISSING-SYMBOL"),
            ("`<symbol>`", "PLACEHOLDER-SYMBOL"),
            ("`handle`, `<심볼>`", "PLACEHOLDER-SYMBOL"),
        ]:
            with self.subTest(sequence=sequence):
                doc.write_text(f"- State / handler: `handler.ts` → {sequence}\n", encoding="utf-8")
                result = self.run_check("feature-map/scripts/check_map.py", ".")
                self.assertEqual(result.returncode, int(diagnostic is not None))
                if diagnostic:
                    self.assertIn(diagnostic, result.stdout)

    def test_feature_checks_unicode_symbol_lists_and_api_routes(self):
        doc = self.repo / "docs/FEATURES.md"
        source = self.repo / "handler.py"
        source.write_text("def 저장(): pass\ndef load(): pass\nvalue = '저장소'\n", encoding="utf-8")
        for symbols, issue in [
            ("`저장`, `load`", None),
            ("`저장`, `삭제`", "MISSING-SYMBOL handler.py → 삭제"),
            ("`load`, `삭제`", "MISSING-SYMBOL handler.py → 삭제"),
            ("`load`, `bad token`", "INVALID-SYMBOL handler.py → bad token"),
            ("`load`, `저`", "MISSING-SYMBOL handler.py → 저"),
        ]:
            with self.subTest(symbols=symbols):
                doc.write_text("- Where: `Add Source` → `Select File`\n"
                               "- API: `handler.py` → `POST /save`\n"
                               f"- State / handler: `handler.py` → {symbols}\n", encoding="utf-8")
                result = self.run_check("feature-map/scripts/check_map.py", ".")
                self.assertEqual(result.returncode, int(issue is not None), result.stdout)
                if issue:
                    self.assertEqual(result.stdout.strip(), f"{issue} at docs/FEATURES.md:3")

    def test_feature_searches_selected_submodule_sources(self):
        def git(cwd, *args):
            subprocess.run(["git", "-c", "protocol.file.allow=always", "-c", "user.name=Test",
                            "-c", "user.email=test@example.invalid", *args], cwd=cwd, check=True,
                           capture_output=True)

        with tempfile.TemporaryDirectory() as origin:
            git(origin, "init", "-q")
            (Path(origin) / "menu.ts").write_text("Nested action", encoding="utf-8")
            (Path(origin) / ".gitignore").write_text("ignored\n", encoding="utf-8")
            git(origin, "add", ".")
            git(origin, "commit", "-qm", "menu")
            git(self.repo, "init", "-q")
            git(self.repo, "submodule", "add", origin, "app/library")
        library = self.repo / "app/library"
        (library / "draft").write_text("Draft action", encoding="utf-8")
        (library / "ignored").write_text("Legacy action", encoding="utf-8")
        doc = self.repo / "docs/FEATURES.md"
        checker = "feature-map/scripts/check_map.py"
        for label, scope, status in (("Nested action", "app", 0), ("Draft action", "app", 0),
                                     ("Nested action", "app/library/menu.ts", 0),
                                     ("Legacy action", "app", 1), ("Draft action", "docs", 1)):
            with self.subTest(label=label, scope=scope):
                doc.write_text(f'- **UI strings**: "{label}"\n', encoding="utf-8")
                result = self.run_check(checker, scope)
                self.assertEqual(result.returncode, status, result.stderr + result.stdout)
        git(self.repo, "submodule", "deinit", "-f", "--", "app/library")
        for scope in ("app", "app/library/menu.ts"):
            unavailable = self.run_check(checker, scope)
            self.assertNotEqual(unavailable.returncode, 0)
            self.assertIn("UNINITIALIZED-SUBMODULE", unavailable.stderr)

    def test_feature_each_pitfall_requires_evidence(self):
        checker = "feature-map/scripts/check_map.py"
        doc = self.repo / "docs/FEATURES.md"
        for label, source in (("Pitfalls", "source"), ("함정", "근거")):
            pair = f"- **{label}**: a → b, {source}: `deadbee`; c → d"
            doc.write_text(pair + "\n", encoding="utf-8")
            self.assertEqual(self.run_check(checker, ".").returncode, 1)
            doc.write_text(pair + f", {source}: `cab0cab`\n", encoding="utf-8")
            self.assertEqual(self.run_check(checker, ".").returncode, 0)

            for item in (f"a → b, {source}: `<commit sha>`",
                         f"a → b, {source}: `deadbee`; c → d, {source}: `<commit sha>`"):
                doc.write_text(f"- **{label}**: {item}\n", encoding="utf-8")
                result = self.run_check(checker, ".")
                self.assertEqual(result.returncode, 1)
                self.assertIn("NO-CAUSE", result.stdout)

    def test_feature_pitfall_checks_only_the_evidence_citations(self):
        checker = "feature-map/scripts/check_map.py"
        doc = self.repo / "docs/FEATURES.md"
        (self.repo / "reader.py").write_text("def load(row): return row['id']\n", encoding="utf-8")
        for field, source in (("Pitfalls", "source"), ("함정", "근거")):
            first = f"`KeyError` → `load()` reads an absent key, {source}: `reader.py` → `load`"
            second = f"`error; detail` → `msg, {source}: tmp` in the log, {source}: "
            for value, diagnostic in [
                (first, None),
                (first + "; " + second + "`deadbee`", None),
                (first + "; " + second + "`reader.py` → `missing`", "MISSING-SYMBOL reader.py → missing"),
                (first + "; " + second + "`<commit sha>`", "NO-CAUSE"),
            ]:
                with self.subTest(field=field, value=value):
                    doc.write_text(f"- **{field}**: {value}\n", encoding="utf-8")
                    result = self.run_check(checker, ".")
                    self.assertEqual(result.returncode, int(diagnostic is not None), result.stdout)
                    if diagnostic:
                        self.assertEqual(len(result.stdout.splitlines()), 1, result.stdout)
                        self.assertIn(diagnostic, result.stdout)

    def test_feature_excludes_ignored_files_and_installed_dependencies(self):
        checker = "feature-map/scripts/check_map.py"
        doc = self.repo / "docs/FEATURES.md"
        doc.write_text('- **UI strings**: "Legacy"\n', encoding="utf-8")
        app = self.repo / "app"
        deps = app / "node_modules"
        deps.mkdir(parents=True)
        (deps / "old").write_text("Legacy", encoding="utf-8")
        self.assertEqual(self.run_check(checker, "app").returncode, 1)
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        (self.repo / ".gitignore").write_text("node_modules/\nignored/\n", encoding="utf-8")
        ignored = app / "ignored"
        ignored.mkdir()
        cache = ignored / "cache"
        cache.write_text("Legacy", encoding="utf-8")
        self.assertEqual(self.run_check(checker, "app").returncode, 1)
        subprocess.run(["git", "add", "-f", cache], cwd=self.repo, check=True)
        self.assertEqual(self.run_check(checker, "app").returncode, 0)
        cache.unlink()
        (app / "new").write_text("Legacy", encoding="utf-8")
        self.assertEqual(self.run_check(checker, "app").returncode, 0)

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
