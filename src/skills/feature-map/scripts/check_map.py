"""Check feature map citations and labels against the supplied source roots."""

import argparse
import json
import mmap
import os
import re
import subprocess
import sys
from pathlib import Path, PureWindowsPath

LABEL_START = re.compile(r'"|`+')
TABLE_SEPARATOR = re.compile(r"(?<!\\)\|")
FILE_PATH = re.compile(r"[^/`<>\s][^`<>\n]*\.[A-Za-z0-9]{1,10}")
FILE_SLOT = re.compile(
    r"^(?:-\s*)?(?:\*\*)?(?:Code path|코드 경로|UI|State / handler|상태 / 핸들러|API|Server|서버|"
    r"Tests?|테스트|Shares|Source|File)(?:\*\*)?:\s*(?:`[^`]+`\s*,\s*)*$", re.I,
)
FIRST_SYMBOL = re.compile(r"\s*→\s*`([^`\n]*)`")
NEXT_SYMBOL = re.compile(r"\s*,\s*`([^`\n]*)`")
NAVIGATION_FIELD = re.compile(r"^(?:-\s*)?(?:\*\*)?(?:Where|위치|Aliases|별칭|Related|관련)(?:\*\*)?:", re.I)
API_FIELD = re.compile(r"^(?:-\s*)?(?:\*\*)?API(?:\*\*)?:", re.I)
HTTP_ROUTE = re.compile(r"[A-Z]+\s+/\S*")
PITFALL = re.compile(r"\s*(?:`[^`]*`|[^`→])+? → (?:`[^`]*`|[^`])+, (?:source|근거):\s+(\S.*)")


def linked_symbols(line, start):
    match = FIRST_SYMBOL.match(line, start)
    names = []
    while match:
        name = match[1]
        # Another file citation can follow a symbol list on the same line.
        if names and (FIRST_SYMBOL.match(line, match.end()) or
                      ("/" in name and FILE_PATH.fullmatch(name))):
            break
        names.append(name)
        start = match.end()
        match = NEXT_SYMBOL.match(line, start)
    return names, start


def contains_symbol(source, symbol):
    for match in re.finditer(re.escape(symbol), source):
        before = source[max(0, match.start() - 1):match.start()]
        after = source[match.end():match.end() + 1]
        if not any(char and ("a" + char.replace("$", "_")).isidentifier() for char in (before, after)):
            return True
    return False


def has_exact_spelling(path):
    for parent in path.parents:
        if path.name != ".." and not any(entry.name == path.name for entry in parent.iterdir()):
            return False
        path = parent
    return True


def check_citations(line, location, file_columns=()):
    issues = []
    consumed = 0
    for citation in re.finditer(r"`([^`]+)`", line):
        if citation.start() < consumed:
            continue
        path = citation[1].replace(r"\|", "|") if line.lstrip().startswith("|") else citation[1]
        before = line[:citation.start()].strip()
        symbols = []
        if not NAVIGATION_FIELD.match(line.strip()):
            symbols, consumed = linked_symbols(line, citation.end())
        file_slot = FILE_SLOT.fullmatch(before) or (len(TABLE_SEPARATOR.findall(before)) in file_columns)
        if path.startswith(("/", "~/")) or PureWindowsPath(path).drive or "://" in path or ".." in Path(path).parts:
            if file_slot or symbols:
                issues.append(f"INVALID-PATH {path} at {location}")
            continue
        if re.search(r"<[^>]+>", path):
            if file_slot or symbols:
                issues.append(f"PLACEHOLDER {path} at {location}")
            continue
        if not symbols and not file_slot and not path.startswith("./"):
            if not FILE_PATH.fullmatch(path):
                continue
            first_component = path.split("/", 1)[0]
            if "/" not in path or " " in first_component:
                continue
        if file_slot and path == "none" and not symbols:
            continue
        cited = Path(path)
        if not cited.is_file() or not has_exact_spelling(cited):
            issues.append(f"MISSING {path} at {location}")
            continue
        if symbols:
            source = cited.read_text(encoding="utf-8", errors="replace")
            for symbol in symbols:
                if symbol.startswith("<"):
                    issues.append(f"PLACEHOLDER-SYMBOL {path} → {symbol} at {location}")
                    continue
                if API_FIELD.match(line.strip()) and HTTP_ROUTE.fullmatch(symbol):
                    continue
                if not symbol.replace("$", "_").isidentifier():
                    issues.append(f"INVALID-SYMBOL {path} → {symbol} at {location}")
                elif not contains_symbol(source, symbol):
                    issues.append(f"MISSING-SYMBOL {path} → {symbol} at {location}")
    return issues


def field_labels(value):
    decoder = json.JSONDecoder()
    position = 0
    while match := LABEL_START.search(value, position):
        marker = match[0]
        if marker.startswith("`"):
            end = value.find(marker, match.end())
            if end < 0:
                raise ValueError("unclosed code span")
            span = value[match.end():end].strip()
            if span.startswith('"'):
                yield from field_labels(span)
            position = end + len(marker)
        else:
            label, position = decoder.raw_decode(value, match.start())
            suffix = value[position:].lstrip()
            if suffix and not suffix.startswith((",", "→", "·", ";", "(untranslated)", "(번역 없음)")):
                raise ValueError("expected a separator after the quoted label")
            yield label


