---
name: eval-harness
description: Eval-driven development with capability and regression suites and pass@k metrics. Use when evaluating AI output or running eval suites. 평가 프레임워크, 회귀 테스트, AI 평가, 성능 측정.
---

# Eval Harness Skill

Claude Code 세션을 위한 형식화된 평가 프레임워크로, EDD, 즉 eval-driven development 원칙을 구현한다.

## 철학

Eval-Driven Development는 eval을 "AI 개발의 단위 테스트"로 다룬다:
- 구현 BEFORE 기대 동작 정의
- 개발 중 지속적으로 eval 실행
- 변경마다 회귀 추적
- 신뢰성 측정에 pass@k 메트릭 사용

## 실행 가능한 스크립트

저장소를 검사할 때는 저장소 루트에서 다음 변수를 설정한다. 설치본을 검사할 때는 어느 디렉터리에서든 `skills_dir="$HOME/.claude/skills"`로 설정한다. 두 스크립트 모두 Python 3.9 이상을 사용하며, 트리거 검사는 실행 환경에 설치된 스킬로 `claude` CLI를 구동한다.

```bash
skills_dir="$PWD/src/skills"
```

### 스킬 설명이 실제로 트리거되는가

이 검사는 설명을 보고 선택적으로 호출하는 스킬에 사용한다. 시작할 때 항상 불러오는 스킬은 세션 입력에 지침이 포함됐는지 확인하고 실제 응답을 평가한다. 이 경우 `Skill` 호출 기록이 없어도 지침이 적용될 수 있다.

```bash
python3 "$skills_dir/eval-harness/scripts/trigger_eval.py" --skill do-178c \
  --eval-set "$skills_dir/do-178c/evals/trigger-eval.json" --timeout 300 --jobs 4
```

eval set 은 `{"query": ..., "should_trigger": true|false}` 의 JSON 리스트이고,
측정 대상 스킬 옆 `<skill>/evals/trigger-eval.json` 에 둔다. 실행 산출물이 아니라
추적되는 입력이므로 gitignore 대상인 `workspace/` 에는 둘 수 없다. 남이 clone
할 수 없는 세트는 회귀 게이트를 재실행 불가능하게 만든다.
자체 점검과 평가 질의는 각각 빈 임시 디렉터리에서 시작한다. 초기 파일이 필요하면 `--cwd`로 픽스처 디렉터리를 지정한다. 각 질의에 같은 파일을 복사한다. 기존 디렉터리를 지정한다. 복사본 안을 가리키는 상대 symlink와 파일 간 hard link 관계도 유지한다. 절대 symlink와 복사본 밖을 가리키는 링크는 코드 4로 거부한다. linked worktree와 서브모듈의 `.git` 파일은 원본 index를 가리키므로 독립 픽스처를 사용한다. 복사한 모든 Git 저장소의 작업 트리와 Git 메타데이터는 복사본 안에 있어야 한다. 외부를 가리키는 `core.worktree`가 있으면 질문을 실행하기 전에 종료한다.
각 질의를 nested `claude -p` 로 실행하고, 스트림에서 `input.skill` 이 스킬
**디렉터리명**과 일치하는 `Skill` tool_use 를 찾는다. 런타임이 내보내는 값은
frontmatter 의 `name:` 이 아니라 디렉터리명이다.

이 스크립트가 강제하는 두 게이트, 그리고 이것이 없는 하네스가 측정처럼
보이지만 측정이 아닌 숫자를 내놓는 이유:

- **양방향 자기검증.** 채점 전에 알려진 양성이 발동하고 알려진 음성이 발동하지
  않음을 먼저 증명한다. 둘 중 하나라도 실패하면 exit 2 로 끝나고 점수를 아예
  보고하지 않는다. "dirty" 를 보고할 수 없는 검출기의 "clean" 은 아무것도
  증명하지 않는다.
- **완료 추적.** 스킬이 선택되지 **않았다**고 증언할 수 있는 것은 자기 답변까지
  도달한 실행이다. 오류 보고 없이 subtype이 `success`인 `result` 이벤트가 있고 CLI도 정상 종료해야 한다.
  스킬이 발동하지 않았고 `is_error: true`이면 subtype이 `success`여도 INCONCLUSIVE로 기록한다. 타임아웃은
  `result` 를 아예 내보내지 않고, `error_max_turns` 는 턴 예산이 먼저 소진된
  것이다. **발동하지 않은** 행이 이렇게 끝나면 INCONCLUSIVE 이며 PASS 도 FAIL 도
  아니다. 반면 **발동한** 행은 이후 실행이 죽었어도 기대값대로 채점된다. 발동은
  뒤이은 실패가 취소하지 못하는 증거이므로, 느린 양성은 재실행 대상이 아니라
  PASS 다. 이것이 없으면 모든 should-NOT 질의가 공허하게 통과한다.

