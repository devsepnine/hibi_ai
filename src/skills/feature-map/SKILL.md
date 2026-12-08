---
name: feature-map
description: Build a symptom-to-code feature map in docs/FEATURES.md, indexing screen areas, user words, and UI strings to files, tests, and pitfalls. Use when creating or refreshing one. 기능맵, 기능 지도, 증상으로 코드 찾기.
---

# Feature Map

Write `docs/FEATURES.md`: a lookup table that takes what a user or teammate
**says**: "something's off in the sidebar", "the deposit memo won't take my
typing", and lands an AI on the files that implement it, without a codebase
crawl first.

## Why this shape

Reports arrive in product vocabulary: where on the screen, what the label
said, what the user was trying to do. Code is organized by module. The gap
between the two is where an AI burns its first ten tool calls by grepping for
"sidebar", finding forty hits, reading the wrong ones. The map closes that gap
by indexing features the way people describe them: **by screen location, by
the words they use, and by the literal strings they see**.

That is what separates it from a codemap, which is owned by `doc-updater` and lives in `docs/CODEMAPS/`.
A codemap answers "how is this code organized?"; the feature map answers
"where does this complaint land?". Link the two; never copy one into the other.

The reader is an AI loading it on every vague report, so every line must earn
its tokens: paths and strings, not prose.

## Workflow

### 1. Preflight: new map or update

```bash
test -f docs/FEATURES.md && grep -m1 -E '^(Verified at|검증 시점)' docs/FEATURES.md
git rev-parse --verify --end-of-options "${target_ref:-HEAD}^{commit}"
find . -path ./node_modules -prune -o -iname 'FEATURES*.md' -print
```

- **Another `FEATURES.md` outside `docs/`**, such as a roadmap or a marketing list, is a
  different document. Leave it alone and say so in the header's `Note` line, so
  nobody merges the two later.
