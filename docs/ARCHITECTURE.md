# hibi-ai Architecture Rules

Verified at `cc8978b` · `2026-11-27` · Structural view: `docs/INDEX.md` · Feature map: `docs/FEATURES.md`
Premises: `tools/installer`와 `tools/statusline`은 Cargo workspace를 공유하지 않는 독립 크레이트다. `tools/lint-arch.py`가 일부 경계를 검사한다. `src/`에는 배포 설정과 상태줄 바이너리가 들어 있다.

## How to use these rules

파일을 새 위치에 추가하거나, 새 모듈을 만들거나, unit을 넘는 import를 추가하기 전에:

1. **Units**에서 지금 있는 unit과 import하려는 unit을 찾는다.
2. 두 unit 중 하나라도 이름이 나오는 규칙을 모두 확인한다. `MUST` 위반은 결함이다. `SHOULD` 위반은 PR에 이유를 적는다.
3. **Known violations**에 있는 파일은 선례가 아니다. 그 패턴을 따라 하지 않는다.
4. `python tools/lint-arch.py`가 `Enforced by`에 이 스크립트가 적힌 규칙을 검사하고, Known violations 표를 허용 목록으로 읽는다. description 규칙 2개와 문장부호 규칙은 `python tools/lint-prose.py`가 검사한다. 릴리즈 워크플로가 두 스크립트와 `cargo fmt --check`, `cargo test`를 빌드 전에 실행한다. `arch-tests-placement`, `arch-policy-in-skills`, `arch-file-size`는 리뷰로, `arch-ko-never-installed`는 테스트로 확인한다.

## Units

| Unit | Path | Responsibility | May depend on |
|---|---|---|---|
| `main` | `tools/installer/src/main.rs` | 인자 처리, iced 진입, `--tui` 터미널 셋업과 종료 복원 | `gui`, `app`, `loading`, `ui`, `cli`, `fs` |
| `gui` | `tools/installer/src/gui/` | iced 렌더링과 이벤트 변환, 환경설정 저장과 업데이트 작업 폴링 | `app`, `cli`, `loading`, `component`, `mcp`, `source`, `theme`, `tree`, `fs`의 API와 상수 |
| `app` | `tools/installer/src/app/` | 공유 상태 `App`, 탐색, 필터와 검색, 설치·제거 대상 판정, 소스 위저드 | `component`, `fs`, `mcp`, `paths`, `plugin`, `source`, `target`, `theme`, `tree` |
| `ui` | `tools/installer/src/ui/` | ratatui 렌더링 | `app`, `tree`, `component`, `source`, `mcp`, `plugin`, `theme`, `fs` 상수 |
| `cli` | `tools/installer/src/cli/` | 키 입력 분기와 비대화형 `run_sync` | `app`, `fs`, `loading`, `source`, `ui` |
| `fs` | `tools/installer/src/fs/` | 스캔, 설치·제거, 파일 비교, 설정과 매니페스트 기록, GUI 업데이트 | `component`, `mcp`, `plugin`, `source`, `target`, `paths`, `exec`, `distribution` |
| `loading` | `tools/installer/src/loading/` | 백그라운드 스레드 채널과 대기 화면 상태 | `app`, `fs`, `component`, `mcp`, `plugin`, `process_exec` |
| `process_exec` | `tools/installer/src/process_exec.rs` | 백그라운드 설치·제거의 `ProcessData` 조정 | `app`, `component`, `fs`, `mcp`, `plugin` |
| `source` | `tools/installer/src/source/` | 소스 탐색, 공식 콘텐츠 서명 검증과 캐시, Git 소스와 `sources.yaml` | `paths`, `exec`, `distribution` |
| `distribution` | `tools/installer/src/distribution/` | 배포 공개 키, 다운로드 크기 제한, 압축 해제와 경로 검증 | 외부 크레이트만 |
| `tree` | `tools/installer/src/tree/` | 컴포넌트 목록을 접는 트리 모델 | `component` |
| leaf 타입 | `tools/installer/src/component.rs`, `tools/installer/src/mcp.rs`, `tools/installer/src/plugin.rs`, `tools/installer/src/theme.rs` | 컴포넌트·MCP·플러그인 타입과 색 테마 | 없음 |
| `paths` | `tools/installer/src/paths.rs` | 홈 디렉터리를 얻는 유일한 지점 | 없음 |
| `exec` | `tools/installer/src/exec.rs` | 짧은 외부 커맨드의 공용 실행기, 타임아웃과 정리 포함 | 없음 |
| `target` | `tools/installer/src/target.rs` | 대상 CLI `TargetCli`와 그 설정 디렉터리 | `paths` |
| `statusline` | `tools/statusline/` | stdin JSON을 상태줄로 렌더링하는 독립 바이너리 | 외부 크레이트만 |
| 배포 설정 | `src/` | agents, commands, skills, hooks, mcps, plugins, output-styles, 상태줄 바이너리 | 해당 없음 |

