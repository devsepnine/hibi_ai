# Review Checklist

> Reference for the `coding-standards` skill. Emphasizes SOLID, Clean Code,
> Functionality, Consistency, plus security, testing, performance.

Give SOLID, Clean Code, functionality, and consistency equal weight. Rate each finding by the contract affected and the impact of the defect.

Establish why the author made the change, the expected outcome, and the behavior to preserve from the request, issue, or PR description. Ask the author when competing interpretations would change a finding. Trace each requirement to the result its caller receives on success and on relevant failures.

## Severity Legend

Use the labels below for findings that warrant a change. For suspected runtime defects, establish reachability and the expected behavior before recommending a fix.

- **Blocker**. A defect that must be resolved before merging, such as an incorrect result, a security defect, a data race, a broken compatibility contract, or a hard limit exceeded without an applicable exception.
- **Major**. A demonstrable maintainability problem or a significant verification gap in changed code. Describe the impact and the necessary fix.
- **Minor**. An improvement suitable for follow-up. Identify the concrete benefit of a naming or documentation change.

### Confirm a defect in actual behavior

Before reproducing a suspected runtime defect, identify the expected behavior and establish that the input, stored state, configuration, and event order can occur together through a supported entry point in the target release. For a state transition, verify the starting state and the sequence that leads to the trigger. Ground each material condition of a mocked response in the API contract, an observed response, or the code that produces it. If routing or rollout matters, verify that the request reaches the affected code in the target release.

Before assigning severity or requesting a fix in any review, check and cite both parts of each confirmed runtime finding. Apply the same check to findings from another reviewer before including them in the report.

**Supported trigger.** Name the entry point, starting state, and trigger. Cite evidence that they can occur in that order under the target configuration.

**Result.** State the expected and actual outcomes. Trace the trigger to the caller or saved state, including any validation or recovery, and identify the result as observed or traced.

- **Confirmed defect**. Evidence establishes both the supported trigger and the incorrect result. This can justify a release hold when the impact warrants it, even before a production incident.
- **Conditional risk**. Investigate the unresolved condition using the available evidence before reporting. If it remains open, state what was reproduced and what evidence would settle the question. Defer the severity rating and code change request until the condition is established. Withhold final approval only when resolving that condition could change whether the change can merge.
- **Ruled out for this path**. If a guard prevents the failure or recovery fulfills the contract, cite that evidence and close the finding for this path.

Check the proposed fix against the documented recovery path. Submitting the wrong selection and allowing the user to choose again after a selection disappears are separate behaviors. Preserve supported recovery when fixing the submission. Treat removing that recovery as a policy decision.

## Code Quality

### Size limits

- [ ] Apply project limits and exceptions first. For remaining metrics, use the measurement rules in [Code Thresholds](code-thresholds.md). Discuss soft limit violations and resolve hard limit violations or document the applicable exception.

### SOLID Principles
- [ ] **S**ingle Responsibility: each module/class/function changes for exactly one reason
- [ ] At an extension point for independent implementations, existing callers keep working. For a closed set owned by the domain, adding a case includes reviewing existing branches.
- [ ] **L**iskov Substitution: subtypes honor the contract of their supertype, with no surprising overrides
- [ ] **I**nterface Segregation: callers don't depend on methods they never use
- [ ] **D**ependency Inversion: high-level modules depend on abstractions such as a trait or interface, not concretions

### Clean Code
- [ ] **Find the existing owner first.** When a change adds a branch, field, or initialization logic to an existing flow, look in the same file and nearby callers for a function that already owns that responsibility. If one exists, compare its input, storage, and failure contracts to decide whether the new logic belongs there.
- [ ] Intention-revealing names; avoid `data`, `tmp`, and single-letter loops except indices
- [ ] Each function does one thing at one level of abstraction
- [ ] Side effects such as I/O, network, and mutation of shared state isolated to boundary layers
- [ ] Guard clauses preferred over deep nesting
- [ ] Constants symbolized: no magic numbers/strings, no hardcoded paths
- [ ] Code structured as Input → Processing → Return
- [ ] Code is the spec: no comment restates what the code already says. Such comments are replaced by a refactor, by rename or extract, and the comments that remain carry only the *why*
- [ ] Comments lead with the conclusion, meaning a one-sentence point and then why, explain non-obvious intent, and match current behavior
- [ ] No over-commenting: meaningless or excessive comments are flagged as noise. Comment density is not quality
- [ ] Comments moved with the code they describe: after an extract/split/rename no doc is left on the wrong declaration, and no two doc blocks are stacked on one
- [ ] Comments outside the diff hunk still hold: renamed symbols and changed behaviour are not still described at call sites, in module headers, in sibling files, or in docs
- [ ] Every *why* comment's claim rests on a code path, config, or external source you can point at. An unfounded rationale is a defect even when the code it sits on is correct
- [ ] No dead code, no commented-out blocks, no `TODO` without ticket