거짓 실패를 만들어내는 가장 흔한 설정은 기본값이 6인 `--max-turns`다. nested 세션은
`CLAUDE.md`를 로드하면 스킬을 평가하기 전에 그 파일이 지시하는 `git status` 같은 사전 점검에 턴을 쓸 수 있다. subtype 규칙이 없던 때는
`--max-turns 2` 로 돌리면 eval set 전체가 `tools=["Bash","Bash"], skills=[]` 인
FAIL 로 돌아왔다. 현재 규칙에서는 그런 행이 exit 3의 INCONCLUSIVE이고, 게이트
탐침이 같은 식으로 죽으면 exit 2 다. 어느 쪽이든 설명에 대한 판정이 아니라 턴
예산이 만든 인공물이다. 미발동 상태에서 `error_max_turns`로 끝난 INCONCLUSIVE 행만 예산을 늘려 다시 실행한다. 이미 발동한 행의 판정은 유지한다.

Exit status: 0 정상, 1 FAIL 존재, 2 자기검증 게이트 실패, 3 INCONCLUSIVE 존재,
4 하네스 자체가 실행되지 못함. PATH 에 `claude` 가 없거나 eval set 을 쓸 수 없는 경우다.
INCONCLUSIVE 행은 `--timeout` 을, subtype 이 그렇게 말하면 `--max-turns` 를
늘려 순차 재실행한 뒤에 숫자를 인용한다. 부분 배치는 점수가 아니다.

측정 대상은 작업 사본이 아니라 **설치된** 설명이다. nested 세션은
`~/.claude/skills/` 를 읽고, `src/skills/` 같은 저장소 경로는 Claude Code 가
로드하는 위치가 아니다. 수정한 스킬을 먼저 설치·동기화하지 않으면 이전 설명을
채점하게 된다.

Claude Code 세션 안에서는 중첩 `claude -p`가 시작을 거부해서, 모든 행이
stderr에 `Claude Code cannot be launched inside another Claude Code session`을 남기고
INCONCLUSIVE로 끝난다. 하네스는 Claude Code 밖의 터미널에서 실행한다. 세션 안에서
돌리려면 자식 프로세스의 환경에서 세션 식별 변수를 지워야 한다. 예:
`env -u CLAUDECODE -u CLAUDE_CODE_CHILD_SESSION -u CLAUDE_CODE_SESSION_ID -u CLAUDE_PID -u CLAUDE_CODE_ENTRYPOINT -u CLAUDE_CODE_MESSAGING_SOCKET -u CLAUDE_CODE_MESSAGING_TOKEN -u CLAUDE_CODE_SESSION_ATTENDED -u CLAUDE_CODE_EXECPATH python3 "$skills_dir/eval-harness/scripts/trigger_eval.py" ...`.
이는 안전장치를 일부러 끄는 것이므로 사용자가 동의할 때만 한다.

**실제 런타임 발동 측정.** `skill-creator` 플러그인의 `run_eval` 로 대체하지 말 것: 런타임이 절대 내보내지
않는 `<name>-skill-<uuid>` 문자열을 매칭하고, 첫 tool call 이 Skill/Read 가
아니면 즉시 포기하며, nested stderr 를 버린다. 그래서 안정적이고 그럴듯하며
무의미한 숫자를 돌려준다. 세 결함 모두 이미 upstream 에 패치까지 붙어 각각
독립적으로 올라와 있다: `anthropics/skills` #1419는 uuid 매칭, #1559는 첫 tool
call로 `run_eval.py:137-141`·`150-154`를 인용하고, #1478은 버려진 실패를 판정으로
기록한 것이다. 여기서 새로 제출할 것은 없다.

### 스킬 목록 예산

```bash
python3 "$skills_dir/eval-harness/scripts/skill_budget.py" "$skills_dir"
```

저장소의 한 줄 문자열은 Python 표준 라이브러리로 측정한다. 블록 스칼라 등 복합 YAML은 PyYAML이 있는 Python으로 실행한다. `uv`를 사용할 때는 위 명령의 `python3`를 `uv run --with pyyaml python`으로 바꾼다. 지원하지 않는 구문이나 잘못된 frontmatter는 해당 파일과 종료 코드 2로 보고한다.