## 설치와 화면 사이의 경계

`main`에서 인자를 먼저 처리한다. 기본 빌드는 `gui` 기능을 켜고 iced 화면을 연다. `--tui` 경로는 crossterm 입력과 ratatui 렌더링을 사용하며 종료 시 원래 터미널 상태를 복원한다.

GUI의 화면 모듈은 `App`을 읽고 메시지를 만든다. `tools/installer/src/gui/actions.rs`가 입력을 변환하고 `tools/installer/src/gui/runtime.rs`가 백그라운드 작업과 창 닫기를 조정한다. TUI의 `tools/installer/src/cli/mod.rs`는 키를 같은 상태 전이로 전달한다.

`tools/installer/src/app/search.rs`와 `tools/installer/src/app/filter.rs`는 표시할 항목을 고른다. `tools/installer/src/app/selection.rs`의 `work_selection`은 화면에 보이는 체크 항목에서 설치·제거 대상을 계산한다. `tools/installer/src/app/removal.rs`는 목록과 대상 경로를 다시 확인한 뒤 대기열을 시작한다. `loading`과 `process_exec`가 작업 실행과 목록 갱신을 이어받는다.

표시 설정의 직렬화와 잠금은 `tools/installer/src/fs/installer/preferences.rs`가 맡는다. GUI 업데이트의 경로 선택과 서명 검증, 번들 교체와 복구는 `tools/installer/src/fs/update/`에 둔다. GUI 런타임은 진행 상태와 결과만 받는다.

## Rules

### `arch-fs-no-app-import`

- **Level**: MUST
- **Rule**: `fs`의 어떤 파일도 `crate::app`을 import하지 않는다.
- **Why**: `fs`→`app` 참조는 `app`↔`fs` 순환을 만든다. 유일한 참조 대상이던 `TargetCli`를 `target` 모듈로 옮겨 해소했다. 2026-10-04 결정.
- **Evidence**: 위반 0건 · `grep -rln "crate::app" tools/installer/src/fs`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-fs-no-ui-import`

- **Level**: MUST
- **Rule**: `fs`는 `crate::ui`를 import하지 않는다.
- **Why**: 화면 없이도 설치 관련 파일과 CLI를 다룰 수 있도록 표시 코드를 분리한다.
- **Evidence**: 0건 · `grep -rn "crate::ui" tools/installer/src/fs`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-ui-reads-state-only`

- **Level**: MUST
- **Rule**: `ui`는 `App` 상태를 읽어 그리기만 하고, `fs`의 함수를 호출하거나 파일 I/O를 하지 않는다.
- **Why**: 코드가 증명함, 위반 0건. 렌더링이 부수 효과를 가지면 다시 그릴 때마다 동작이 바뀐다.
- **Evidence**: `fs` 참조는 상수 `fs::VERSION` 하나뿐, 파일 I/O 0건 · `grep -rn "crate::fs" tools/installer/src/ui | grep -v VERSION` · `grep -rn "std::fs::" tools/installer/src/ui`
- **Exceptions**:
  `tools/installer/src/fs/mod.rs`, 버전 표시에 필요한 `fs::VERSION` 상수 읽기
- **Enforced by**: `tools/lint-arch.py`

### `arch-leaf-modules-no-crate-import`

