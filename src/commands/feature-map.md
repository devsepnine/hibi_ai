---
description: Build or refresh docs/FEATURES.md, a feature map indexed by screen region, user words, and literal UI strings, so a vague report lands on the right files.
argument-hint: "[update]"
allowed-tools: Read, Write, Edit, Grep, Glob, Bash
model: sonnet
effort: high
---

# Feature Map

Thin entry point for writing the project's symptom-to-code map. With no map,
build one from the user-facing surface inward; with an existing map, or when
`$ARGUMENTS` is `update`, read the source state from the header. Trace changed paths from a verified commit, including changes and untracked source inside mapped submodules. Reverify the whole map after a working tree baseline or when the state is missing. For a requested commit, compare and verify against that commit and record its SHA.

How to invoke: run once to bootstrap, then after features ship or UI copy
changes. The output is `docs/FEATURES.md`, split into `docs/features/` when it
grows. The lookup pointer goes into the project's root `AGENTS.md`, created if
missing. Check whether Claude Code loads it directly. If needed, import it from the loaded project instructions using a relative path.

Read each cited file, verify each UI string in source text or decoded values from valid JSON catalogs, and cite the evidence for each pitfall.

**The full method and document template live in the `feature-map` skill. Follow that as the source of truth.**