`SLASH_COMMAND_TOOL_CHAR_BUDGET`에 양의 정수를 지정하면 해당 글자 수를 상한으로 검사한다. 기본 상한은
`floor(context_window * 4 * 0.01)`, 200K 윈도우에서 8,000자. 초과 시 절삭은
**스킬 단위 전부-아니면-전무**다: 예산에 들어가지 못한 스킬은 `- name` 만 남고
설명을 잃으므로 자동 트리거가 완전히 멈춘다. 초과면 exit 1, 사용 오류는 exit 2
로 갈라서 잘못된 경로가 예산 초과로 읽히지 않게 했다. 200자 작성 목표를 넘는
설명과 디렉터리명과 어긋나는 `name:` 도 함께 표시한다.

이 스크립트가 담고 있는 두 사실, 둘 다 설명 작성 방식을 바꾼다:

- `when_to_use` 는 `description` 에 이어붙여 한 문자열로 측정되므로, 트리거
  어휘를 그쪽으로 옮겨도 절약되지 않는다.
- 길이는 UTF-16 단위로 세므로 한글 음절 1자가 ASCII 1자와 같다. 한국어 트리거
  어휘는 예산 효율이 높다.

## Eval 타입

### Capability Evals
Claude가 이전에 못 했던 것을 할 수 있는지 테스트:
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
변경이 기존 기능을 깨뜨리지 않도록 보장:
```markdown
[REGRESSION EVAL: feature-name]
Baseline: SHA or checkpoint name
Tests:
  - existing-test-1: PASS/FAIL
  - existing-test-2: PASS/FAIL
  - existing-test-3: PASS/FAIL
Result: X/Y passed (previously Y/Y)
```

## Grader 타입

### 1. Code-Based Grader
프로젝트에 정의된 검사 명령을 실행하고 종료 코드를 보존한다. 아래 Bash 예시는 npm 프로젝트에서 테스트 러너가 경로 필터를 받는 경우에 해당한다.

```bash
set -e
grep -qF "export function handleAuth" src/auth.ts
npm test -- auth
npm run build
```

### 2. Model-Based Grader
Claude를 사용해 개방형 출력을 평가:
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
수동 리뷰 플래그:
```markdown
[HUMAN REVIEW REQUIRED]
Change: Description of what changed
Reason: Why human review is needed
Risk Level: LOW/MEDIUM/HIGH
```

## 메트릭

### pass@k
"k 시도 중 적어도 한 번 성공"
- pass@1: 첫 시도 성공률
- pass@3: 3 시도 내 성공
- 일반 목표: pass@3 > 90%

### pass^k
"k 시도 모두 성공"
- 신뢰성 기준이 더 높음
- pass^3: 3회 연속 성공
- 크리티컬 패스에 사용

## Eval 워크플로우

### 1. 정의: 코딩 전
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

### 2. 구현
정의된 eval을 통과하도록 코드를 작성한다.

### 3. 평가
```bash
# Run capability evals
[Run each capability eval, record PASS/FAIL]

# Run regression evals
npm test -- existing

# Generate report
```

### 4. 리포트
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

## 통합 패턴

### 구현 전
```
/eval define feature-name
```
`.claude/evals/feature-name.md`에 eval 정의 파일 생성

### 구현 중
```
/eval check feature-name
```
현재 eval을 실행하고 상태를 보고

### 구현 후
```
/eval report feature-name
```
전체 eval 리포트 생성

## Eval 저장

프로젝트에 eval 저장:
```
.claude/
  evals/
    feature-xyz.md      # Eval definition
    feature-xyz.log     # Eval run history
    baseline.json       # Regression baselines
```

## 모범 사례

1. **코딩 BEFORE eval 정의**: 성공 기준에 대한 명확한 사고를 강제
2. **자주 eval 실행**: 회귀를 빨리 잡는다
3. **pass@k 시간 추적**: 신뢰성 추세 모니터링
4. **가능하면 코드 grader 사용**: 결정론적 > 확률적
5. **보안에는 사람 리뷰**: 보안 체크는 절대 완전 자동화하지 말 것
6. **eval은 빠르게 유지**: 느린 eval은 실행되지 않는다
7. **코드와 함께 eval 버전 관리**: eval은 1급 아티팩트

## 예시: 인증 추가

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