- **No map**: full build, steps 2 to 6.
- **Map exists**: update mode. See [Update mode](#update-mode).

Example phrases the user gives, such as "sidebar" or "deposit memo", illustrate the kind
of report, not a feature list. When the product has no such feature, say so in
the report; do not attach the word to an unrelated feature to make it fit.

### 2. Find features from the outside in

Start from what a user can see or invoke, not from the directory tree. The
tree reflects how developers split work, which is exactly the vocabulary users
do not have.

| Surface | Where it usually lives |
|---|---|
| Routes / screens | router config, `app/` or `pages/` dirs, navigation stacks |
| Persistent regions such as sidebar, header, tab bar, and modals | layout components, shell/frame files |
| Menus and nav items | nav config arrays, menu definitions |
| Visible copy | i18n resource files such as `locales/`, `*.json`, `*.po`, `*.arb`, and `strings.xml`, plus hard-coded JSX text |
| Errors and toasts | error-message constants, toast/notification calls |
| CLI / API products | command definitions, flag parsers, route handlers, error codes |

One feature = one thing a user would name as a unit, such as "deposit", "sidebar
favourites", or "login". Split when two parts break independently and users name
them differently; merge when users never tell them apart.

### 3. Trace each feature down to data

For each feature, follow the real call chain by reading code, from UI component →
event handler / state store → API client → server handler → persistence. Record
only the hops that exist: a client-only app stops at browser storage, a CLI may
have no UI hop. When no feature has a given hop, say it once in the header's
`Premises` line, such as "no server, all state is client-side", instead of leaving an
empty line under every entry. Stop where the chain enters shared
infrastructure such as the HTTP client or ORM base and note the shared dependency instead
of listing it under every feature.

Persistent state is where tracing most often stops short. Record **both** the
write and the read side, plus every bootstrap point that touches it before the
app mounts, such as an inline script in `index.html` / `app.html` or an `init()` called
from several components. A key or constant defined in two places is a pitfall
candidate: the two copies drift.

Every path and symbol you write must be confirmed in this run: the file opened,
or the symbol found by grep and read in context.

### 4. Harvest the vocabulary

This is the part that makes the map work. Collect four kinds of words per
feature and keep them apart, because they are used differently on lookup:

- **Literal UI strings**: exact label, button, placeholder, and error text as
  shipped, in double quotes, plus the identifier the code looks it up by: the
  key for key-based i18n, as in `deposit.memo.placeholder`, the source-language
  `msgid` for source-as-key libraries such as Lingui and gettext. Copy the complete text so readers can find it in the source or the decoded catalog. Hard-coded text with no translation
  entry is marked `(untranslated)`. For an interpolated string, copy the form
  the source code holds, as in `Step ${index + 1}/${total}`, not the compiled catalog
  form `Step {0}/{1}`. The catalog form greps only in the locale files.
  When users see a translated UI, add the translation they actually read,
  as in `"Format" · ko "포맷"`. Reporters quote the screen, not the source. Write each complete label as a JSON string, escaping embedded quotes and backslashes as in `"Delete \"Draft\"?"` and `"C:\\tmp"`.
- **Controls**: every button or input a user would name, with its label and the
  handler it calls, as in `"Copy"` → `copyHeader`. "The copy button does nothing" is
  among the most common reports, and it is unanswerable when the entry lists
  strings but not the control behind them. Labels carry the translation users
  see, like UI strings do.
- **Screen location**: the region a user would point at, such as "left sidebar",
  "top of the deposit form", and "settings → notifications".
- **User aliases**: how people actually say it: colloquial terms, the other
  language, as in `입금` / `deposit`, near-synonyms such as `충전` and `송금 메모`, and common
  misspellings. Aliases are inferred, so mark them as such; they are matched,
  not grepped.

When one alias fits several features, keep it on all of them and record the
collision in the alias index with an `(ambiguous)` marker. The lookup step
must ask or check both, not pick one at random. Only real collisions count: a
word belongs to a feature when a user of that feature would say it. After
writing the index, scan it for the same or near-identical word on different rows,
such as "한글 깨짐" / "한글 입력", and merge them into one `(ambiguous)` row.

Record expected-but-absent features too. When users will plausibly ask for
something the product does not have, such as a copy button on a screen that has none,
add an alias row `→ none; nearest: <feature-id>`, dropping `nearest` when nothing
comes close. Find them by comparing screens: a common control such as copy, download,
or clear that sibling screens have and one screen lacks gets a screen-scoped row,
for example `copy in the JSON editor → none; nearest: <feature-id>`. Without it, the lookup
opens the screen's entries one by one looking for a control that does not exist.

### 5. Record pitfalls only with evidence

A pitfall is a known failure point for that feature: IME composition swallowing
Korean input, a debounce that drops the last keystroke, a cache that serves a
stale balance. Write it as **symptom → cause**, as in "typing Korean in a cell drops
the last syllable → Enter handled before IME composition ends". A fact you
cannot phrase as a symptom, such as "render is debounced 300 ms", is a description,
not a pitfall. Each one cites one of two sources:

- **A past fix**: find candidates by commit subject, then open each one, because
  a subject match is not yet evidence:

  ```bash
  git log --no-merges --format='%h %s' -- "<file>" ... \
    | grep -iE '^[0-9a-f]+ (revert|(fix|hotfix)[(!: ])|버그|오류' | head -10
  git show --stat <sha>     # confirm it touched this feature's failure
  ```

  The filter favours recall. It matches the type at the start of the subject, such as `fix:`,
  `Fix x`, or git's own `Revert "…"`, or a Korean bug word anywhere, and
  `git show` does the precision. Match the subject, not the body: `--grep`
  searches whole messages, and in a Korean history nearly every body says `수정`. Pass the feature's files
  explicitly, since with an empty list the command searches the whole repo.
- **The code itself**: a comment, a guard, or a statement that produces the
  behavior, cited as `path` → `symbol`. Cite the statement that causes it; a
  behavior you would need to run the app to confirm is not a pitfall yet.

No source, no pitfall. An invented pitfall sends the next debugger down the
wrong path with the authority of documentation behind it.

### 6. Verify, then wire it in

From the repository root, run the bundled [feature map checker](scripts/check_map.py) with Python 3. Pass each directory containing code or translations as a separate argument, for example `src` and `public/locales` if both exist. Choose source directories so the map cannot match its own labels. Use repository-relative paths, including `./` for a root file mentioned in prose. The checker verifies the spelling and case of cited paths, checks every symbol in a comma-separated list against the cited file, and checks UI text and requires a source after each pitfall’s cause. Use the exact identifier from the source, including Unicode letters. The API hop can cite a method and route. Replace path, symbol and commit placeholders, then read the source or commit to confirm the cited behavior. A JSON catalog must parse as standard JSON before its values can verify a label. The checker compares the entire label with decoded string values, including those in nested objects and arrays. In Git, labels must occur in tracked files or nonignored new files under the selected roots. Apply those rules inside initialized submodules as well. Report an uninitialized selected submodule as unavailable for verification. Outside Git, the checker searches regular files under those roots, skipping `.git` and `node_modules` directories and symlinks. Select narrower roots to exclude other generated files or dependencies. Give each pitfall its own field or separate pitfalls with a semicolon. Put its commit or file and symbol after `source:`. The symptom and cause may quote error names and calls. On exit code zero, continue with the review below.

- A missing string is paraphrased or stale: fix it, do not keep it.
- Write paths in full from the repo root; a shortened path fails the check.
- Every user word in an entry's pitfalls, such as "align" or "copy", appears in the alias
  index on a row that lists that entry. Otherwise the pitfall is unreachable from
  the very report it describes.
- Every feature has at least one test path, or says `tests: none` explicitly,
  unless the repo has no tests at all, which the `Premises` line says once. The
  gap is information.
- Record `Verified at <sha> · <YYYY-MM-DD>` in the `docs/FEATURES.md` header, the **only** place the SHA lives. Entry
  files under `docs/features/` carry none; two SHAs drift apart, and update mode
  cannot tell which one to trust.

Then make sure an AI finds the map when a report comes in. Add a one-line
pointer to the project's root `AGENTS.md`, under whichever section covers
debugging, and create the file with that line when it does not exist. Keep the pointer in the root `AGENTS.md`. For Claude Code, check the Project instructions setting and which files actually load. Under the default setting, `CLAUDE.md`, `.claude/CLAUDE.md`, and `CLAUDE.local.md` in the working directory or its ancestors affect this choice. If the root `AGENTS.md` already loads, no import is needed. Otherwise import it from the project's loaded instructions using a path relative to the importing file. Use `@AGENTS.md` in the root `CLAUDE.md` or `@../AGENTS.md` in `.claude/CLAUDE.md`. If the session supports only Claude instructions and the project has no such file, create a root `CLAUDE.md` with the import. Check existing imports and symlinks first. Remove a duplicate pointer only after confirming the original loads. Report any setting that prevents project instructions from loading. [Claude Code instruction file selection](https://code.claude.com/docs/en/memory#when-claude-code-reads-agentsmd)

Report the change
in the reply:

```markdown
- Vague bug report, such as "X on the sidebar doesn't work"? Look it up in `docs/FEATURES.md` before searching the code.
```

Follow the project's review instructions after writing the map.

## Update mode

Set `target_ref` to the requested revision before preflight and resolve its commit ID once. The default HEAD anchors a working tree request. For a committed snapshot, open the source and check the generated map in a separate checkout of that exact commit. Only files present at that revision contribute to the map.

For the current working tree, run `git diff --name-status -M <sha>` from the repository root and include new files from `git ls-files --others --exclude-standard`. For a committed snapshot, compare only the requested commits with `git diff --name-status -M <sha>..<target_sha>`.

**Inspect submodule changes.** Enumerate gitlinks within the mapped scope at each repository level. The parent repository's ignore settings can hide module changes. Read the mode 160000 commit ID using `git ls-tree <sha> -- <module>` at the recorded baseline. For a committed snapshot, read the target gitlink the same way and compare those two commits inside the module. For a working tree request, run `git diff --name-status -M <base_gitlink>` and `git ls-files --others --exclude-standard` inside each initialized module. Prefix its results with its path, include them in the update and repeat for nested modules. Rediscover entries under added, removed or moved modules. To classify the source state, compare each module's current source against the gitlink in the commit being recorded and include untracked source. If a required module or commit is unavailable, report the blocked paths and retain the last verified header.

**Record the verified source state.** On creation and after each update, record `Source state: committed` in the header if the verified source matches the recorded commit. Use `Source state: working tree` if it includes uncommitted tracked changes or untracked source. On the next update, if the state is `working tree` or absent from an older header, rediscover screens and routes and reverify every entry, including pitfall evidence, even when the diff is empty. Reverted changes can disappear from the comparison.

- Entries whose files appear in the diff are suspect, so re-verify those. Renamed
  files, marked `R`, get their paths repointed, entries whose files were all deleted,
  marked `D`, are dropped, and new routes, screens, or UI strings become new entries.
- Do not rewrite an entry that still verifies. A rewrite of a correct entry
  only adds review noise.
- **Wide diff from a verified commit**, where most entries are suspect: run the step-6 checks over the whole
  map, and re-open pitfall evidence only where the cited file or commit is in
  the diff. Re-reading every pitfall when nothing under it moved is cost with
  no finding.
- **Recorded SHA unreachable**, as after a rebase or in a shallow clone: say so and re-verify
  every entry, rather than rebuilding silently.
- Report entries added, changed, and removed, then record the verified target commit ID in the header.

## Document template

Use `assets/feature-map-template.md`. Follow `technical-writing` → Artifact language
for the map's prose: default to the conversation's language and honor an explicitly requested language. Keep the template's headings and field labels in
English, because the checker reads them. A map written earlier with
Korean labels such as `검증 시점` still verifies, since the checks accept both.
Keep the section order: the header, holding the SHA and
optional `Premises` and `Note` lines, then the lookup protocol, which the AI reads before
anything else, then the two indexes, then the entries. Nothing else goes
between the header and the protocol.

**Size**: when the single file passes ~500 lines, keep `docs/FEATURES.md` as the
header, protocol, both indexes, and a feature list of `ID | purpose | file`, and
move entries out to `docs/features/<screen>.md`, with **one file per screen or
route** holding every entry on it. Line count decides, not feature count; the
cost being managed is what a lookup has to read. Group by screen because a
report names a screen and its entries are read together; a file per feature
leaves dozens of 15-line files and an extra open per lookup. The indexes stay in
one file because lookup scans them whole.

## Writing rules

- **IDs are stable kebab-case**, such as `deposit-memo`, so indexes and other docs can
  reference them across renames of the UI label.
- **Paths, not descriptions**: `src/features/deposit/MemoInput.tsx` beats
  "the memo input component".
- **One line per hop** in the code path; skip hops that are pure pass-through.
- **No line numbers**: they drift with every edit and nothing re-checks them.
  In a large file, name the symbol instead, as in `src/features/deposit/MemoInput.tsx` → `handleCompositionEnd`.
- **Unknowns stay unknown**: `tests: none` and `pitfalls: none` are honest; a
  guessed value is not.

## Related

| Need | Where |
|---|---|
| Structural codemap of modules and layers | `doc-updater` agent, `/update-codemaps` |
| What changed for QA in a git range | `qa-handoff` skill |
| Whether a module's dependencies are healthy | `dependency-design` skill |
