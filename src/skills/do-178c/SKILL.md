---
name: do-178c
description: "DO-178C assurance: risk tiers, derived requirements, traceability, independent verification, structural coverage. Use to decide a change's required rigor and verifier. 안전필수, 리스크 등급, 파생 요구사항, 독립 검증, safety-critical."
---

# DO-178C Assurance Methodology

DO-178C is an avionics software certification standard, but three of its principles transfer cleanly to any development: rigor should scale to the risk a change carries, every requirement should trace both ways to the code and tests that satisfy it, and the person who verifies work should not be the person who built it. This skill steals those transferable principles and applies them pragmatically. It does not import certification paperwork or avionics procedure.

This harness already owns most of the gates these principles imply: tests and coverage, the verification loop, the independent review gate, coupling rules, and security sign-off all live in existing skills. So this skill is a thin overlay. It adds only four net-new things: the criticality/assurance tier dial, bidirectional traceability, structural-coverage discipline, and derived-requirement feedback. It delegates everything else by cross-reference.

## When to Use

- A change is safety-critical or has a high blast radius, such as auth, payments, crypto, data migration, persistent state, or public API contracts.
- You need to assign an assurance level to a piece of work and dial its rigor accordingly.
- You need traceability between requirements, code, and tests, forward or backward.
- You are auditing whether the verification rigor matches the risk.

D/E-tier work, meaning cosmetic, throwaway, or experimental, can skip this skill because the overhead is not justified.

## Delegates To: DRY

This skill restates nothing the harness already owns. It points at the SSOT and adds only the tier-scaling on top.

| DO-178C concern | Owned by, the existing SSOT | This skill adds |
|---|---|---|
| Requirements baseline | Project requirements and acceptance criteria + `eval-harness` | Tier-gated baseline before A/B work |
| Requirements-based tests | `tdd-workflow` | Trace each test to a requirement |
| Coverage thresholds | `tdd-workflow` | Structural-coverage discipline per tier |
| Verification activity | `verification-loop` | Scale which checks run by tier |
| Independent review | Project review instructions + `code-reviewer` | `assurance-auditor` + human gate for A-tier; Codex substitution is in Core Flow step 6 |
| Coupling / dependency direction | `dependency-design` | Tighter scrutiny at A/B |
| Security sign-off | `security-review` | Mandatory for A-tier |
| Configuration management / baselines | `commit-rules` + `pull-request` | Trace key on commits/PRs |

The full objective-to-owner map is in `references/objectives-map.md`.

## Core Flow

1. **Classify the assurance level, A to E.** Judge failure impact and blast radius, then assign a tier. The tier is the master dial for every later step. See `references/assurance-levels.md`.
2. **Establish the requirements baseline.** For A/B work, record the requirements and acceptance criteria from the request or ticket before implementation. Use the plan format required by the applicable project instructions. See `eval-harness` for acceptance evals.
3. **Implement; surface derived requirements.** As you build, any behavior introduced below the spec, such as a retry, a cache, a default, or an error code, is a derived requirement. Surface it, do not bury it. See Derived-Requirement Feedback below.
4. **Build the trace matrix for tiers A and B.** Link every requirement forward to its code and tests, and every changed unit backward to a requirement. Flag orphans. See `references/traceability.md`.
5. **Run tier-scaled verification.** Use `verification-loop` for the checks required by the selected tier and project. Use `tdd-workflow` for applicable tests and coverage thresholds. See Structural Coverage below.
6. **Get independent verification.** Follow the selected tier and project review requirements. Use `code-reviewer` where available, or a separate review against `coding-standards` → `references/review-checklist.md` or a human reviewer. For A and B, use the independent review mechanism defined in the classification guide. Tier A also requires human review and uses `assurance-auditor` where available.
7. **QA sign-off.** Complete the change when its tier requirements and the project's completion criteria are satisfied. If the project requires observing the changed behavior, exercise it and record the result before sign-off. A passing limited run covers only the checks it executed. Report any required check still pending. For tiers requiring full verification, confirm that `verification-loop` reports `READY`. Apply the `pull-request` checklist when preparing a PR is in scope.

## Assurance Levels

At the start of the change, use the impact of failure to select a tier from the [classification guide](references/assurance-levels.md). Apply that row’s testing, traceability, independent review, and security requirements.

## Structural Coverage

Structural coverage measures which parts of the code the tests actually exercised. It is a check on test completeness, not a substitute for requirements-based tests.

- **Statement coverage**: every statement executed at least once.
- **Decision/branch coverage**: every branch of every decision taken both ways, true and false.
- **MC/DC, short for Modified Condition/Decision Coverage**: each condition independently shown to affect the decision outcome. MC/DC is an A-tier recommendation by default. When the project requires it, keep the criterion unverified until evidence shows each condition independently affects its decision or the requirements owner revises the criterion. Branch coverage alone cannot establish MC/DC.

Check structural coverage at the level required by the selected tier. Use the thresholds in `tdd-workflow`.

Classify reachable required behavior without a covering test as `needs-test` and add a test for its outcome. Remove dead code that is unreachable and serves no requirement. For deliberately deactivated paths, such as a disabled feature, document the condition and the reason to retain them.

## Derived-Requirement Feedback

A derived requirement is behavior introduced below the spec: something the implementation needs that the requirements never stated. Common forms: a retry policy, a cache, a default value, an internal error code, a timeout.

Ask the requirements owner to review behavior introduced below the specification. Record accepted decisions in the requirements baseline. Reassess the tier if the decision changes the impact on money, security, or persistent state.

## Bidirectional Traceability

Traceability runs both ways. **Forward**: every requirement must have implementing code and a test that proves it; a gap means an unbuilt or untested requirement. **Backward**: every changed unit must trace to a requirement; an untraceable change is an orphan, meaning scope creep or a hidden derived requirement, and must be flagged.

Reuse the IDs the harness already produces as the trace key: ticket IDs from `commit-rules` and `pull-request`, eval names from `eval-harness`, and test names from `tdd-workflow`. Do not invent a parallel ID scheme. See `references/traceability.md`.

## Deep References

- `references/assurance-levels.md`: tier classification guide and worked examples.
- `references/traceability.md`: building and auditing the forward/backward trace.
- `references/objectives-map.md`: full DO-178C-objective-to-harness-owner map.

## Related Skills

Link to these; do not duplicate their content.

- `tdd-workflow`: requirements-based tests and coverage thresholds; owns the numbers.
- `verification-loop`: run the checks required for the tier and report their scope and results.
- `eval-harness`: acceptance evals that form the requirements baseline.
- `dependency-design`: coupling and dependency-direction scrutiny.
- `blast-radius`: pre-merge breakage hunt; its evidence-ladder floor scales with the tier.
- `security-review`: security sign-off, mandatory at A-tier.
- `commit-rules`: commit conventions; carries the trace key on commits.
- `pull-request`: pre-PR checklist and PR conventions.
- `assurance-auditor` agent / `/do-178c` command: independent assurance audit for A-tier work. Claude Code only; on Codex follow this skill directly with a separate reviewing pass.
