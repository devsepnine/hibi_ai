---
name: do-178c
description: "DO-178C assurance: risk tiers, derived requirements, traceability, independent verification, structural coverage. Use to decide a change's required rigor and verifier. 안전필수, 리스크 등급, 파생 요구사항, 독립 검증, safety-critical."
---

# DO-178C Assurance Methodology

DO-178C는 항공 소프트웨어 인증 표준이지만, 그 원칙 중 세 가지는 어떤 개발에도 그대로 이식된다. 엄격성은 변경이 가진 위험에 비례해야 하고, 모든 요구사항은 그것을 충족하는 코드와 테스트로 양방향 추적되어야 하며, 작업을 검증하는 사람은 그 작업을 만든 사람이 아니어야 한다. 이 skill은 이 이식 가능한 원칙들만 가져와 실용적으로 적용한다. 인증 문서나 항공 절차를 들여오지 않는다.

이 harness는 이 원칙들이 함축하는 게이트 대부분을 이미 소유하고 있다. 테스트와 커버리지, verification loop, 독립 리뷰 게이트, 결합 규칙, 보안 사인오프가 모두 기존 skill에 들어 있다. 그래서 이 skill은 얇은 overlay다. 새로 추가하는 것은 단 네 가지, 곧 criticality/assurance 티어 다이얼, 양방향 추적성, 구조 커버리지 규율, 파생요구 피드백뿐이고 나머지는 모두 cross-reference로 위임한다.

## When to Use

- 변경이 안전필수이거나 blast radius가 큰 경우, 예를 들어 auth, payments, crypto, 데이터 마이그레이션, 영속 상태, public API 계약.
- 작업에 assurance level을 부여하고 그에 맞춰 엄격성을 조절해야 하는 경우.
- 요구사항, 코드, 테스트 사이의 추적성이 필요한 경우, 곧 forward 또는 backward.
- 검증 엄격성이 위험에 부합하는지 감사하는 경우.

D/E 티어 작업인 외형, 일회성, 실험은 이 skill을 건너뛸 수 있다. 오버헤드가 정당화되지 않는다.

## Delegates To: DRY

이 skill은 harness가 이미 소유한 내용을 다시 서술하지 않는다. SSOT를 가리키고 그 위에 티어 스케일링만 더한다.

| DO-178C concern | Owned by, the existing SSOT | This skill adds |
|---|---|---|
| Requirements baseline | CLAUDE.md "Problem 1-Pager" + `eval-harness` | Tier-gated baseline before A/B work |
| Requirements-based tests | `tdd-workflow` | Trace each test to a requirement |
| Coverage thresholds | `tdd-workflow` | Structural-coverage discipline per tier |
| Verification activity | `verification-loop` | Scale which checks run by tier |
| Independent review | CLAUDE.md "Mandatory post-work review" + `code-reviewer` | `assurance-auditor` + human gate for A-tier; Codex 대체는 Core Flow 6단계 |
| Coupling / dependency direction | `dependency-design` | Tighter scrutiny at A/B |
| Security sign-off | `security-review` | Mandatory for A-tier |
| Configuration management / baselines | `commit-rules` + `pull-request` | Trace key on commits/PRs |

목표-소유자 전체 매핑은 `references/objectives-map.md`에 있다.

## Core Flow

1. **Assurance level을 A부터 E까지 분류한다.** 실패 영향과 blast radius를 판단해 티어를 부여한다. 티어는 이후 모든 단계의 master dial이다. `references/assurance-levels.md` 참조.
2. **Requirements baseline을 수립한다.** A/B 작업의 경우 구현 전에 CLAUDE.md section 1의 Problem 1-Pager를 작성하고 acceptance eval을 확보하며, `eval-harness`를 cross-ref한다. baseline은 추적성이 추적해 들어가는 대상이다.
3. **구현하고 derived requirement를 드러낸다.** 구현 중 spec 아래에서 도입되는 모든 동작, 예를 들어 retry, cache, default, error code는 derived requirement다. 묻어두지 말고 드러낸다. 아래 Derived-Requirement Feedback 참조.
4. **A와 B등급은 양방향 추적 매트릭스를 작성한다.** 모든 요구사항을 그 코드와 테스트로 forward 연결하고, 변경된 모든 unit을 요구사항으로 backward 연결한다. orphan은 표시한다. `references/traceability.md` 참조.
5. **티어 스케일 검증을 실행한다.** 선택한 등급과 프로젝트가 요구하는 검사에는 `verification-loop`를 사용한다. 적용되는 테스트와 커버리지 기준은 `tdd-workflow`를 따른다. 아래 Structural Coverage 참조.
6. **독립 검증을 받는다.** 선택한 등급과 프로젝트의 리뷰 요건을 따른다. 사용 가능한 환경에서는 `code-reviewer`를 사용하고, 그 외에는 `coding-standards`의 `references/review-checklist.md`에 따른 별도 검토나 사람 검토로 진행한다. A와 B등급에는 등급표에 정의된 독립 검토 방식을 적용한다. A등급에는 사람 검토가 필수이며 가능한 환경에서는 `assurance-auditor`도 참여한다.
7. **QA 완료 판정.** 등급별 요건과 프로젝트의 완료 기준을 모두 충족하면 작업을 마친다. 프로젝트가 실제 동작 확인을 요구하면 변경한 기능을 실행하고 관찰한 결과를 기록한다. 제한된 검증의 통과는 실행한 검사에만 적용한다. 남은 필수 검사가 있으면 보고한다. 전체 검증이 필요한 등급은 `verification-loop`의 `READY` 판정을 확인한다. PR 준비가 요청 범위에 포함되면 `pull-request` 체크리스트를 적용한다.

