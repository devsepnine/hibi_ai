---
name: eval-harness
description: Eval-driven development with capability and regression suites and pass@k metrics. Use when evaluating AI output or running eval suites. 평가 프레임워크, 회귀 테스트, AI 평가, 성능 측정.
---

# Eval Harness Skill

A formal evaluation framework for Claude Code sessions, implementing the principles of EDD, short for eval-driven development.

## Philosophy

Eval-Driven Development treats evals as the "unit tests of AI development":
- Define expected behavior BEFORE implementation
- Run evals continuously during development
- Track regressions with each change
- Use pass@k metrics for reliability measurement

## Runnable scripts

For a source checkout, set the following variable from the repository root. For an installed tree, set `skills_dir="$HOME/.claude/skills"` from any directory. Both scripts use Python 3.9 or later. Trigger evaluation also invokes the `claude` CLI with its active skills.

```bash
skills_dir="$PWD/src/skills"
```

### Does a skill's description actually trigger?

Use this test for skills selected on demand. For a skill loaded at startup, check that its instructions reached the session and evaluate the resulting response. An imported instruction can affect the answer without a `Skill` tool call.

```bash
python3 "$skills_dir/eval-harness/scripts/trigger_eval.py" --skill do-178c \
  --eval-set "$skills_dir/do-178c/evals/trigger-eval.json" --timeout 300 --jobs 4
```

The eval set is a JSON list of `{"query": ..., "should_trigger": true|false}`,
kept beside the skill it measures as `<skill>/evals/trigger-eval.json`. It is a
tracked input, not a run artifact, so the gitignored `workspace/` cannot hold it:
a set nobody else can clone makes the regression gate unrepeatable.
Each probe and eval query starts in its own empty temporary directory. Supply a fixture directory with `--cwd` to copy the same initial files into each run. Use an existing directory. Relative symlinks that resolve inside the copy and hard links between fixture files retain their relationships. Absolute symlinks and links that resolve outside the copy cause exit 4. Choose a standalone fixture because a linked worktree or submodule gitfile points to the original index. Every copied Git repository must resolve its working tree and Git metadata inside the fixture copy. An external `core.worktree` invalidates the run before any probe starts.
Each query runs in a nested `claude -p` and the stream is searched for a
`Skill` tool_use whose `input.skill` equals the skill's **directory** name;
that is what the runtime emits, not the frontmatter `name:`.

Two gates it gives you, and why a harness without them yields numbers that
look like measurements but are not:

- **Bidirectional self-test.** Before scoring anything it proves a known
  positive fires and a known negative does not. Either failing exits 2 and
  reports no score at all. A detector that cannot report "dirty" proves
  nothing by reporting "clean".
- **Completion tracking.** Only a run that reached its own answer, meaning a `result`
  event with subtype `success`, no reported error, and a successful CLI exit, can testify that the skill was *not* chosen.
  An unfired run with `is_error: true` is INCONCLUSIVE even if its subtype says `success`. A
  timeout emits no `result` at all, and `error_max_turns` means the turn budget
  ran out first. An **unfired** row that ended either way is INCONCLUSIVE, never
  PASS and never FAIL. A row that **fired** still scores by expectation even if
  the run died afterwards. Firing is evidence no later failure retracts, so a
  slow positive is a PASS, not a re-run. Without this, every should-NOT query
  passes vacuously.

`--max-turns`, default 6, is the setting most likely to fabricate failures.
If the nested session loads a `CLAUDE.md`, it can spend early turns on the
pre-work checks that file mandates, such as `git status`, before it ever
weighs a skill. Before the subtype rule existed, `--max-turns 2` made whole
eval sets read as FAIL with `tools=["Bash","Bash"], skills=[]`; under the
current rule those rows return INCONCLUSIVE with exit 3, or exit 2 if the gate
probe dies the same way. Either code is a turn-budget artifact, not a verdict on
the description. Retry an unfired INCONCLUSIVE row ending in `error_max_turns` with a larger budget. Keep the verdict for a row that already fired.

