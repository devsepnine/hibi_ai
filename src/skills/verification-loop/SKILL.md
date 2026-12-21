---
name: verification-loop
description: Build, type, test, and security verification loop. Use before reporting completion or when a build or type check fails. 빌드 검증, 타입 체크, 테스트 실행, 검증 루프, 완료 전 검증.
---

# Verification Loop Skill

A comprehensive verification system for Claude Code sessions.

Phases 1 to 6 check the code and its tests.

**Check the actual artifact at completion.** Ensure Phase 7 covers the final artifact.

**Readiness requires evidence within scope.** Report `Overall: NOT READY` if a required check within the requested scope fails or remains inconclusive. When all required checks pass, report `Overall: PARTIAL` for a limited run such as `/verify quick`, `pre-commit`, or Continuous Mode. Report `Overall: READY` when full verification passes, including Phase 7.

## When to Use

Invoke this skill:
- After completing a feature or significant code change
- Before creating a PR
- When you want to ensure quality gates pass
- After refactoring

## Execution setup

Before running code, builds, tests, or development servers:

1. Discover `rundebugconfig` MCP tools. If available, call `list_configurations` to confirm the connection and find settings for the current project.
2. When connected, inspect a candidate with `get_configuration` to confirm its directory and command match the task. Check `list_sessions` before starting another run. Use an existing relevant session for logs or a running server.
3. Prefer `run_configuration` for a matching saved configuration when the tool is available. Read `read_session_output` and `list_sessions` for output, final status, and exit code. A returned session ID proves only that a session exists. For a server, check readiness and the requested behavior.
4. Missing tools can reflect the app's permission tier. Use the available read tools even when execution tools are absent. Do not bypass an explicit permission denial with shell execution.
5. If the MCP is unavailable, no configuration matches, or execution tools are absent, state the limitation and use an otherwise permitted shell command. Do not create or rewrite saved configurations just to run a check. If a start request has an uncertain outcome, check sessions before retrying or falling back to avoid duplicate processes.

Select commands from the project's documentation, manifest, and CI, then use the execution setup above. If the project has no corresponding step, record `N/A` with the reason and continue with applicable checks.

**Reuse applicable verification results.** Before running a check, identify the outcome it must prove and look for existing evidence. Count one run toward each requirement it directly verifies. Reuse a result when its artifact, exercised path and test environment still apply to the change. Rerun affected checks when changes to code, dependencies, configuration or test setup invalidate the evidence, or when a fresh run is required. Cite the original run when reporting reused results.

## Select the verification loop

This skill owns check selection and escalation. Use `tdd-workflow` to design cases, `coding-standards` to review the requested comparison, and `skill-improvement` to carry verified lessons forward.

**Choose a mode before running checks.** Name the outcome to prove, what changed since the last evidence, and the smallest reliable check. Use existing task or review notes to record selected checks, reused evidence and its validity, and the next escalation condition. Preserve checks explicitly required by the user or repository.

| Mode | When | Execution |
|------|------|-----------|
| `focused` | Reproducing a failure, testing a hypothesis, or checking an incremental edit | Run the smallest real reproduction and affected tests. A parser replay or isolated filesystem check may be the cheapest reliable verifier. Reuse evidence for unaffected outcomes. |
| `checkpoint` | The requested change is ready for completion or a required review gate | Run the applicable phases below at the required risk tier. Cover the final artifact, failure behavior and independent review required for the task. |

**Escalate on changed evidence.** A new shared contract, persistence or concurrency boundary, a contradicted assumption, or a local check that cannot distinguish correct from incorrect behavior calls for the relevant integration or real artifact check. Select the phases needed to resolve that uncertainty, then return to focused repair if it fails. Run the completion checkpoint once the candidate is stable. Risk tiers set the required depth; apply that depth at the relevant gate rather than treating every hypothesis as a new full run.

**Keep review scope and execution scope separate.** Preserve the full requested comparison and revisit affected consumers on each review pass. Choose commands by the outcomes the edit can invalidate. A local change can require a focused rerun while the rest of the full review retains valid evidence. A changed shared assumption reopens every conclusion that relied on it.

**Choose an independent reference.** When compatibility or parity is required, compare the same valid inputs with the supported existing implementation, a recorded real case, or another authoritative contract. Check final output and persisted effects, including after failure. Use isolated replay or authorized shadowing where appropriate, with duplicate external effects controlled. A local pass supplies evidence for that case; the checkpoint establishes the broader result.

**Return failures to the inner loop.** Group repeated failures by the violated contract and cause using existing review notes. Reuse a known issue when it explains the new observation. Keep a minimal regression for each independently breakable guarantee, then use `skill-improvement` for reusable rules or enforceable checks and their approved installation.

Focused success is progress toward the authorized task. Continue to its required checkpoint before claiming completion; a request limited to a focused check retains that limited scope. Apply the readiness rules above to the actual requested scope.

## Verification Phases

### Phase 1: Build

Run the project build when the artifact requires one. Resolve a failed build before running checks that depend on its output. For a Python CLI run directly from source, exercise its actual entry point.

### Phase 2: Type check

Use the checker and configuration the project provides, such as its TypeScript type check script or Rust's `cargo check`.

### Phase 3: Lint

Run the linters and formatters configured for the affected files.

### Phase 4: Test suite

Exercise the changed behavior with the repository's test runner. Record passed, failed, and skipped tests. When the project sets a coverage threshold, compare the measured result with that threshold.

### Phase 5: Security checks

Follow the data and permission boundaries affected by the change. Check input handling, credential exposure, and logs. Use the repository's scanner where available and select the relevant file types. Report paths only for potential secrets. If using a shell search, check which tool the name invokes and whether its file filters cover the intended paths. For a normal `rg` or `grep` search, exit code 1 means no matches and a value above 1 indicates an error.

