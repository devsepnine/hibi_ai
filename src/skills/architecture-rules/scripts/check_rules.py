"""Check docs/ARCHITECTURE.md from the repository root."""

import re
import sys
from collections import defaultdict
from pathlib import Path

TABLE_SEPARATOR = re.compile(r"(?<!\\)\|")


def findings(text):
    paths = set()
    literal_paths = set()
    path_column = None
    current_field = None
    in_table = False
    for number, line in enumerate(text.splitlines(), 1):
        is_table_row = line.lstrip().startswith("|")
        if is_table_row and not in_table:
            cells = [cell.strip() for cell in TABLE_SEPARATOR.split(line.strip())[1:]]
            path_column = cells.index("Path") if "Path" in cells else None
        elif not is_table_row:
            path_column = None
        in_table = is_table_row
        field_match = re.match(r"^- \*\*([^*]+)\*\*:\s*(.*)$", line)
        if field_match:
            current_field, content = field_match.groups()
        elif line.startswith((" ", "\t")):
            content = line.strip()
        else:
            current_field = None
        if current_field == "Exceptions":
            entry = re.match(r"^(?:[-*]\s+)?`([^`<>]+)`(?=\s*(?:,|·|$))", content)
            if entry and entry[1] != "none":
                literal_paths.add(entry[1])
            # Older documents embedded path lists in prose. Their boundaries are ambiguous.
            trailing = content[entry.end():] if entry else ""
            next_literal = re.match(r"\s*,\s*`[^`]+`\s*(,|$)", trailing)
            legacy_list = next_literal and (field_match or next_literal[1] == ",")
            if legacy_list or (not entry and "`" in content and "<" not in content):
                yield f"EXCEPTIONS line {number}: write one `path`, reason per indented line"
            continue
        if current_field == "Enforced by":
            continue
        evidence = current_field == "Evidence"
        for citation in re.finditer(r"`([^`]+)`", line):
            path = citation[1].replace(r"\|", "|") if line.lstrip().startswith("|") else citation[1]
            before = line[:citation.start()].rstrip()
            if evidence and before.endswith("·"):
                continue
            field = line.startswith("- **")
            column = len(TABLE_SEPARATOR.findall(before)) - 1
            if path_column is not None:
                if column == path_column and "<" not in path and ">" not in path:
                    literal_paths.add(path)
                continue
            if "/" not in path:
                path_slot = evidence or before.endswith("|")
                if not path_slot or not re.fullmatch(r"[^<>`/]+\.[a-zA-Z0-9]{1,10}", path):
                    continue
            elif not re.fullmatch(r"[^<>/\s][^<>]*/[^<>]*", path):
                continue
            first_component = path.split("/", 1)[0]
            if " " in first_component and not (field or before.endswith("|") or not before
                                               or Path(first_component).is_dir()):
                continue
            paths.add(path)
    literals = literal_paths | {p for p in paths if not any(char in p for char in "*?{[")}
    for path in sorted(literals):
        if not Path(path).exists():
            yield f"MISSING {path}"

    required = ("Level", "Rule", "Why", "Evidence", "Exceptions", "Enforced by")
    seen = set()
    sections = re.split(r"^(#{1,3} .+)$", text, flags=re.MULTILINE)
    in_rules = False
    for heading, body in zip(sections[1::2], sections[2::2]):
        if not heading.startswith("### "):
            in_rules = heading.strip() == "## Rules"
            continue
        rule = re.fullmatch(r"### `(arch-[a-z0-9]+(?:-[a-z0-9]+)*)`\s*", heading)
        if in_rules and not rule:
            yield f"INVALID rule heading: {heading}"
        if not rule:
            continue
        name = rule[1]
        if name in seen:
            yield f"DUPLICATE {name}"
        seen.add(name)
        values = defaultdict(list)
        for field, value in re.findall(r"^- \*\*([^*\n]+)\*\*:([^\n]*(?:\n[ \t]+[^\n]*)*)", body, re.MULTILINE):
            values[field].append(value.strip())
        for field in required:
            entries = values[field]
            if len(entries) != 1:
                yield f"FIELD {name}: {field} occurs {len(entries)} times"
            elif not entries[0]:
                yield f"FIELD {name}: {field} is empty"
    if not seen:
        yield "No architecture rule headings found"


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        issues = list(findings(Path("docs/ARCHITECTURE.md").read_text(encoding="utf-8")))
    except (OSError, UnicodeError) as error:
        sys.exit(str(error))
    for issue in issues:
        print(issue)
    sys.exit(bool(issues))
