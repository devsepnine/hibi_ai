---
description: Summarize recent git history into a QA handoff document with a plain-language change summary plus an executable QA checklist for non-developers.
argument-hint: "[range]"
allowed-tools: Read, Write, Grep, Glob, Bash
model: sonnet
effort: high
---

# QA Handoff

For merges in the requested range, compare the final merge tree with its first parent to identify the behavior that landed.
Thin entry point for handing finished development work to QA, planners, or CS.
Honor an explicit commit range or time window in `$ARGUMENTS`. For a branch name alone,
follow the skill's base selection procedure. For work just completed, use its known commits.
Otherwise fall back to the skill's default of the nearest tag reachable from HEAD to HEAD.
Read the diffs, not just commit subjects, and produce one document with two
halves: a summary in product vocabulary, and a checklist each item of which has
setup, reproduction steps, and an expected result. Compare previous and current
behavior, omit internal maintenance, and do not assign checklist priorities.
When an API contract changes, explain which values changed and where the product uses them.
When translations change, include exact keys, language-specific copy, screen usage, and verified update status.

How to invoke: run after a feature or release branch is done, or whenever
someone asks what changed and what should be tested. Answer a one-off question in the conversation. Ask for a destination only when the user requests a document to share or keep and has not specified where it goes.

Non-negotiable: never guess an expected result. Changes you cannot classify
from the diff go to developer follow-up. Omit changes with no externally observable
effect, while keeping negative-path checks for security and data integrity.

**The full method and document template live in the `qa-handoff` skill. Follow that as the source of truth.**
