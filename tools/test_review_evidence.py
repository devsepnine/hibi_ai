"""Exercise the shipped review command with local plans and reports."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


CHECKER = Path(__file__).resolve().parents[1] / "src/skills/coding-standards/scripts/check_review.py"


class ReviewEvidenceTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.plan = {
            "base": "v1", "snapshot": "tree2", "reviewers": ["recovery"],
            "paths": {
                "file": {"basis": "producer", "ref": "export.py:20", "check": "runtime",
                         "expected": "Save denied once on failure", "changes": ["quota"]},
                "queue": {"basis": "contract", "ref": "jobs.yaml:53", "check": "trace",
                          "expected": "Expose rejection", "stable": "Immutable job receipt"},
            },
        }

    def invoke(self, *args):
        (self.root / "plan.json").write_text(json.dumps(self.plan))
        return subprocess.run([sys.executable, str(CHECKER), *args], cwd=self.root,
                              text=True, capture_output=True)

    def template(self):
        result = self.invoke("plan", "plan.json")
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)

    def check(self, report, snapshot="tree2"):
        (self.root / "report.json").write_text(json.dumps(report))
        return self.invoke("check", "plan.json", "report.json", "--base", "v1",
                           "--snapshot", snapshot)

    def complete(self):
        report = self.template()
        for key, row in report["rows"].items():
            row.update(status="observed", observed=f"Rejected once in {key}",
                       evidence=f"export.log#{key}")
        report["rows"]["queue/control"]["status"] = "traced"
        return report

    def test_generated_cases_require_both_orders_and_reviewer(self):
        report = self.template()
        self.assertEqual(set(report["rows"]), {
            "file/control", "file/quota/before", "file/quota/after",
            "queue/control", "review/recovery",
        })
        self.assertNotEqual(self.check(report).returncode, 0)
        self.assertEqual(self.check(self.complete()).returncode, 0)

    def test_missing_or_unverified_evidence_blocks_completion(self):
        for key in self.template()["rows"]:
            report = self.complete()
            del report["rows"][key]
            result = self.check(report)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(key, result.stderr)
        for update in ({"evidence": " "}, {"evidence": "all tests passed"},
                       {"observed": None}, {"status": "traced"},
                       {"status": "excluded"}, {"status": "open"}, {"status": "defect"},
                       {"status": "passed"}, {"status": "deferred"}):
            with self.subTest(update=update):
                report = self.complete()
                report["rows"]["file/control"].update(update)
                self.assertNotEqual(self.check(report).returncode, 0)

    def test_reject_stale_scope_and_plan_changes(self):
        report = self.complete()
        self.assertNotEqual(self.check(report, "tree3").returncode, 0)
        self.plan["paths"]["file"]["ref"] = "export.py:31"
        self.assertNotEqual(self.check(report).returncode, 0)
        self.plan["base"] = "another"
        self.assertNotEqual(self.check(self.complete()).returncode, 0)

    def test_plan_needs_a_real_basis_and_event_assessment(self):
        original = self.plan["paths"]["file"]
        for update in ({"basis": "mock"}, {"ref": ""}, {"changes": []},
                       {"changes": ["quota", "quota"]}, {"check": "unknown"}):
            with self.subTest(update=update):
                self.plan["paths"]["file"] = {**original, **update}
                result = self.invoke("plan", "plan.json")
                self.assertEqual(result.returncode, 2)
                self.assertIn("file", result.stderr)

    def test_unsupported_order_needs_evidence(self):
        report = self.complete()
        row = report["rows"]["file/quota/after"]
        row.update(status="excluded", observed="Quota locked until commit", evidence="")
        self.assertNotEqual(self.check(report).returncode, 0)
        row["evidence"] = "lock.py:42"
        self.assertEqual(self.check(report).returncode, 0)

    def test_malformed_or_surplus_rows_fail_closed(self):
        report = self.complete()
        report["rows"]["unplanned"] = {}
        self.assertNotEqual(self.check(report).returncode, 0)
        path = self.root / "plan.json"
        for text in ('{"paths":{},"paths":{}}', '[]', '{'):
            path.write_text(text)
            result = subprocess.run([sys.executable, str(CHECKER), "plan", str(path)],
                                    text=True, capture_output=True)
            self.assertEqual(result.returncode, 2)
            self.assertNotIn("Traceback", result.stderr)

    def test_individual_review_requires_no_reviewer_rows(self):
        self.plan["reviewers"] = []
        report = self.complete()
        self.assertFalse(any(key.startswith("review/") for key in report["rows"]))
        self.assertEqual(self.check(report).returncode, 0)

    def test_crossing_events_need_one_row_per_explicit_order(self):
        self.plan["paths"]["file"]["sequences"] = {
            "retry-first": "Retry, reject, refresh permissions",
            "refresh-first": "Refresh permissions, reject, retry",
        }
        report = self.complete()
        rows = report["rows"]
        self.assertIn("file/sequence/retry-first", rows)
        self.assertIn("file/sequence/refresh-first", rows)
        self.assertEqual(len(rows), 7)
        self.assertEqual(self.check(report).returncode, 0)
        del rows["file/sequence/refresh-first"]
        self.assertNotEqual(self.check(report).returncode, 0)

    def test_misspelled_scope_and_independent_votes_cannot_pass(self):
        self.plan["reviewers"] = ["recovery", "consumer"]
        report = self.complete()
        report["rows"]["review/consumer"] = report["rows"]["review/recovery"]
        self.assertNotEqual(self.check(report).returncode, 0)
        self.plan["paths"]["file"]["sequnces"] = {"late": "Reject, refresh, retry"}
        self.assertEqual(self.invoke("plan", "plan.json").returncode, 2)
