---
description: Find what a diff could break beyond itself before it merges, and verify the safety claim at the evidence level required for its tier.
argument-hint: "[file | symbol | PR number]"
allowed-tools: Read, Write, Grep, Glob, Bash, Agent
model: sonnet
effort: high
---

# Blast Radius

Review the file, symbol, or PR number in `$ARGUMENTS`. With no argument, review uncommitted changes including nonignored untracked files. For a clean checkout, use `git diff <base>...HEAD` with the PR target or the verified default branch of the repository. Ask for the base if neither is available.

Identify the fact the change depends on and meet the evidence floor for its tier in the `blast-radius` skill. Report `UNPROVEN` if the evidence falls short. Cite verified callers and APIs. Commit proof scripts only on request.

**The full method, evidence ladder, and report format live in the `blast-radius` skill. Follow that as the source of truth.**