## Functionality Review

- [ ] Correctly implements requirements end-to-end
- [ ] Edge cases handled: empty, null, max, concurrent, partial failure
- [ ] Error handling specific and actionable; no catch-all that swallows context
- [ ] No unintended side effects in unrelated modules
- [ ] Behavior parity verified against previous version when refactoring

### Failure paths in self-review and PR review

Apply this pass after coding and when reviewing a PR, even when CI and success tests pass.

1. Identify the changed behavior, its callers, and the assumptions needed for success. Use `tdd-workflow` → Design failure cases before code to select relevant, reachable failure scenarios. Explain when none applies.
2. Trace each selected failure from its trigger through the real operation to the caller. Check error propagation, success indicators, persisted and in-memory state, resource cleanup, and any promised recovery. A catch block alone does not establish correct failure behavior.
3. Compare the observed or traced result with the contract. For partial work, check the declared atomicity or per-item policy. Do not invent rollback, retries, or other requirements. Raise an undefined failure policy as an open decision.
4. Compare the expected outcome with what the existing checks assert. Ask what reachable behavior could violate the contract while those checks still pass. For a consequential gap, exercise the smallest real path that can tell the expected result from the incorrect one, including the state after failure when it matters. Reuse checks that already make that distinction.
5. Distinguish demonstrated defects, test gaps, and unverified risks. A defect finding names the reachable trigger, affected code location, incorrect outcome, and supporting evidence. Report unexecuted checks as limits, not as passed or as proven bugs.

**Verify recovery after process interruption.** When a change adds or alters restart recovery for durable state, identify where interruption leaves different state on disk. In an isolated fixture, stop the real writer at a reachable boundary and restart through the supported entry point. Check what a fresh reader sees, what the retry does, and whether leftover state blocks it. Include any child process that can still write after its parent exits. Record which interruption points were exercised. A returned error and a manually constructed recovery state each cover only their own path.

- [ ] Relevant failure scenarios reviewed alongside success, with evidence or explicit limits
- [ ] State preservation, cleanup, partial effects, and recovery checked where the contract requires them

## Concurrency and resource ownership

Trace the work and resources that the change starts or uses.

- [ ] Identify who observes completion, handles cancellation, and releases resources at shutdown.
- [ ] Where code uses channels, pipes, or locks, check that waiting can finish if a producer or consumer exits early.
- [ ] Identify who can mutate shared state and check that access follows the project's synchronization model.

## Rust error handling

- [ ] Return recoverable errors with the information callers need to distinguish outcomes.
- [ ] Check the local invariant behind each use of `unwrap` or `expect`.
- [ ] Preserve diagnostic context and exclude credentials when displaying or logging an error.

## Consistency Review

- [ ] Follows project coding conventions for naming, formatting, and error pattern
- [ ] Uses the same solution pattern as adjacent code; no two ways to solve one problem
- [ ] Logging style, correlation IDs, and error message shape match the surrounding module
- [ ] Naming convention of `snake_case` / `camelCase` / `PascalCase` aligned with language idiom and project standard
- [ ] API / response shape matches existing schemas; no ad-hoc fields
- [ ] Dependency additions fit the existing stack; no duplicate libraries for the same job
- [ ] Documentation tone and structure match surrounding docs

## Supported platforms

Identify supported environments from the project's release configuration and documentation. If a changed operation differs across those environments, verify the contract on the affected targets.

- [ ] Build paths in the form callers expect. Exercise real paths when symlinks or case sensitivity affect their meaning.
- [ ] Preserve executable and argument boundaries. If paths with spaces or empty arguments are supported, check what the child receives.
- [ ] Apply permission and line ending conversions according to the artifact format and file comparison contract.

## Security Review

