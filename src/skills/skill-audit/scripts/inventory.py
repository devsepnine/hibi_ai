"""List a skill catalog and locate matching instruction bodies and paragraphs."""

import argparse
import hashlib
import json
import os
import re
import stat
import sys
from collections import defaultdict
from itertools import groupby
from pathlib import Path


try:
    import yaml
    from markdown_it import MarkdownIt
    from markdown_it.rules_inline import emphasis
    from markdown_it.token import Token
except ModuleNotFoundError as error:
    if error.name not in {"markdown_it", "yaml"}:
        raise
    print("Install inventory dependencies with python3 -m pip install markdown-it-py PyYAML.", file=sys.stderr)
    sys.exit(2)


MARKDOWN = MarkdownIt("commonmark").enable("table")
TASK_MARKER = re.compile(r"^\[[ xX]\]\s+")
RULE_LABEL_END = re.compile(r"\.\*\*(?:\\(?=\n)|(?=\s))")
INLINE_WHITESPACE = re.compile(r"[ \t\r\n\f]+")


def track_emphasis_offsets(state, silent):
    start = state.pos
    if not emphasis.tokenize(state, silent):
        return False

    # Each marker has its own token before Markdown resolves the emphasis pairs.
    count = state.pos - start
    for offset, token in enumerate(state.tokens[-count:], start):
        token.meta["source_offset"] = offset
    return True


MARKDOWN.inline.ruler.at("emphasis", track_emphasis_offsets)


def fail_walk(error):
    raise error


def instruction_files(folder):
    yield folder / "SKILL.md"
    for name in ("references", "rules"):
        directory = folder / name
        try:
            directory.stat()
        except FileNotFoundError:
            continue
        for parent, subdirs, files in os.walk(directory, onerror=fail_walk):
            subdirs.sort()
            for filename in sorted(files):
                path = Path(parent) / filename
                if path.suffix != ".md" or not path.is_file():
                    continue
                if path.stem.endswith("-ko") and path.with_name(path.stem[:-3] + ".md").is_file():
                    continue
                yield path


def instruction_body(path):
    try:
        text = path.read_text(encoding="utf-8-sig")
    except UnicodeDecodeError as error:
        raise ValueError(f"{path} is not valid UTF-8: {error}") from error
    lines = text.splitlines(keepends=True)
    if lines and lines[0].rstrip() == "---":
        for index, line in enumerate(lines[1:], 1):
            if line.rstrip() == "---":
                try:
                    header = yaml.compose("".join(lines[1:index]), Loader=yaml.BaseLoader)
                except yaml.YAMLError:
                    break
                if isinstance(header, yaml.MappingNode):
                    return "".join(lines[index + 1:])
                break
    return text


def prose_paragraphs(tokens):
    for index, (opening, content) in enumerate(zip(tokens, tokens[1:])):
        if opening.type == "paragraph_open" and content.type == "inline":
            first_in_item = index > 0 and tokens[index - 1].type == "list_item_open"
            yield content, first_in_item


def wrapped_spelling(text):
    return " ".join(line.strip() for line in text.splitlines())


def instruction_digest(body, blocks):
    lines = body.split("\n")
    start = next(i for i, line in enumerate(lines) if line.strip(" \t"))
    end = len(lines)
    # Open HTML and fenced code can consume blank lines at the end of a file.
    literal_end = max((t.map[1] for t in blocks if t.type in {"fence", "html_block"}), default=0)
    while end > literal_end and not lines[end - 1].strip(" \t"):
        end -= 1
    return hashlib.sha256("\n".join(lines[start:end]).encode("utf-8")).hexdigest()


def preferred_spelling(spellings):
    return min(spellings, key=lambda text: (text.count("\n"), text))


def normalize_inline(tokens):
    # Inline HTML can set its own whitespace rules, including literal text.
    if any(token.type == "html_inline" for token in tokens):
        return tokens

    normalized = []
    for is_prose, group in groupby(tokens, key=lambda token: token.type in {"text", "softbreak"}):
        if is_prose:
            text = "".join(token.content if token.type == "text" else " " for token in group)
            normalized.append(Token("text", "", 0, content=INLINE_WHITESPACE.sub(" ", text)))
        else:
            normalized.extend(group)
    return normalized


def render_rule_text(tokens, env):
    return MARKDOWN.renderer.renderInline(normalize_inline(tokens), MARKDOWN.options, env)