- **Level**: MUST
- **Rule**: `component`, `mcp`, `plugin`, `theme`, `source`는 크레이트 내부 모듈 가운데 `paths`와 `exec`만 import할 수 있다. `paths`와 `exec`는 크레이트 내부 모듈을 import하지 않는다.
- **Why**: 코드가 증명함, 위반 0건. 이 모듈들은 모든 unit이 가져다 쓰는 바닥이라, 위를 참조하는 순간 순환이 생긴다.
- **Evidence**: 0 edges · `grep -rnE "crate::(app|ui|cli|fs|loading|tree|process_exec)" tools/installer/src/component.rs tools/installer/src/mcp.rs tools/installer/src/plugin.rs tools/installer/src/theme.rs tools/installer/src/source`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-process-spawn-in-fs`

- **Level**: MUST
- **Rule**: 외부 프로세스 실행 호출 `.spawn()`, `.status()`, `.output()`은 `tools/installer/src/exec.rs`와 `tools/installer/src/fs/installer/process.rs`에만 둔다. `Command`를 만드는 것은 어디서든 된다.
- **Why**: 실행 지점을 모아 타임아웃, stdin 차단, 자식 프로세스 정리를 통일한다. 2026-10-04 결정은 `fs`로 통일이었지만 `source`가 내부 import를 하지 않는 leaf라서, 공용 실행기는 내부 의존이 없는 leaf 모듈 `exec`에 두었다. 설치·제거처럼 취소와 정리 콜백이 필요한 프로세스는 `process.rs`가 맡는다.
- **Evidence**: 린트가 검사하는 프로덕션 코드에서 위반 0건. 업데이트 재실행과 릴리스 페이지 열기는 `tools/installer/src/exec.rs`의 `launch`를 사용한다. · `python3 tools/lint-arch.py`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-home-dir-single-source`

- **Level**: MUST
- **Rule**: 홈 디렉터리 경로는 `tools/installer/src/paths.rs`에서만 얻는다.
- **Why**: 경로 계산이 흩어져 있으면 테스트에서 HOME을 바꾸기 어렵고 규칙이 어긋난다. 2026-10-04 결정. 접근 지점은 어떤 unit이든 순환 없이 쓸 수 있도록 내부 의존이 없는 leaf 모듈 `paths`로 정했다.
- **Evidence**: `tools/installer/src/paths.rs` 밖 호출 0건 · `grep -rn "dirs::home_dir(" tools/installer/src`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-config-writes-in-fs-or-source`

- **Level**: MUST
- **Rule**: JSON·YAML 설정 파일 쓰기는 `tools/installer/src/fs/installer/`, `tools/installer/src/fs/manifest.rs`, `tools/installer/src/source/`에서만 한다.
- **Why**: 코드가 증명함, 위반 0건. 사용자 설정을 쓰는 곳이 적어야 덮어쓰기 사고를 추적할 수 있다.
- **Evidence**: 린트가 검사하는 프로덕션의 `fs::write` 위반 0건. 설정 쓰기 경로는 `tools/installer/src/fs/installer/settings.rs`, `tools/installer/src/fs/installer/preferences.rs`, `tools/installer/src/fs/installer/visibility.rs`, `tools/installer/src/fs/manifest.rs`, `tools/installer/src/source/config.rs`에서 확인했다. · `python3 tools/lint-arch.py`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-tests-placement`

- **Level**: SHOULD
- **Rule**: 단위 테스트는 대상 파일 안의 `#[cfg(test)] mod tests`에 두고, 모듈 전체를 엮는 테스트만 `<module>/tests.rs`로 분리한다.
- **Why**: Rust의 일반 관례. 2026-10-04 결정. 렌더링과 키 라우팅 테스트는 파일 하나에 속하지 않아 분리돼 있다.
- **Evidence**: 이름이 `tests`인 인라인 모듈은 파일 57개에서, 같은 이름의 외부 테스트 선언은 파일 3개에서 확인했다. `work_tests`와 `keyboard_tests`처럼 역할을 이름에 넣은 테스트도 있다. · `rg -l "^\s*mod tests\s*\{" tools/installer/src | wc -l` · `rg -l "^\s*mod tests\s*;" tools/installer/src | wc -l`
- **Exceptions**:
  `tools/installer/src/ui/tests.rs`, 모듈 전체 테스트
  `tools/installer/src/cli/tests.rs`, 모듈 전체 테스트
  `tools/installer/src/gui/keyboard_tests.rs`, GUI 키보드 회귀 테스트
  `tools/installer/tests/`, 프로세스와 화면을 띄우는 스모크 테스트
  `tools/installer/src/app/test_support.rs`, 공용 App 픽스처
