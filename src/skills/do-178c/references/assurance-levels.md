# Assurance Levels, DAL A to E: Classification Guide

The assurance tier is the master dial of the `do-178c` overlay. Set it once, and it tunes every existing gate: coverage depth, review independence, security sign-off, verification breadth. Everything else in the overlay follows from this one decision.

Classify by the **worst-case blast radius of failure**, never by effort, code size, or how hard the task felt. A three-line change to an auth check is Tier A; a 2,000-line dashboard refactor may be Tier C. Ask what breaks if the code is wrong and ships, not how much you typed.

> The table names Claude Code agents and commands. On Codex, a separate reviewing pass or a human reviewer performs the independent review, and `verification-loop` serves as `/verify`. Tier A always requires human review and also uses `assurance-auditor` where available. For tier B the auditor is recommended.

## Canonical Tier Table

| Tier | DO-178C | Failure impact | Examples | Required rigor, dialing existing gates |
|---|---|---|---|---|
| A | Catastrophic | Irreversible; data/money/security loss | auth, payments, crypto, DB migration/deletion | Max: requirements-based tests + decision/branch coverage, with MC/DC aspirational; bidirectional traceability; independent review + human review + `assurance-auditor` where available; `security-review` sign-off; full `verification-loop` |
| B | Hazardous | Major breakage, hard to reverse | core business logic, public API contracts, persistent state | High: decision/branch coverage; traceability matrix; independent `code-reviewer`, with `assurance-auditor` recommended; full `verification-loop` |
| C | Major | Degraded UX, recoverable | internal features, dashboards, non-critical endpoints | Standard: baseline coverage, see `tdd-workflow`; `code-reviewer`; `/verify` |
| D | Minor | Cosmetic, easily fixed | logging, copy, styling | Light: lint/type-check; review optional |
| E | No effect | Throwaway/experimental | scratch scripts, spikes | None required |

## How to Classify

A short decision procedure:

1. Ask: **"What is the worst thing that happens if this is wrong and ships?"**
2. Map that severity to a tier:
   - Irreversible loss of data, money, or security posture → **A**
   - Major breakage that is hard to reverse → **B**
   - Degraded but recoverable user experience → **C**
   - Cosmetic, trivially fixable → **D**
   - No user-visible effect; throwaway → **E**
3. **When uncertain, round up one tier.** The cost of over-assuring a C as a B is small; the cost of under-assuring an A as a C is the failure mode the overlay exists to prevent.
4. **Reclassify if scope changes mid-task.** If a "dashboard tweak" grows to touch the auth path, stop and re-tier. The new gates apply to the whole change.

For tiers A and B, use `dependency-design` to check how coupling affects the impact of a failure.

## Declaring the Tier

State the tier at task start so reviewers know which gate set to check:

- In the **plan**, meaning the `Problem 1-Pager` from `CLAUDE.md` section 1, for tasks that warrant planning.
- In the **PR description**, see `pull-request`, so reviewers verify the right gates ran.
- In the **commit context**, see `commit-rules`, for the baseline record.

Record the tier, who performed the review and the results of the required checks.
