---
description: Promote a session-derived improvement into the distributed config as a reviewable PR by locating the upstream from the install manifest, gating candidates by blast radius, and opening the PR with its evidence.
argument-hint: "[topic]"
allowed-tools: Read, Write, Edit, Grep, Glob, Bash
model: sonnet
effort: high
---

# Upstream PR

Thin entry point for feeding what a session taught back into the config that
ships to other users. Resolve the upstream from `~/.hibi/install.json`, because a user
who only installed has no clone. Compare managed items with the installed revision for the selected CLI, gate each one, and prepare the change on `improve/<topic>`.

How to invoke: run when a session shows that a shipped rule, skill, agent, or
command should change, or when an improvement was applied locally and needs to
reach other users. `$ARGUMENTS`, when given, narrows the sweep to that topic.

Prepare the local changes and show the diff. Commit only when the user explicitly requests that commit. Before publishing, show the sanitized content and confirm the specific push and PR creation with the user.

**Load the `pull-request` skill first. It owns this path.** The full method, covering source resolution, candidate filtering, the four gates, and PR contents, is its `references/upstream-config.md`; follow that as the source of truth. The conventions it builds on are the skill's own §1 to §7: the title in §1, the body derived from the diff in §2, branch naming in §7.