def check_document(document, labels):
    issues = []
    file_columns = set()
    in_table = False
    for number, line in enumerate(document.read_text(encoding="utf-8").splitlines(), 1):
        location = f"{document}:{number}"
        is_table_row = line.lstrip().startswith("|")
        if is_table_row and not in_table:
            headings = TABLE_SEPARATOR.split(line.strip())[1:]
            file_columns = {i for i, heading in enumerate(headings, 1)
                            if heading.strip().casefold() in {"file", "path", "파일", "경로"}}
        in_table = is_table_row
        if re.match(r"^- \*\*(UI strings|Controls|UI 문구|컨트롤)\*\*:", line):
            try:
                labels.update(field_labels(line.split(":", 1)[1]))
            except ValueError as error:
                issues.append(f"INVALID-LABEL {location}: {error}")
            continue
        if re.match(r"^- \*\*(Pitfalls|함정)\*\*:", line):
            value = line.split(":", 1)[1].strip()
            if value == "none":
                continue
            for item in re.split(r";(?=(?:[^`]*`[^`]*`)*[^`]*$)", value):
                evidence = PITFALL.fullmatch(item)
                if not evidence or re.search(r"<[^<>]+>", evidence[1]):
                    issues.append(f"NO-CAUSE {location}")
                    continue
                issues.extend(check_citations(evidence[1], location))
            continue
        issues.extend(check_citations(line, location, file_columns if in_table else ()))
    return issues


def raise_walk_error(error):
    raise error


def git_entries(repository, *arguments):
    result = subprocess.run(
        ["git", "-C", repository, "--literal-pathspecs", "ls-files", "-z", *arguments],
        capture_output=True,
    )
    if result.returncode:
        raise OSError(result.stderr.decode(errors="replace").strip() or "git ls-files failed")
    return [entry for entry in result.stdout.split(b"\0") if entry]


def git_source_files(repository, roots):
    selected = []
    modules = set()
    for entry in git_entries(repository, "--stage"):
        fields, name = entry.split(b"\t", 1)
        path = repository / os.fsdecode(name)
        under_root = any(path.is_relative_to(root) for root in roots)
        if fields.startswith(b"160000 "):
            if under_root or any(root.is_relative_to(path) for root in roots):
                modules.add(path)
        elif under_root:
            selected.append(path)

    for module in sorted(modules):
        if module.is_symlink() or not (module / ".git").exists():
            raise OSError(f"UNINITIALIZED-SUBMODULE {module}")
        nested_roots = [root for root in roots if root.is_relative_to(module)]
        if any(module.is_relative_to(root) for root in roots):
            nested_roots = [module]
        yield from git_source_files(module, nested_roots)

    # Git rejects a superproject pathspec that points inside a submodule.
    own_roots = [root for root in roots if not any(root.is_relative_to(module) for module in modules)]
    if own_roots:
        names = git_entries(repository, "--others", "--exclude-standard", "--",
                            *(root.relative_to(repository) for root in own_roots))
        selected.extend(repository / os.fsdecode(name) for name in names)
    for path in selected:
        if path.is_file() and not path.is_symlink():
            yield path


def source_files(roots):
    cwd = Path.cwd()
    if any((parent / ".git").exists() for parent in (cwd, *cwd.parents)):
        selected = [Path(os.path.abspath(root)) for root in roots]
        if any(not root.is_relative_to(cwd) for root in selected):
            raise OSError("Source paths must be inside the repository")
        yield from git_source_files(cwd, selected)
        return
    for root in roots:
        if root.is_symlink() or any(part in {".git", "node_modules"} for part in root.parts):
            continue
        if root.is_file():
            yield root
            continue
        for directory, directories, files in os.walk(root, onerror=raise_walk_error):
            directories[:] = [name for name in directories if name not in {".git", "node_modules"}]
            for name in files:
                path = Path(directory) / name
                if path.is_file() and not path.is_symlink():
                    yield path


def reject_json_constant(token):
    raise ValueError(f"Invalid JSON number: {token}")


def catalog_strings(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for child in value.values():
            yield from catalog_strings(child)
    elif isinstance(value, list):
        for child in value:
            yield from catalog_strings(child)


def missing_labels(roots, labels, documents):
    remaining = {label: label.encode() for label in labels}
    excluded = {path.resolve() for path in documents}
    for path in source_files(roots):
        if not remaining:
            continue
        if path.resolve() in excluded or not path.stat().st_size:
            continue
        with path.open("rb") as source:
            if path.suffix.lower() == ".json":
                try:
                    # Only strings are evidence. Keep valid numbers independent of numeric conversion limits.
                    catalog = json.load(source, parse_constant=reject_json_constant,
                                        parse_int=lambda _: None, parse_float=lambda _: None)
                except ValueError:
                    continue
                for value in catalog_strings(catalog):
                    remaining.pop(value, None)
            else:
                with mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as data:
                    remaining = {label: raw for label, raw in remaining.items() if data.find(raw) < 0}
    return sorted(remaining)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source_roots", nargs="+", type=Path)
    roots = parser.parse_args().source_roots
    labels = set()
    docs = Path("docs")
    documents = [docs / "FEATURES.md", *sorted((docs / "features").glob("*.md"))]
    issues = []
    for document in documents:
        issues.extend(check_document(document, labels))
    issues.extend(f"MISSING-STRING {label}" for label in missing_labels(roots, labels, documents))
    for root in roots:
        if not root.is_dir() and not root.is_file():
            parser.error(f"Missing source path: {root}")
    for issue in issues:
        print(issue)
    return bool(issues)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        sys.exit(main())
    except (OSError, UnicodeError) as error:
        sys.exit(str(error))
