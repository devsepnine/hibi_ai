# Assurance Levels, DAL A to E: Classification Guide

assurance 티어는 `do-178c` 오버레이의 마스터 다이얼이다. 한 번 설정하면 커버리지 깊이, 리뷰 독립성, security 사인오프, 검증 범위 같은 기존의 모든 게이트가 그에 맞춰 조정된다. 오버레이의 나머지 모든 것은 이 하나의 결정에서 파생된다.

분류 기준은 실패 시 최악의 폭발 반경, 곧 **worst-case blast radius**이며, 투입 노력이나 코드 크기, 작업의 체감 난이도가 아니다. auth 검사에 대한 세 줄짜리 변경은 Tier A이고, 2,000줄짜리 대시보드 리팩토링은 Tier C일 수 있다. 얼마나 많이 입력했는지가 아니라, 코드가 틀린 채로 배포되면 무엇이 깨지는지를 물어라.

> 표의 에이전트와 명령은 Claude Code 기준이다. Codex에서는 별도 검토 패스나 사람 검토자가 독립 리뷰를 맡고 `verification-loop`가 `/verify`를 대신한다. A등급에서는 언제나 사람 검토가 필수이며 사용 가능한 환경에서는 `assurance-auditor`도 참여한다. B등급에서는 해당 에이전트의 참여를 권장한다.

## Canonical Tier Table

| Tier | DO-178C | Failure impact | Examples | Required rigor, dialing existing gates |
|---|---|---|---|---|
| A | Catastrophic | Irreversible; data/money/security loss | auth, payments, crypto, DB migration/deletion | Max: requirements-based tests + decision/branch coverage, with MC/DC recommended by default and required where the project specifies it; bidirectional traceability; independent review + human review + `assurance-auditor` where available; `security-review` sign-off; full `verification-loop` |
| B | Hazardous | Major breakage, hard to reverse | core business logic, public API contracts, persistent state | High: decision/branch coverage; traceability matrix; independent `code-reviewer`, with `assurance-auditor` recommended; full `verification-loop` |
| C | Major | Degraded UX, recoverable | internal features, dashboards, non-critical endpoints | Standard: baseline coverage, see `tdd-workflow`; `code-reviewer`; `/verify` |
| D | Minor | Cosmetic, easily fixed | logging, copy, styling | Light: lint/type-check; review optional |
| E | No effect | Throwaway/experimental | scratch scripts, spikes | None required |

## How to Classify

짧은 결정 절차:

1. 질문한다: **"이것이 틀린 채로 배포되면 일어날 수 있는 최악의 일은 무엇인가?"**
2. 그 심각도를 티어에 매핑한다:
   - 데이터, 돈, 또는 보안 태세의 되돌릴 수 없는 손실 → **A**
   - 되돌리기 어려운 major breakage → **B**
   - 저하되었지만 복구 가능한 사용자 경험 → **C**
   - 사소하고 쉽게 고칠 수 있음 → **D**
   - 사용자에게 보이는 영향 없음, 일회성 → **E**
3. **불확실하면 한 티어 올림한다, 곧 round up.** C를 B로 과도하게 보증하는 비용은 작지만, A를 C로 과소 보증하는 비용은 바로 이 오버레이가 막으려는 실패 모드다.
4. **작업 도중 범위가 바뀌면 재분류한다.** "대시보드 수정"이 auth 경로를 건드리도록 커지면, 멈추고 다시 티어를 매긴다. 새 게이트가 변경 전체에 적용된다.

A와 B등급에서는 `dependency-design`으로 결합도가 실패의 영향을 어디까지 넓히는지 확인한다.

## Declaring the Tier

리뷰어가 어떤 게이트 세트를 확인해야 하는지 알 수 있도록, 작업 시작 시점에 티어를 명시한다:

- 계획이 필요한 작업의 경우 **계획**에 명시.
- 리뷰어가 올바른 게이트가 실행되었는지 검증하도록 **PR description**에 명시한다. `pull-request` 참조.
- baseline 기록을 위해 **commit context**에 명시한다. `commit-rules` 참조.

검토 기록에 적용한 등급, 실제 검토자, 필수 검증 결과를 남긴다.