## Assurance Levels

작업 시작 시 실패의 영향을 기준으로 [등급별 기준표](references/assurance-levels-ko.md)에서 티어를 선택한다. 해당 행의 테스트, 추적성, 독립 검토와 보안 요건을 적용한다.

## Structural Coverage

Structural coverage는 테스트가 코드의 어느 부분을 실제로 실행했는지 측정한다. 테스트 완전성에 대한 점검이지 requirements-based test를 대체하지 않는다.

- **Statement coverage**: 모든 statement가 최소 한 번 실행됨.
- **Decision/branch coverage**: 모든 decision의 모든 branch가 양쪽, 곧 true와 false로 실행됨.
- **MC/DC, 곧 Modified Condition/Decision Coverage**: 각 condition이 decision 결과에 독립적으로 영향을 미친다는 것이 증명됨. 이것은 A 티어의 이상이지만, 대부분의 JS/TS/Python 툴체인은 진짜 MC/DC를 측정할 수 없으므로 여기에 게이트를 걸지 않는다. aspirational로 취급한다.

선택한 티어에 필요한 구조적 커버리지를 확인한다. 수치 기준은 `tdd-workflow`를 따른다.

도달 가능한 요구 동작에 테스트가 없으면 `needs-test`로 분류하고 결과를 검증하는 테스트를 추가한다. 도달할 수 없고 요구사항도 없는 코드는 제거한다. 기능 플래그처럼 의도적으로 비활성화한 경로는 비활성 조건과 유지 이유를 기록한다.

## Derived-Requirement Feedback

derived requirement는 spec 아래에서 도입된 동작이다. 요구사항이 명시한 적 없지만 구현이 필요로 하는 무언가다. 흔한 형태는 retry policy, cache, default value, 내부 error code, timeout이다.

규칙은 이렇다. 모든 derived requirement를 spec 소유자에게 드러내어 검토받고, 수용되면 baseline에 편입한다. 패턴은 CLAUDE.md section-3 self-improvement loop와 `MEMORY.md`를 통해 기록한다. 절대 조용히 묻어두지 않는다. 이것은 AI가 요청되지 않은 동작을 슬며시 추가하는 데 대한 직접적인 해독제다. spec 아래의 모든 결정을 드러내도록 강제함으로써 derived-requirement feedback은 구현이 baseline에 대해 정직하게 유지되게 한다.

## Bidirectional Traceability

traceability는 양방향으로 흐른다. **Forward**: 모든 요구사항에는 그것을 구현하는 코드와 그것을 증명하는 테스트가 있어야 한다. gap은 구축되지 않았거나 테스트되지 않은 요구사항을 뜻한다. **Backward**: 변경된 모든 unit은 요구사항으로 추적되어야 한다. 추적 불가능한 변경은 orphan, 곧 scope creep 또는 숨겨진 derived requirement이며 반드시 표시해야 한다.

harness가 이미 생성하는 ID를 trace key로 재사용한다. `commit-rules` / `pull-request`의 ticket ID, `eval-harness`의 eval 이름, `tdd-workflow`의 test 이름. 병렬 ID 체계를 발명하지 않는다. `references/traceability.md` 참조.

## Deep References

- `references/assurance-levels.md`: tier 분류 가이드와 worked example.
- `references/traceability.md`: forward/backward trace 구축 및 감사.
- `references/objectives-map.md`: DO-178C 목표-harness 소유자 전체 매핑.

## Related Skills

이들에 link하고, 내용을 복제하지 않는다.

- `tdd-workflow`: requirements-based test와 coverage 임계값. 숫자를 소유.
- `verification-loop`: 해당 등급의 검사를 실행하고 검증 범위와 결과를 보고한다.
- `eval-harness`: requirements baseline을 형성하는 acceptance eval.
- `dependency-design`: coupling과 dependency-direction 점검.
- `blast-radius`: 머지 전 파손 추적. 증거 사다리 하한이 티어에 따라 달라진다.
- `security-review`: 보안 사인오프, A 티어에서 필수.
- `commit-rules`: commit 규약; commit에 trace key를 실어 나른다.
- `pull-request`: pre-PR checklist와 PR 규약.
- `assurance-auditor` agent / `/do-178c` command: A 티어 작업에 대한 독립 assurance 감사. Claude Code 전용이며, Codex에서는 이 skill을 직접 따르며 별도의 검토 패스로 대체.
