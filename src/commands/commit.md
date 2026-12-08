---
description: Create a commit following project conventions and security rules
allowed-tools: Bash, Read, Grep
model: haiku
effort: low
---

Thin entry point for creating a commit. Invoke when the user explicitly asks to commit.

**Three non-negotiable reminders. They always apply and are never stripped:**
1. **Omit emojis and AI attribution.** Omit AI coauthor trailers and generation markers. Record human coauthors according to repository conventions.
2. **Commit ONLY when the user explicitly asks**. Never auto-commit after finishing work.
3. **Commit format.** Follow the repository’s contribution guidelines. Use the defaults and ticket rules in `commit-rules` where the repository leaves the format open.

If secrets are found, **stop the commit immediately** and specify the location.

**The full commit convention lives in the `commit-rules` skill. Follow that as the source of truth.**