- [ ] No secrets in code
- [ ] Inputs validated and sanitized
- [ ] No SQL injection vulnerabilities
- [ ] No XSS vulnerabilities
- [ ] Authentication/authorization applied
- [ ] See the `security-review` skill for the full checklist

## Testing Review

- [ ] New code has tests
- [ ] Bug fixes have regression tests
- [ ] Identify the environment and entry point exercised. If reproduction relies on a mock or test configuration, establish how its conditions can arise in a supported deployment and record any unresolved conditions.
- [ ] Tests are deterministic
- [ ] E2E has success and failure paths
- [ ] See the `tdd-workflow` skill for the full checklist

## Performance Review

- [ ] Assess cost at supported data volumes and call rates. Support performance findings with measurements or evidence of how cost grows
- [ ] Database queries optimized
- [ ] No N+1 query problems
- [ ] Appropriate caching considered

## Documentation Review

- [ ] Complex logic is documented
- [ ] API changes documented
- [ ] README updated if needed
- [ ] Breaking changes noted

## Review interacting conditions

**Plan before probing.** For every tier A or B review and any change where inputs, timing or retained state interact, build a compact matrix in the existing review record or working notes before reading test assertions. For other isolated changes, check the outcome directly. Use one row per distinct decision or failure boundary.

| Contract and entry point | Starting state and ordered events | Expected output and side effects | Observed result and evidence |
|:---|:---|:---|:---|
| Import a corrected row | Reject a value, normalize it, then save | Same stored value and status as a valid direct entry | Open until read back |

**Compare histories.** Start with a normal control. Reach the same final input by editing, restoring, retrying or restarting where supported. Check whether earlier errors, permissions or writes should survive. Then hold the input fixed and vary a relevant context such as account, unit, configuration source or revision. Check both event orders when delayed work can overwrite newer state. Compare what the user sees, what the next consumer receives and what persists, including forbidden effects.

**Choose combinations by risk.** Group equivalent cases only when they share a decision and evidence. Use pairwise coverage to sample large sets of compatible options. Explicitly exercise higher order combinations that can change a consequential outcome, including a failure between two transitions. Exclude impossible combinations with a reason. For larger sequences use state machine or property tests when practical. When a mock or weak assertion could hide the failure, challenge the check with a known bad result or a targeted mutation in isolation. Check whether mocks bypass the decision and exercise the real boundary when safe.

**Divide the work and reconcile it.** In independent reviews, assign distinct questions under the perspectives below. Cover ownership and context changes, validation and recovery, and event order and observable effects. Have each reviewer identify an assumption the tests leave unchecked. After authorized repairs, use a fresh independent assessment for a requested final independent pass. Keep the original scope and disclose any limits on independence.

**Close each row with evidence.** Record the observed outcome and its test or trace, a reproduced failure, or the missing evidence and reason. Distinguish execution from inference. Recheck affected rows after a repair and add a regression for each confirmed failure when implementing fixes. A passing suite or reviewer agreement cannot close an untested row. Report partial coverage and the remaining risk when consequential rows are open.