- **Enforced by**: review

### `arch-file-size`

- **Level**: SHOULD
- **Rule**: Rust 파일의 프로덕션 코드는 빈 줄, 주석, 인라인 `mod tests` 블록을 뺀 300줄 이하로 유지한다. 500줄을 넘으면 결함이다.
- **Why**: `coding-standards`의 soft 300, hard 500 한도. 테스트는 픽스처처럼 길이에서 빠진다. 2026-10-04 rustfmt 도입으로 줄이 늘어 측정 기준을 프로덕션 코드로 맞췄다.
- **Evidence**: 300줄 초과 10개, 500줄 초과 0개. 인스톨러와 상태줄의 `src`에서 Rust 구문 트리로 `#[cfg(test)]` 항목과 주석 줄을 제외하고 비어 있지 않은 줄을 셌다. 전용 테스트 파일과 픽스처도 제외했다.
- **Exceptions**:
  `tools/installer/src/ui/tests.rs`, 테스트 파일
  `tools/installer/src/cli/tests.rs`, 테스트 파일
- **Enforced by**: review

### `arch-statusline-standalone`

- **Level**: MUST
- **Rule**: `tools/statusline`은 인스톨러 크레이트를 의존하지 않고, 인스톨러도 상태줄 코드를 의존하지 않는다.
- **Why**: 코드가 증명함, path 의존과 참조 0건. 상태줄은 Claude Code가 매번 실행하는 별도 바이너리다.
- **Evidence**: 두 Cargo 매니페스트의 로컬 path 의존과 상태줄 소스의 `hibi_ai` 참조 위반 0건. · `python3 tools/lint-arch.py`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-statusline-binaries-rebuilt`

- **Level**: MUST
- **Rule**: `tools/statusline`의 소스를 바꾼 커밋은 `src/statusline`의 바이너리 3개도 `tools/statusline/build.sh`로 다시 빌드해 함께 갱신한다.
- **Why**: 릴리즈 워크플로는 상태줄을 빌드하지 않고 커밋된 바이너리를 그대로 싣는다. 2026-10-04 결정, 수동 빌드 유지.
- **Evidence**: 소스를 마지막으로 바꾼 커밋이 바이너리를 마지막으로 바꾼 커밋과 같거나 그 조상이다 · `python tools/lint-arch.py`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-ko-mirror`