Exit status: 0 clear, 1 some FAIL, 2 self-test gate failed, 3 some
INCONCLUSIVE, 4 the harness could not run, as when there is no `claude` on PATH or the eval
set is unusable. Re-run INCONCLUSIVE rows serially with a longer `--timeout`, or a larger
`--max-turns` when the subtype says so, before quoting a figure, since a partial
batch is not a score.

It measures the *installed* description, never the working copy: the nested
session reads `~/.claude/skills/`, and a repo path like `src/skills/` is not a
location Claude Code loads from. Install or sync the edited skill first, or the
run scores the previous description.

Inside a Claude Code session the nested `claude -p` refuses to start, so
every row ends INCONCLUSIVE with `Claude Code cannot be launched inside another
Claude Code session` in stderr. Run the harness from a terminal outside Claude
Code. From inside a session, the child only starts once the session-identity
variables are removed from its environment, for example
`env -u CLAUDECODE -u CLAUDE_CODE_CHILD_SESSION -u CLAUDE_CODE_SESSION_ID -u CLAUDE_PID -u CLAUDE_CODE_ENTRYPOINT -u CLAUDE_CODE_MESSAGING_SOCKET -u CLAUDE_CODE_MESSAGING_TOKEN -u CLAUDE_CODE_SESSION_ATTENDED -u CLAUDE_CODE_EXECPATH python3 "$skills_dir/eval-harness/scripts/trigger_eval.py" ...`.
That switches off a guard on purpose, so do it only when the user agrees.

**Measure actual runtime triggering.** Do not substitute the `skill-creator` plugin's `run_eval` for this: it matches
a `<name>-skill-<uuid>` string the runtime never emits, gives up when the
first tool call is not Skill/Read, and discards nested stderr, so it returns
a stable, plausible, meaningless number. All three are already open upstream
with patches, filed independently: `anthropics/skills` #1419 for the uuid match,
#1559 for the first tool call, which cites `run_eval.py:137-141` and `150-154`, and #1478
for a discarded failure scored as a verdict. Nothing here is worth re-filing.

### Skill-listing budget

```bash
python3 "$skills_dir/eval-harness/scripts/skill_budget.py" "$skills_dir"
```

The repository’s single line strings work with the Python standard library. Run with PyYAML for block scalars and other complex YAML. With `uv`, replace `python3` in the command above with `uv run --with pyyaml python`. Invalid or unsupported frontmatter reports the file and exits with code 2.

Set `SLASH_COMMAND_TOOL_CHAR_BUDGET` to a positive integer to measure against a fixed character limit. The default limit is
`floor(context_window * 4 * 0.01)` = 8,000 at a 200K window. Over budget the
truncation is **all-or-nothing per skill**: whichever skills do not fit keep
only `- name` and lose their description, so they stop auto-triggering
entirely. Exits 1 when over and 2 on a usage error, so a bad path never reads as
over budget, and flags descriptions past the 200-char authoring target plus any
`name:` that disagrees with its directory.

Two facts it encodes, both of which change how descriptions get written:

- `when_to_use` is concatenated onto `description` and measured as one string,
  so moving trigger vocabulary there saves nothing.
- Lengths count UTF-16 units, so a Hangul syllable costs the same as an ASCII
  letter, so Korean trigger vocabulary is budget-efficient.

## Eval Types

### Capability Evals
Test if Claude can do something it couldn't before:
```markdown
[CAPABILITY EVAL: feature-name]
Task: Description of what Claude should accomplish
Success Criteria:
  - [ ] Criterion 1
  - [ ] Criterion 2
  - [ ] Criterion 3
Expected Output: Description of expected result
```

### Regression Evals
Ensure changes don't break existing functionality:
```markdown
[REGRESSION EVAL: feature-name]
Baseline: SHA or checkpoint name
Tests:
  - existing-test-1: PASS/FAIL
  - existing-test-2: PASS/FAIL
  - existing-test-3: PASS/FAIL
Result: X/Y passed (previously Y/Y)
```

## Grader Types

