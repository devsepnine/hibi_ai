---
description: Security review of a change against the 10-category checklist, covering secrets, input validation, injection, authn/authz, XSS, CSRF, rate limits, data exposure, blockchain/web3, dependencies
argument-hint: "[path|scope]"
allowed-tools: Read, Grep, Glob, Bash
model: sonnet
effort: high
---

# Security Review

Thin entry point for a security pass. Loads the `security-review` skill and audits the target named in `$ARGUMENTS`. With no argument, run `git status --porcelain=v1 -z --untracked-files=all` at the repository root to find staged, unstaged and nonignored untracked paths, including before the first commit. Inspect both staged and unstaged diffs and review untracked files as additions. Inspect deletions in the diff.

**Four non-negotiable guards. They always apply and are never stripped:**

1. **No hardcoded secrets**: API keys, passwords, tokens, DB strings in source, logs, or commit history. Mask values before scan output reaches the tool log. If a credential is found, stop and report its type and location.
2. **No user input concatenated** into SQL, shell, or HTML.
3. **No sensitive data logged**: passwords, tokens, full card numbers, PII, stack traces returned to clients.
4. **Authenticate AND authorize before every state change**: client-side validation is never sufficient on its own.

Report findings by severity, using CRITICAL / HIGH / MEDIUM / LOW, with `file:line`, the OWASP/CWE mapping, and the minimal fix. Never approve code with a CRITICAL or HIGH finding open.

This command is also the required A-tier sign-off in `/do-178c` for auth, payments, secrets, and input-handling changes.

**Full checklist, OWASP mapping, and required security tests live in the `security-review` skill. Follow that as the source of truth.**
