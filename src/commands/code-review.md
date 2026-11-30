---
description: Review security and quality across the requested change scope. Checks hardcoded secrets, input validation, injection risks, code style violations.
allowed-tools: Read, Grep, Bash, Glob
model: sonnet
effort: medium
---

# Code Review

Pass the user's requested comparison and requirements to the `code-reviewer` agent on every round. When the request is for uncommitted work, include tracked changes relative to HEAD and relevant untracked files. For a branch review, use the requested base and target, including local edits when in scope. Report findings by severity with the affected file, line, and suggested fix.

How to invoke: hand the task to the `code-reviewer` agent right after writing or modifying code. Block the commit if CRITICAL or HIGH issues are found.

Non-negotiable: never approve code with security vulnerabilities.

**Full review criteria live in the `coding-standards` skill, in references/review-checklist.md. Follow that as the source of truth.**
