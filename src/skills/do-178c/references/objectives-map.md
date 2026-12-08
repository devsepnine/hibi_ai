# DO-178C to Harness Objectives Map

This is THE anti-duplication map. For each DO-178C process area it names the existing harness component that already owns the work, so the `do-178c` skill never restates it. The `do-178c` skill is a thin overlay: it cross-references the owners below and adds only four net-new items.

DO-178C groups work into processes: planning, development, verification, configuration management, and quality assurance, plus tool qualification under DO-330. The harness already implements most of these through existing skills, agents, and project instructions. The table below maps each DO-178C process area to its existing owner and states what, if anything, `do-178c` adds.

> Use the [classification guide](assurance-levels.md) to select the reviewer and verification tools for the current environment.

Action legend:
- `CROSS-REF`: the owner is sufficient; `do-178c` only points to it and may demand it explicitly for higher tiers.
- `EXTEND`: the owner exists but `do-178c` stretches its scope.
- `NEW`: no current owner; `do-178c` introduces this.

## Mapping Table

| DO-178C process / objective | Existing harness owner | `do-178c` action: CROSS-REF, EXTEND, or NEW |
|---|---|---|
| Planning, the 5 plans PSAC / SDP / SVP / SCMP / SQAP | Project requirements baseline and plan | CROSS-REF: one up-front spec per non-trivial task replaces the five-plan set; no separate plan documents |
| Requirements, HLR / LLR | Request or ticket and acceptance criteria + `eval-harness` | Record requirements in the project format, such as a Problem 1-Pager where adopted. Verify acceptance criteria with evals |
| Coding standards | `coding-standards` skill | CROSS-REF: that skill is the single source for naming, style, and code smells |
| Requirements-based testing, normal + robustness | `tdd-workflow` skill | CROSS-REF: additionally demand robustness and boundary cases explicitly, not just happy-path tests |
| Test coverage thresholds | `tdd-workflow` skill | CROSS-REF: defer to its percentages; never restate the numbers here |
| Structural coverage: statement / decision; MC/DC | none today | NEW: apply structural coverage by tier, with MC/DC recommended for A and required where the project specifies it |
| Verification: review / analysis / test; verification of verification | `verification-loop` skill + `code-reviewer` agent | CROSS-REF: plus a meta-check that tests are not tautological, which is verification of the verification |
| Bidirectional traceability | none today | NEW: link requirement to test to code, navigable in both directions |
| Independence of verification, reviewer != author | Project review instructions + `code-reviewer` agent | CROSS-REF: tier A requires human review and adds the assurance auditor where available |
| Configuration management / baselines | `commit-rules` skill + `pull-request` skill | CROSS-REF: commits and PRs are the baseline and change-control mechanism |
| Problem reporting | issue tracker / ticket scheme | CROSS-REF: tickets are the problem-report record; reference them in commits per `commit-rules` |
| SQA gate | Tier verification, project completion criteria, and any requested PR preparation | CROSS-REF: apply the QA sign-off criteria in Core Flow |
| Assurance levels, DAL | none today | NEW: the criticality/assurance tier dial, A through E |
| Derived requirements feedback | none today | NEW: review derived requirements with the owner and record accepted decisions in the baseline |
| Tool qualification, DO-330, for AI tools / checkers | `eval-harness` skill | CROSS-REF / EXTEND: eval the AI tools and checkers you rely on; treat a passing eval suite as the qualification evidence |

## The Four Net-New Items

Everything above is a pointer to an existing owner except these four, which the `do-178c` skill owns outright:

1. **Criticality / assurance tier dial, DAL A through E.** A single dial that sets how hard the existing gates push. It does not add new gates; it dials the rigor of `tdd-workflow`, `verification-loop`, `code-reviewer`, `assurance-auditor`, and `security-review` up or down by tier.

2. **Bidirectional traceability.** A navigable link from each requirement to its tests to its code, and back. No existing skill maintains this mapping.

3. **Structural-coverage discipline.** Use the coverage level in the [tier table](assurance-levels.md). MC/DC is an A-tier recommendation by default. When the project requires it, keep the criterion unverified until evidence shows each condition independently affects its decision or the requirements owner revises the criterion. Branch coverage alone cannot establish MC/DC. Actual coverage percentages live in `tdd-workflow`, not here.

4. **Derived-requirement feedback.** When implementation or testing surfaces a requirement that was not in the original spec, which is a derived requirement, feed it back into the spec and re-evaluate its criticality tier.