### Phase 6: Diff Review

Read the changes between the requested base and target, including commits for a branch review. When local work is in scope, inspect the working tree and index against that base and read relevant untracked files.

Review each changed file for:
- Unintended changes
- Missing error handling
- Potential edge cases

Apply `coding-standards` → `references/review-checklist.md`, Failure paths in self-review and PR review. Record the relevant failure scenarios, evidence, and untested limits separately from success checks. Use `tdd-workflow` for test case design.

### Phase 7: Observe the Real Artifact

Exercise the changed behavior directly and read the result:

| Change | Check |
|--------|-------|
| CLI | Run the real command on a real input |
| UI | Walk the changed flow in the running app, using `/e2e`, the `run` skill, or browser automation |
| Parser / migration | Replay a saved real input and diff the output |
| Storage / config | Read back the value that was written |
| Performance | Compare before and after measurements on the same harness |
| Docs only | Re-read the diff as its reader would; run evals only when behavior-bearing text changed, such as skill, agent, or command prompts |

- Read the actual value, not a cached or derived representation such as a file mtime, an agent's self-report, or an old screenshot.
- When the changed flow has a reachable failure, exercise a representative failure as well as success and inspect the promised state after failure. Use isolated data and controlled dependencies. If this cannot be run, report `INCONCLUSIVE` and the missing evidence; explain `N/A` when no failure scenario applies.
- For a changed UI flow, exercise the normal path and each distinct user-visible failure state affected by the change. Verify the visible message, whether the action is enabled, and whether the request or state change occurred as expected. Exercise recovery when the UI offers it. Use the project's browser test setup. Use local mocks when a real external call falls outside the scope of verification. When real integration is in scope, verify it in the authorized test environment. Report which dependencies were mocked.
- **Check how overlapping UI states render.** When states can overlap on the same element, verify the combined result in each affected rendering path. Check ancestor opacity, overlays, clipping, or stacking when they can change what is visible or interactive. Use rendered bounds, hit testing, or screenshots at the affected viewport as appropriate.
- **Match design measurements to the rendered layer.** When verifying dimensions or offsets against a design, record its variant and the bounds used as the reference. Compare frame bounds with frame bounds and visible artwork with visible artwork. Measure the result in the running app.
- Capture the success screen and each error screen as soon as the assertions for that screen pass. Capture errors while the message and affected controls are visible, before correcting input, retrying, dismissing, or navigating. Use synthetic data, give files names that identify the scenario and browser, open the images to check that they show the intended state, and link them alongside the test results. Record any UI state you could not exercise or capture.
- When a check fails, suspect the observation method before the system.
- Prefer a script that re-runs the comparison over a one-time look; keep its output as the evidence.
- Never hand the user a check you could have run. If it truly cannot run here, for example with no device or no credentials, mark it `INCONCLUSIVE` and say what would settle it. `INCONCLUSIVE`, or a check run in a different environment than the one changed, is `NOT READY`.

## Output Format

When auditing a collection, record which items were inventoried, which contracts were checked together, and which behaviors were executed. For example, compile a caller against the interface its guide links to.

On a repeated review, revisit paths within the requested scope that earlier passes missed. Report the review as complete with no findings only when every consequential outcome in scope has supporting evidence and no defect remains. Identify any outcome that still lacks evidence. When available, consult Reviewer Actions in `coding-standards` for the full procedure.

For tier A or B or interacting conditions, `READY` requires a passing [review evidence check](../coding-standards/references/review-checklist.md#check-review-evidence) from `coding-standards`.

For a limited run that excludes Phase 7, record `Artifact: N/A` and state the scope. If Phase 7 is required but cannot be run, record `Artifact: INCONCLUSIVE` and identify the missing evidence.

Report the results for the requested scope. If a required check yields no result, record `INCONCLUSIVE` and the reason in that row. Use `N/A` for checks outside the scope or inapplicable to the project. Include counts only when measured.

```
VERIFICATION REPORT
==================

Mode:      [focused/checkpoint]
Build:     [PASS/FAIL/INCONCLUSIVE/N/A]
Types:     [PASS/FAIL/INCONCLUSIVE/N/A] (X errors)
Lint:      [PASS/FAIL/INCONCLUSIVE/N/A] (X warnings)
Tests:     [PASS/FAIL/INCONCLUSIVE/N/A] (passed, failed, skipped; coverage if measured)
Security:  [PASS/FAIL/INCONCLUSIVE/N/A] (X issues)
Diff:      [X files changed]
Artifact:  [PASS/FAIL/INCONCLUSIVE/N/A] (evidence or reason)
Failure paths: [PASS/FAIL/INCONCLUSIVE/N/A] (scenarios, state after failure, evidence or limits)
UI evidence: (links to success and failure screenshots when applicable)

Overall:   [READY/NOT READY/PARTIAL] for PR

Issues to Fix:
1. ...
2. ...
```

Label every claim in the report and the completion message as **measured**, meaning you ran it and saw the output, **inferred**, meaning it follows from something measured, or **guess**. Report inferred claims as inferred; only measured claims can carry the verdict.

## Continuous Mode

**Reassess evidence during long work.** After a meaningful edit, a new failure, or a periodic progress check, review what changed and select `focused` checks or a required `checkpoint`. Elapsed time alone does not invalidate a result. Reuse current evidence when code, inputs and environment remain applicable. The mode names describe check scope, not additional slash commands.

## Integration with Hooks

This skill complements PostToolUse hooks but provides deeper verification.
Hooks catch issues immediately; this skill provides comprehensive review.