**Require evidence before sign-off.** For tier A or B or interacting conditions, the coordinating reviewer or solo reviewer must run the [evidence check](#check-review-evidence) before approval, readiness or a claim of complete coverage. If the check is missing or fails, continue available verification. Report unresolved findings and missing evidence with a partial verdict. A review request alone never authorizes repairs.

### Check review evidence

1. Before reading assertions, use a local JSON plan as the matrix above. Keep it beside the review record, outside the product tree. Record the requested base and a reproducible snapshot covering the full comparison, including relevant untracked files. Split paths by producer, entry point and independently failing outcome. Trace each response through adapters to the consumer. Cite the `producer`, `contract` or `observation` for a mock. Reserve `code` for purely local behavior. Use `file:line` or `record#case` for citations.
2. List changes that can affect each result, including background updates while input is locked. Use `changes` for a single update on either side of the outcome. For interacting events, add each distinct order once in `sequences`, such as `{"retry-first": "Retry, reject, then refresh permissions"}`. Use `stable` with a reason only when there is no competing change. Choose `runtime` when a trace cannot establish the outcome. Name the assigned reviewers, or use `[]` for solo work. Reconcile the plan with the requirements, diff and affected callers before testing and again before sign-off.

```json
{
  "base": "v1",
  "snapshot": "tree2",
  "reviewers": ["recovery"],
  "paths": {
    "file": {"basis": "producer", "ref": "export.py:20", "check": "runtime", "expected": "Show one rejection for a denied export", "changes": ["quota"]},
    "queue": {"basis": "contract", "ref": "jobs.yaml:53", "check": "trace", "expected": "Expose job rejection", "stable": "Immutable job receipt"}
  }
}
```

Run from the skill directory with paths to fresh local files. Recompute the comparison independently for the final command. Preserve earlier rounds.

```bash
python3 scripts/check_review.py plan "$PLAN" > "$REPORT"
# Fill the generated rows before running the check.
python3 scripts/check_review.py check "$PLAN" "$REPORT" --base "$BASE" --snapshot "$SNAPSHOT"
```

3. Keep the plan ID and every row. Check the control, both orders of each change and each explicit sequence. Set `observed` to the actual result and `evidence` to its citation. Use status `observed` for a matching execution, `traced` for an allowed code trace, or `excluded` only for an impossible order with proof. For each reviewer record their distinct question, the assumption challenged and supporting evidence. A repeated conclusion needs an independent explanation. Use `defect` for an outstanding failure and `open` for missing evidence. A suite total or reviewer vote cannot establish a row.
4. Regenerate on scope or revision changes. Carry forward only revalidated evidence. Never drop a failing row to pass. Record the check output and exclusions in the review record. Exit zero verifies structure only. Inspect the cited evidence, resolve shared assumptions and apply the project gates before approval. State the reviewed scope, evidence and remaining gaps. If Python or the checker is unavailable, keep the review partial.

## Reviewer Actions

**Review the full requested scope.** Use the same checklist and severity criteria on each pass. If the user explicitly asks to recheck only a particular fix, trace its affected paths and report the result for that scope. Otherwise review the full requested comparison, including the pass after the last fix. Record which earlier findings were resolved.

**Trace changed behavior through consumers.** When behavior or a decision rule changes, trace a representative case from its entry point to its final outcome, including unchanged code or instructions that consume that outcome. Explain the evidence for any revised verdict.

For a full review, start with what the change promises and what must keep working. For each consequential outcome, find the code paths that can determine it, including unchanged paths. Group paths only when the same implementation and evidence cover them. A different entry point, producer, consumer, or failure branch deserves separate inspection when it can produce a different outcome. Compare this scope with what the diff and tests actually cover.

**Map affected paths and states in the first review.** Before the first probe, list the distinct entry points, consumers, and parallel implementations that can affect each changed outcome. When independently reachable states can change that outcome together, include those combinations. For example, a badge can appear in both compact and expanded views while its action is disabled. Check each materially different path and state combination, starting with the highest impact. Reuse a focused fixture or parameterized check across paths where possible.

**Retain the original comparison across rounds.** For a full review loop, retain the user's original comparison and requirements across rounds. At the start of each round, inspect the cumulative change through the current revision, including staged, unstaged, and relevant untracked files when the working tree is in scope. Reconcile the affected behaviors with the original requirements so an earlier commit or a path outside the last fix cannot silently disappear.

**Check independent responsibilities.** Before testing a suspected defect, map each target to its independent responsibilities and the evidence needed for each. An export can select the right records and still deliver them in the wrong order. Track each responsibility until checked or explicitly left open with a reason. When a finding disproves an assumption, add the affected paths to that map and continue through the other responsibilities.

**Complete the pass before repairing or reporting.** When a defect is confirmed, check the other mapped paths and equivalent branches for the same failure mechanism in that pass. Continue through the remaining outcomes. Report confirmed findings, grouping occurrences that share a cause and impact while retaining each affected scenario. Give the first report a short coverage record that names each consequential path and reachable state, the evidence or reason it could not be checked, and the outcome.

**Keep initial review judgments independent.** Give each independent reviewer the same comparison, working tree state and expected outcomes. Withhold prior findings until the reviewer submits an initial assessment. Wait for all assigned first reports before sharing findings across sessions.

**Assign three independent review perspectives.** When coordinating a requested independent review, start three parallel sessions on the full requested comparison if available. Give one session architecture and dependency boundaries, one clean code and maintainability, and one behavioral correctness and duplicated logic. Assign the third session primary responsibility for executing shared runtime probes. Other sessions reuse evidence when applicable and run targeted checks for their own claims. When fewer sessions are available, distribute the perspectives across the available sessions, cover any remainder yourself and state the actual degree of independence. An assigned reviewer performs its review directly.

**Check first report coverage before repair.** The coordinating reviewer checks the combined coverage record against the original requirements and the affected paths in the diff. If a consequential path or reachable state is missing or inadequately supported, send the targeted check to its reviewer in the same session before editing. Keep any genuine verification blocker open with its reason. Consolidate the findings and gaps from the completed pass before beginning authorized repairs.

**Reconcile independent review evidence.** Merge findings that share a cause and impact, retaining distinct triggers. Resolve material disagreements with the smallest reproduction on the same snapshot. Accept a finding from a single reviewer when its evidence establishes the defect.

**Keep a reusable review record.** For a review with multiple sessions or a fix and review loop, have each reviewer return its coverage, evidence, findings and gaps to the coordinator. After collecting the independent reports, the coordinator saves one compact local record per PR or comparison. Use the workspace's review record location when it has one. Otherwise use `review-records/` under the Git common directory so related worktrees can find it. Name the record by PR number or comparison. Record the base, reviewed snapshot and environment, and keep each path and state with a result and a test or evidence reference. Save evidence references without copying credentials or full transcripts. When local writes are outside scope or unavailable, return the record in the handoff.

**Track defects found after repairs began.** Read the record before a follow-up and update it with the latest comparison and evidence that changed. Mark each new finding as already present at the first review, introduced by a later change, or unknown. For a finding missed in the first review, identify the missing path, state or verification. Record review rounds, elapsed time and token usage when measured.

**Widen the review when defects recur.** If another consequential defect is confirmed after a fix at the same behavior boundary, use the review record to carry out these steps within the requested scope before the next repair or completion report.

1. State what callers must observe on success and on failure, including which durable state may change. Identify the assumption that the earlier evidence missed. Group cases by what can independently change the result, such as the source of an effective setting, a second consumer, or the step at which an operation can fail. Check absent, explicitly empty, and newly created inputs when they change which source is chosen. When one operation returns an identifier or path used by a later operation, feed that returned value into the real consumer and check its final result. Reuse evidence only for cases that share the same behavior and assumptions.
2. Record the reported cases, a normal control, and at least one reachable case with a distinct cause or failure stage when one exists. For each case, record the entry point, starting state, trigger, expected caller output and persisted result, and observed, pending, or blocked status. Run the available cases through supported entry points. When compatibility is part of the contract, compare the same input with the authoritative implementation or the prior supported behavior. When one write can succeed before another fails, check the stored state after the later failure as well as the error reported to the caller.
3. When the new finding disproves an assumption shared by earlier fixes, reopen all conclusions that relied on it before making another local repair. Record which component owns the guarantee and use the combined evidence to decide whether the authorized repair should change the shared design. Add or strengthen a regression check for each independently breakable guarantee affected by the repair. A passing reproduction closes that case. Report the broader guarantee as unverified while any consequential case remains pending or blocked, and name the missing evidence.

**Revalidate evidence after each fix.** Verify the regression and any related cases the fix can affect. Reuse earlier evidence only after checking that its implementation, callers, and assumptions still apply. Reopen conclusions that relied on a disproved assumption. Run required broad checks on the completed revision and reuse results from the same revision and environment across reviewers.

**Separate review coverage from command selection.** Retain the original full comparison while selecting reruns by invalidated outcomes. Use `verification-loop` for focused checks and checkpoint escalation when available. A request for a full review does not by itself invalidate unchanged execution evidence.

**Close the review with evidence.** After reviewing the agreed scope, close the fix and review loop when each confirmed defect in scope has been fixed or explicitly deferred. For each deferred defect, report the reason and remaining impact. State the comparison reviewed and the outcomes verified. If a consequential outcome still lacks evidence, report coverage as partial and identify the gap. Report zero outstanding defects only when coverage is complete and no known defect remains in scope.

Address the author respectfully. Anchor feedback in a specific change, its observable effect, and a concrete next step. When two designs meet the requirement, explain the tradeoff and invite the author to share the constraint behind their choice. For a confirmed defect, state what must be fixed and leave room to discuss the remedy. When the author provides new evidence, revisit the finding and record the agreed reasoning or test so the next reader can use it.

1. **Read**: Understand the context and purpose
2. **Verify**: Check against requirements
3. **Test**: Run tests locally if needed
4. **Comment**: Provide constructive feedback
5. **Approve/Request Changes**: Make clear decision
