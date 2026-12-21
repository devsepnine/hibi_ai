"""Generate required review rows and verify their evidence before sign-off."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import sys


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate key {key}")
        result[key] = value
    return result


def read_object(path):
    data = json.loads(Path(path).read_text(encoding="utf-8"), object_pairs_hook=unique_object)
    if not isinstance(data, dict):
        raise ValueError(f"{path} must contain an object")
    return data


def present(value):
    return isinstance(value, str) and value.strip().lower() not in {
        "", "-", "n/a", "none", "unknown", "todo", "tbd", "pending", "?"
    }


def citation(value):
    # Reports may cite private evidence by a local record ID and case anchor.
    return present(value) and bool(re.search(r"\S(?:#[^#\s]+|:[1-9]\d*)$", value.strip()))


def names(items, field):
    if not isinstance(items, list) or any(
        not present(item) or "/" in item or item.strip() != item for item in items
    ) or len(set(items)) != len(items):
        raise ValueError(f"{field} needs distinct names without slashes")
    return items


def required_rows(plan):
    if plan.keys() - {"base", "snapshot", "paths", "reviewers"}:
        raise ValueError("unknown review plan field")
    if not all(present(plan.get(k)) for k in ("base", "snapshot")):
        raise ValueError("supply base and snapshot")
    paths = plan.get("paths")
    if not isinstance(paths, dict) or not paths or "review" in paths:
        raise ValueError("supply paths and reserve review for independent assessments")

    rows = {}
    for key in names(list(paths), "paths"):
        path = paths[key]
        if (not isinstance(path, dict) or not citation(path.get("ref"))
                or not present(path.get("expected"))):
            raise ValueError(f"{key} needs a source reference and expected outcome")
        if path.keys() - {"basis", "ref", "expected", "check", "changes", "sequences", "stable"}:
            raise ValueError(f"{key} has an unknown path field")
        if path.get("basis") not in ("producer", "contract", "observation", "code"):
            raise ValueError(f"{key} needs a producer, contract, observation or local code basis")
        method = path.get("check")
        if method not in ("runtime", "trace"):
            raise ValueError(f"{key} needs a runtime or trace check")
        rows[f"{key}/control"] = method
        changes = names(path.get("changes", []), f"{key}.changes")
        sequences = path.get("sequences", {})
        if not isinstance(sequences, dict) or not all(map(present, sequences.values())):
            raise ValueError(f"{key} needs named event sequences with a description")
        if "sequence" in changes:
            raise ValueError(f"{key} change name 'sequence' is reserved")
        if bool(changes or sequences) == present(path.get("stable")):
            raise ValueError(f"{key} needs changes, sequences or a reason the context is stable")
        for change in changes:
            for order in ("before", "after"):
                rows[f"{key}/{change}/{order}"] = method
        for order in names(list(sequences), f"{key}.sequences"):
            rows[f"{key}/sequence/{order}"] = method

    for reviewer in names(plan.get("reviewers"), "reviewers"):
        rows[f"review/{reviewer}"] = "trace"
    return rows


def verify(rows, report):
    if not isinstance(report, dict):
        raise ValueError("missing rows object")
    gaps = [f"{key} is outside the plan" for key in sorted(report.keys() - rows.keys())]
    challenges = set()
    for key, method in rows.items():
        item = report.get(key)
        if not isinstance(item, dict):
            gaps.append(f"{key} is missing")
            continue
        status = item.get("status")
        if not present(item.get("observed")) or not citation(item.get("evidence")):
            gaps.append(f"{key} needs a result and evidence")
        elif key.startswith("review/"):
            challenge = " ".join(item["observed"].casefold().split())
            if challenge in challenges:
                gaps.append(f"{key} needs its own account of the assumption checked")
            challenges.add(challenge)
        if status == "observed" or (status == "traced" and method == "trace"):
            continue
        if status == "excluded" and key.count("/") == 2:
            continue
        gaps.append(f"{key} status {status!r} cannot close a {method} check")
    return gaps


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("plan").add_argument("plan")
    check = commands.add_parser("check")
    check.add_argument("plan")
    check.add_argument("report")
    check.add_argument("--base", required=True)
    check.add_argument("--snapshot", required=True)
    args = parser.parse_args()

    plan = read_object(args.plan)
    rows = required_rows(plan)
    plan_id = hashlib.sha256(json.dumps(plan, sort_keys=True).encode()).hexdigest()
    if args.action == "plan":
        template = {key: dict(status="open", observed="", evidence="") for key in rows}
        print(json.dumps(dict(plan_id=plan_id, rows=template), indent=2, ensure_ascii=False))
        return 0

    report = read_object(args.report)
    if (args.base, args.snapshot) != (plan["base"], plan["snapshot"]):
        raise ValueError("comparison changed, regenerate the plan and revalidate affected rows")
    if report.get("plan_id") != plan_id:
        raise ValueError("report does not match this plan")
    gaps = verify(rows, report.get("rows"))
    if gaps:
        print("\n".join(gaps), file=sys.stderr)
        return 1
    excluded = sum(item["status"] == "excluded" for item in report["rows"].values())
    print(f"Evidence recorded for {len(rows)} rows, {excluded} excluded, plan {plan_id}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError) as error:
        print(f"Cannot validate review evidence: {error}", file=sys.stderr)
        sys.exit(2)
