---
description: 'Classify a task or module assurance tier A-E and apply DO-178C-derived rigor, meaning traceability, tier-scaled verification, and independent audit, by delegating to existing gates'
argument-hint: "[path|task] [--tier A|B|C|D|E]"
allowed-tools: Read, Grep, Glob
model: sonnet
effort: high
---

# Do-178c Command

## What This Command Does

`do-178c` 스킬을 로드하고, `$ARGUMENTS`로 지정된 경로 또는 작업 설명 대상에 그 보증 방법론을 적용합니다. 해당 대상에 대해 다음을 수행합니다:

- **a. 보증 tier A-E 할당 또는 사용**: 변경의 최악 시나리오 영향 범위인 blast radius를 기준으로 합니다.
- **b. 해당 tier가 조절하는 gate 보고**: `tdd-workflow`의 coverage 깊이, `verification-loop`의 검증 범위, `code-reviewer`와 `assurance-auditor`의 리뷰 독립성, 그리고 `security-review` sign-off.
- 등급별 기준에 따라 양방향 추적과 구조적 커버리지를 검토한다.

이미 criticality를 알고 있어 분류를 건너뛰고 싶을 때는 선택적 `--tier A|B|C|D|E` 오버라이드를 따릅니다.

## When to Use

- 안전이 중요하거나 영향 범위가 큰 변경, 예를 들어 auth, payments, crypto, DB migration을 시작할 때, 필요한 rigor를 사전에 고정하고자 할 때.
- 반사적으로 과도하거나 부족하게 테스트하는 대신, 변경에 실제로 필요한 rigor 수준을 결정할 때.
- 완료를 선언하기 전에, 끝난 변경이 해당 tier의 기준을 충족했는지 감사할 때.

## How It Works

1. **Tier 분류**: 최악 시나리오 영향 범위를 기준으로 합니다. 무엇이 깨지는지, 얼마나 되돌리기 어려운지, 무엇을 건드리는지를 data, money, security, persistent state 기준으로 봅니다. `--tier`가 주어지면 그것을 사용하고, 아니면 대상에서 추론합니다. 이 명령이 소유하는 유일한 신규 의사결정입니다.
2. **조절되는 gate 나열**: 해당 tier에 맞춰 `tdd-workflow`의 coverage 목표, `verification-loop`의 검증 깊이, 등급별 독립 검토 요건과 `assurance-auditor`가 필수인지 권장인지, `security-review` sign-off가 필수인지.
3. A와 B등급에서는 각 요구사항을 코드와 테스트에 연결하고, 변경된 각 단위에서 근거가 되는 요구사항을 역추적한다. C 이하에서는 필요할 때 매트릭스를 사용한다. 구조적 커버리지는 해당 등급 기준으로 검증한다. MC/DC는 A등급의 기본 권장 목표다. 프로젝트가 MC/DC를 요구하면 각 조건이 결정 결과에 독립적으로 영향을 준다는 근거를 확보하거나 요구사항 책임자가 조건을 변경할 때까지 미검증으로 기록한다. 분기 커버리지만으로 MC/DC 충족 여부를 판정할 수 없다.
4. A등급에서는 감사 에이전트가 사용 가능한 경우 요구사항, 비교 기준, 대상 리비전, 로컬 변경 범위를 전달한다. 완료 전 사람 검토 결과를 확인한다.

## Example Usage

```
User: /do-178c src/payments

Agent: Loaded `do-178c`. Classified src/payments as Tier A (Catastrophic):
handles money movement and persistent ledger state; failures are irreversible.

Dialed gates for Tier A:
  - tdd-workflow: requirements-based tests + decision/branch coverage
    MC/DC recommended by default, required if specified
  - verification-loop: full, including Phase 7 on the actual result
  - code-reviewer + assurance-auditor + human review (independent)
  - security-review: sign-off required

Traceability + coverage check:
  - REQ "refunds must be idempotent" has NO covering test: untested
    requirement; add a requirements-based test before merge.
  - reconcileLedger() in processor.ts:87 traces to no requirement:
    orphan function; either link it to a requirement or remove it.

Next: handing off to `assurance-auditor` for the independent A-tier audit.
```

## Related Commands

- `/tdd`: tier가 요구하는 requirements-based 테스트와 coverage를 진행합니다.
- `/verify`: 해당 tier의 build/type/lint/test 검증 깊이를 실행합니다.
- `/code-review`: diff에 대한 독립적인 품질 및 보안 리뷰.
- `/deps`: 변경된 경계의 의존성 방향과 coupling을 확인합니다.
- `/security-review`: auth, payments, secrets, input을 다루는 A-tier에 필수인 sign-off.

Full methodology lives in the `do-178c` skill. Follow that as the source of truth.