### 1. Code-Based Grader
Use the project’s checks and preserve their exit status. This Bash example assumes an npm project whose test runner accepts a path filter.

```bash
set -e
grep -qF "export function handleAuth" src/auth.ts
npm test -- auth
npm run build
```

### 2. Model-Based Grader
Use Claude to evaluate open-ended outputs:
```markdown
[MODEL GRADER PROMPT]
Evaluate the following code change:
1. Does it solve the stated problem?
2. Is it well-structured?
3. Are edge cases handled?
4. Is error handling appropriate?

Score: 1-5 (1=poor, 5=excellent)
Reasoning: [explanation]
```

### 3. Human Grader
Flag for manual review:
```markdown
[HUMAN REVIEW REQUIRED]
Change: Description of what changed
Reason: Why human review is needed
Risk Level: LOW/MEDIUM/HIGH
```

## Metrics

### pass@k
"At least one success in k attempts"
- pass@1: First attempt success rate
- pass@3: Success within 3 attempts
- Typical target: pass@3 > 90%

### pass^k
"All k trials succeed"
- Higher bar for reliability
- pass^3: 3 consecutive successes
- Use for critical paths

## Eval Workflow

### 1. Define Before Coding
```markdown
## EVAL DEFINITION: feature-xyz

### Capability Evals
1. Can create new user account
2. Can validate email format
3. Can hash password securely

### Regression Evals
1. Existing login still works
2. Session management unchanged
3. Logout flow intact

### Success Metrics
- pass@3 > 90% for capability evals
- pass^3 = 100% for regression evals
```

### 2. Implement
Write code to pass the defined evals.

### 3. Evaluate
```bash
# Run capability evals
[Run each capability eval, record PASS/FAIL]

# Run regression evals
npm test -- existing

# Generate report
```

### 4. Report
```markdown
EVAL REPORT: feature-xyz
========================

Capability Evals:
  create-user:     PASS (pass@1)
  validate-email:  PASS (pass@2)
  hash-password:   PASS (pass@1)
  Overall:         3/3 passed

Regression Evals:
  login-flow:      PASS
  session-mgmt:    PASS
  logout-flow:     PASS
  Overall:         3/3 passed

Metrics:
  pass@1: 67% (2/3)
  pass@3: 100% (3/3)

Status: READY FOR REVIEW
```

## Integration Patterns

### Pre-Implementation
```
/eval define feature-name
```
Creates eval definition file at `.claude/evals/feature-name.md`

### During Implementation
```
/eval check feature-name
```
Runs current evals and reports status

### Post-Implementation
```
/eval report feature-name
```
Generates full eval report

## Eval Storage

Store evals in project:
```
.claude/
  evals/
    feature-xyz.md      # Eval definition
    feature-xyz.log     # Eval run history
    baseline.json       # Regression baselines
```

## Best Practices

1. **Define evals BEFORE coding**: Forces clear thinking about success criteria
2. **Run evals frequently**: Catch regressions early
3. **Track pass@k over time**: Monitor reliability trends
4. **Use code graders when possible**: Deterministic > probabilistic
5. **Human review for security**: Never fully automate security checks
6. **Keep evals fast**: Slow evals don't get run
7. **Version evals with code**: Evals are first-class artifacts

## Example: Adding Authentication

```markdown
## EVAL: add-authentication

### Phase 1: Define (10 min)
Capability Evals:
- [ ] User can register with email/password
- [ ] User can login with valid credentials
- [ ] Invalid credentials rejected with proper error
- [ ] Sessions persist across page reloads
- [ ] Logout clears session

Regression Evals:
- [ ] Public routes still accessible
- [ ] API responses unchanged
- [ ] Database schema compatible

### Phase 2: Implement (varies)
[Write code]

### Phase 3: Evaluate
Run: /eval check add-authentication

### Phase 4: Report
EVAL REPORT: add-authentication
==============================
Capability: 5/5 passed (pass@3: 100%)
Regression: 3/3 passed (pass^3: 100%)
Status: SHIP IT
```