- **Level**: MUST
- **Rule**: `src/` 아래 모든 마크다운에는 같은 위치에 `-ko.md` 한국어 미러가 있다.
- **Why**: 코드가 증명함, 위반 0건. 미러는 개발자 가독용이다.
- **Evidence**: 짝 없는 파일 0개 · `for f in $(find src -name '*.md' ! -name '*-ko.md'); do [ -f "${f%.md}-ko.md" ] || echo $f; done`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-ko-never-installed`

- **Level**: MUST
- **Rule**: 인스톨러는 이름이 `-ko`로 끝나는 파일을 설치 대상에서 뺀다.
- **Why**: 코드가 증명함. 미러가 설치되면 같은 skill이 두 번 로드된다. 판정은 한 함수에만 둬서 두 스캐너가 갈라지지 않게 한다.
- **Evidence**: 판정은 `tools/installer/src/fs/scanner/mod.rs`의 `is_korean_mirror` 한 곳 · `grep -rn 'ends_with("-ko")' tools/installer/src`
- **Exceptions**: none
- **Enforced by**: `tools/installer/src/fs/scanner/mod.rs`와 두 스캐너의 테스트

### `arch-policy-in-skills`

- **Level**: MUST
- **Rule**: 정책과 규범은 skill에 두고, 커맨드는 skill이나 agent에 위임하거나 다른 skill을 참조하는 절차만 담는다.
- **Why**: 정책의 단일 원천을 skill로 유지한다. 2026-10-04 결정, 절차형 커맨드 허용.
- **Evidence**: 위임형과 절차형 분류 · `grep -Li "source of truth" $(ls src/commands/*.md | grep -v -- -ko.md)`
- **Exceptions**:
  `src/commands/bugfix.md`, 절차형 커맨드
  `src/commands/checkpoint.md`, 절차형 커맨드
  `src/commands/orchestrate.md`, 절차형 커맨드
  `src/commands/perf.md`, 절차형 커맨드
  `src/commands/plan.md`, 절차형 커맨드
  `src/commands/refactor.md`, 절차형 커맨드
- **Enforced by**: review

### `arch-skill-layout`

- **Level**: MUST
- **Rule**: skill 디렉터리에는 `SKILL.md`, 각 마크다운의 `-ko.md` 미러, 하위 폴더 `src/skills/<name>/references/`, `src/skills/<name>/assets/`, `src/skills/<name>/scripts/`, `src/skills/<name>/rules/`, `src/skills/<name>/evals/`만 둔다.
- **평가 산출물**: 실행 기록과 benchmark는 저장소 루트의 `skill-evaluations/<skill-name>/`에 보관한다. 이 경로는 Git과 배포 대상에서 제외한다. 재사용할 평가 정의는 기존 `src/skills/<name>/evals/`에 둔다.
- **Why**: 표준 skill 구조로 고정한다. 2026-10-04 결정. 셸 스크립트는 `src/skills/<name>/scripts/`로, 규칙 묶음의 유지보수 안내는 `src/skills/<name>/rules/_README.md`로 옮겼다.
- **Evidence**: 위반 0건 · `python tools/lint-arch.py`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-skill-name-kebab`

- **Level**: MUST
- **Rule**: skill 디렉터리 이름은 kebab-case이고 frontmatter `name`과 같다.
- **Why**: 표준 이름 규칙으로 고정한다. 2026-10-04 결정. `iced_rs`와 `ratatui_rs`를 `iced-rs`, `ratatui-rs`로 바꾸고, 사용자 설치본의 옛 디렉터리는 `tools/installer/src/fs/installer/renamed.rs`가 정리한다.
- **Evidence**: 위반 0건 · `ls src/skills | grep _`
- **Exceptions**: none
- **Enforced by**: `tools/lint-arch.py`

### `arch-description-length`

- **Level**: MUST
- **Rule**: skill과 agent의 `description`은 220자 이하다.
- **Why**: skill 목록은 전체 글자 예산을 넘으면 description이 통째로 빠진다. agent는 그 예산에 들지 않지만 같은 한도를 둔다. 2026-10-04 결정.
- **Evidence**: 위반 0건 · `python tools/lint-prose.py src`
- **Exceptions**: none
- **Enforced by**: `tools/lint-prose.py`

### `arch-description-yaml-quoted`

- **Level**: MUST
- **Rule**: `: `가 들어간 `description`은 YAML 따옴표로 감싼다.
- **Why**: 코드가 증명함, 위반 0건. 따옴표 없는 값 안의 `: `는 YAML이 거부한다.
- **Evidence**: 위반 0건 · `python tools/lint-prose.py src`
- **Exceptions**: none
- **Enforced by**: `tools/lint-prose.py`

### `arch-prose-lint`

- **Level**: MUST
- **Rule**: 기본 검사 대상인 `src/`, `docs/`, `README.md`, `AGENTS.md`의 산문은 em dash, en dash, dash 대신 쓴 하이픈, 괄호를 쓰지 않는다.
- **Why**: 2026-10-04 문장부호 전면 금지 결정. `technical-writing` skill이 규칙을 소유한다.
- **Evidence**: 위반 0건 · `python tools/lint-prose.py`
- **Exceptions**: none
- **Enforced by**: `tools/lint-prose.py`

## Known violations

| Path | Rule | Decision |
|---|---|---|
| `tools/installer/src/ui/mod.rs` | `arch-file-size` | 기존 결정에서 soft 초과를 수용했다. 현재 측정값은 361줄이다. |

같은 기준으로 새로 확인한 300줄 초과 파일은 다음과 같다. 각 파일의 분리 여부는 해당 파일을 변경할 때 리뷰한다.

| 경로 | 프로덕션 줄 수 |
|---|---:|
| `tools/installer/src/cli/mod.rs` | 363 |
| `tools/installer/src/fs/installer/mod.rs` | 317 |
| `tools/installer/src/fs/installer/settings.rs` | 328 |
| `tools/installer/src/gui/actions.rs` | 425 |
| `tools/installer/src/gui/dialogs.rs` | 335 |
| `tools/installer/src/gui/list.rs` | 344 |
| `tools/installer/src/gui/locale.rs` | 329 |
| `tools/installer/src/gui/mod.rs` | 310 |
| `tools/installer/src/ui/list.rs` | 302 |

## Decisions

| Date | Question | Answer |
|---|---|---|
| `2026-10-04` | `fs` 8개 파일이 `TargetCli` 때문에 `app`을 import해 순환이 생긴다 | 규칙은 MUST, `TargetCli`를 `target` 모듈로 옮겨 해소, 완료 |
| `2026-10-04` | 커맨드 27개 중 7개가 절차를 직접 담는다 | 정책은 skill, 절차형 커맨드는 허용 |
| `2026-10-04` | description 220자 초과 4개 | MUST로 두고 4개를 바로 수정, `tools/lint-prose.py`가 길이를 검사 |
| `2026-10-04` | git만 프로세스를 `run_with_timeout` 밖에서 직접 실행한다 | 공용 실행기로 통일. leaf 규칙 때문에 위치는 `fs`가 아니라 leaf `exec`, 완료 |
| `2026-10-04` | `home_dir()` 호출이 6개 파일에 흩어져 있다 | 접근 지점 하나로 모은다. 위치는 leaf 모듈 `paths`, 완료 |
| `2026-10-04` | 테스트가 인라인과 `tests.rs` 분리로 섞여 있다 | Rust 일반 관례: 인라인 기본, 모듈 전체 테스트만 분리 |
| `2026-10-04` | skill 하위 구조와 이름에 예외가 있다 | 표준으로 고정, 완료 |
| `2026-10-04` | 상태줄 바이너리는 수동 빌드 후 커밋된다 | 수동 빌드 유지, 소스 변경 시 바이너리 갱신을 MUST로 |
| `2026-10-04` | rustfmt를 도입할까 | 도입. installer 크레이트만 먼저 포맷하고, statusline은 바이너리를 다시 빌드할 때 함께 포맷한다 |
| `2026-10-04` | rustfmt 이후 테스트를 포함해 300줄을 넘는 파일이 생겼다 | 측정을 프로덕션 코드로 바꿈. 테스트는 길이에서 빠진다 |
| `2026-10-04` | 이름을 바꾼 skill의 옛 디렉터리가 사용자 설치본에 남는다 | 설치 기록에 있는 파일만 지우고 사용자 파일과 그 디렉터리는 남긴다 |
| `2026-10-04` | 번들 원본에서 빠진 파일이 사용자 설치본에 남는다 | 설치 기록에 파일별 SHA-256을 남기고 해시가 같을 때만 지운다. 사용자가 고친 파일과 해시가 없는 파일은 남기고 알린다. `tools/installer/src/fs/installer/unshipped.rs`, v1.22.0 |
| `2026-10-04` | 빠진 파일 정리에서 요청에 없던 동작을 둘까 | 그대로 승인. 판정한 ID는 기록에서 빼서 알림은 한 번만 뜬다. 원본에 타입 디렉터리가 없으면 판정하지 않는다. 타입 디렉터리 자체가 링크인지는 보지 않고 그 아래 링크만 따라가지 않는다. 지우지 못한 파일은 다음 실행에 다시 시도한다. 원본과 같은 내용의 파일은 hibi가 쓴 것으로 본다. trash로 옮기지 않고 바로 지운다 |
| `2026-10-04` | 규칙 검사를 CI에 연결할까 | 릴리즈 워크플로가 빌드 전에 lint 두 개와 fmt, 테스트를 실행한다. 상태줄은 CI 빌드 대신 바이너리 갱신 여부를 검사한다 |