def labeled_rule_body(inline, start):
    source = inline.content
    if not source.startswith("**", start):
        return None

    label_level = None
    for token in inline.children:
        if token.type == "strong_open" and token.meta["source_offset"] == start + 1:
            label_level = token.level
        elif token.type == "strong_close" and token.level == label_level:
            delimiter = RULE_LABEL_END.match(source, token.meta["source_offset"] - 1)
            if delimiter:
                return source[delimiter.end():].lstrip()
            break
    return None


def matching_rule_bodies(rule_variants, labeled_bodies):
    comparisons_by_display = defaultdict(list)
    for key, paragraphs in labeled_bodies.items():
        variants = rule_variants[key]
        if len(variants) > 1:
            files = tuple(sorted({path for variant in variants.values() for path in variant}))
            if len(files) > 1:
                paragraph = preferred_spelling(paragraphs)
                comparisons_by_display[paragraph, files].append(key)
    for (paragraph, files), comparisons in sorted(comparisons_by_display.items()):
        for rendered_body in sorted(comparisons):
            match = {"paragraph": paragraph, "files": list(files)}
            if len(comparisons) > 1:
                match["rendered_body"] = rendered_body
            yield match


def inventory(root):
    skills = []
    missing = []
    matches = defaultdict(list)
    paragraph_files = defaultdict(set)
    paragraph_spellings = defaultdict(set)
    rule_variants = defaultdict(lambda: defaultdict(set))
    labeled_bodies = defaultdict(set)
    for folder in sorted(root.iterdir()):
        if folder.name.startswith(".") or not folder.is_dir():
            continue
        try:
            has_entry = stat.S_ISREG((folder / "SKILL.md").stat().st_mode)
        except FileNotFoundError:
            has_entry = False
        if not has_entry:
            missing.append(folder.name)
            continue
        files = []
        for path in instruction_files(folder):
            relative = path.relative_to(root).as_posix()
            files.append(relative)
            body = instruction_body(path)
            if body.strip():
                env = {}
                blocks = MARKDOWN.parse(body, env)
                matches[instruction_digest(body, blocks)].append(relative)
                for inline, first_in_item in prose_paragraphs(blocks):
                    source = inline.content
                    rendered = render_rule_text(inline.children, env)
                    folded = wrapped_spelling(source)
                    paragraph = (folded, rendered)
                    paragraph_files[paragraph].add(relative)
                    display = source
                    if folded != source and render_rule_text(MARKDOWN.parseInline(folded, env)[0].children, env) == rendered:
                        display = folded
                    paragraph_spellings[paragraph].add(display)
                    text, task = TASK_MARKER.subn("", source, count=1) if first_in_item else (source, 0)
                    key = render_rule_text(MARKDOWN.parseInline(text, env)[0].children, env) if task else rendered
                    variant = (wrapped_spelling(text), key, bool(task))
                    rule_variants[key][variant].add(relative)
                    rule_body = labeled_rule_body(inline, len(source) - len(text))
                    if rule_body:
                        key = render_rule_text(MARKDOWN.parseInline(rule_body, env)[0].children, env)
                        labeled_bodies[key].add(rule_body)
                        rule_variants[key][variant].add(relative)
        skills.append({"folder": folder.name, "instruction_files": files})

    return {
        "skills": skills,
        "directories_without_entry": missing,
        "matching_bodies": sorted(paths for paths in matches.values() if len(paths) > 1),
        "matching_paragraphs": [
            {"paragraph": preferred_spelling(paragraph_spellings[paragraph]), "files": sorted(paths)}
            for paragraph, paths in sorted(paragraph_files.items())
            if len(paths) > 1
        ],
        "matching_rule_bodies": list(matching_rule_bodies(rule_variants, labeled_bodies)),
    }


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("catalog", type=Path, help="directory containing the skill folders")
    args = parser.parse_args()
    try:
        report = inventory(args.catalog)
    except (OSError, ValueError) as error:
        parser.exit(2, f"Could not inspect {args.catalog}: {error}\n")
    print(json.dumps(report, ensure_ascii=False, indent=2))
    if not report["skills"]:
        parser.exit(1, "No immediate skill folder with SKILL.md was found. Check the catalog path.\n")


if __name__ == "__main__":
    sys.exit(main())
