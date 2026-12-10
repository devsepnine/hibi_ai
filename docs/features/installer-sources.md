# 인스톨러 Sources 화면

GUI의 **소스 관리**와 TUI의 `Manage Sources`에서 번들, Git, 로컬 소스를 본다. 양쪽 화면은 추가, 수정, 제거와 동기화에 같은 모델을 사용한다.

소스 추가, 수정, 제거 도중 설정 저장이 실패하면 오류 창에서 원인을 확인할 수 있다. 메시지가 창보다 길면 `j`와 `k` 또는 방향키로 스크롤한다. Enter 또는 Esc로 닫고 설정 파일을 복구한 뒤 재시도한다. 추가와 수정은 입력한 값이 남고, 제거는 선택한 소스가 그대로 목록에 남는다.

### `sources-screen`: 소스 목록과 삭제

- **위치**: Sources 전체 화면, 맨 위 줄은 항상 `bundled  [Built-in]`, 아래에 사용자 소스, 하단에 키 안내와 동기화 결과
- **별칭**: 소스, sources, sources.yaml, 소스 관리, 소스 삭제, q 안 먹힘, 라이트 테마에서 제목이 안 보임
- **UI 문구**: `"Sources"`, `"bundled"`, `"[Built-in]"`, `"[Git]"`, `"[Local]"`, `"(stale)"`, `"[a]Add"`, `"[e]Edit  [r]Remove"`, `"[f]Sync all"`, `"[Esc]Back"`, `"Remove this source?"`, `"Source removed, but cache cleanup failed: {}"`, `"Failed to load sources.yaml: {}"`, `"Source dir lacks expected structure, skipping: {}"`, `"Failed to resolve source: {}"`, `"sources.yaml exceeds 64KB size limit"`
- **컨트롤**: `"[a]Add"` → `source_start_add`, `"[e]Edit"` → `source_start_edit`, `"[r]Remove"` → `source_start_remove`, `"[f]Sync all"` → `source_start_sync`, `"[Esc]Back"` → `handle_sources_key`, 삭제 확인 y → `handle_source_confirm_key`
- **코드 경로**:
  - GUI: `tools/installer/src/gui/sources.rs`에서 목록을 그리고 `tools/installer/src/gui/source_forms.rs`에서 입력을 받는다.
  - TUI: `tools/installer/src/ui/sources.rs` → `render_list`, 삭제 확인은 `tools/installer/src/ui/source_wizard.rs` → `render_confirm_remove`
  - 상태 / 핸들러: `tools/installer/src/cli/mod.rs` → `dispatch_key` 가 Sources 계열 뷰를 `tools/installer/src/app/sources.rs` 로 넘긴다
  - 상태 / 핸들러: `tools/installer/src/app/sources.rs` → `handle_sources_key`
  - 데이터: ~/.hibi/sources.yaml, 쓰기 `tools/installer/src/source/config.rs` → `save_config`, 읽기 `tools/installer/src/source/config.rs` → `load_config` 를 `tools/installer/src/app/mod.rs` → `load_init_data` 와 `tools/installer/src/source/mod.rs` → `resolve_cached_sources` 가 각각 부른다
  - 데이터: 마지막 Git 소스 항목을 삭제하면 백그라운드에서 해당 URL과 브랜치의 캐시를 정리한다. 다른 작업이 캐시를 사용 중이면 캐시를 보존하고 경고를 표시한다. 이전 버전이 만든 URL 단위 캐시는 오프라인 호환을 위해 보존한다.
- **테스트**: `tools/installer/src/app/sources.rs`, `tools/installer/src/source/config.rs`, `tools/installer/src/source/git.rs`, `tools/installer/tests/gui_smoke.py`
- **함정**: Sources 화면에서 q 를 누르면 꺼지지 않고 첫 화면으로 감 → 이 화면의 q 는 Esc 와 같은 뒤로가기다, 근거: `tools/installer/src/app/sources.rs` → `handle_sources_key`
- **함정**: 라이트 테마에서 Sources 와 대화상자 제목이 안 보임 → 제목 색을 테마 색이 아닌 흰색으로 고정했다, 근거: `tools/installer/src/ui/sources.rs` → `render_list`
- **함정**: bundled 줄에서 e · r 이 반응 없음 → 번들 소스는 읽기 전용이라 안내에서도 빠진다, 근거: `tools/installer/src/ui/sources.rs` → `render_footer`
- **함정**: 같은 이름의 컴포넌트가 내 소스 것으로 바뀜 → sources.yaml 의 마지막 항목이 가장 높은 우선순위로 덮는다, 근거: `tools/installer/src/fs/scanner/mod.rs` → `merge_scanned`
- **공유 의존**: `tools/installer/src/source/config.rs` → `SourceEntry`
- **관련**: `source-wizard`, `source-sync`, `cli-picker`

### `source-wizard`: 소스 추가와 수정 단계

- **위치**: Sources 위 대화상자 순서. Git 은 `Add Source` → `Git URL` → `Git Branch (optional)` → `Subdirectory (optional)` → `Map To`, Local 은 `Local Path` 다음부터 같다
- **별칭**: 소스 추가, git 소스, 로컬 소스, 브랜치, root, map_to, 소스 수정, 숫자 키
- **UI 문구**: `"Add Source"`, `"Git repository"`, `"Local directory"`, `"Git URL"`, `"Git Branch (optional)"`, `"Local Path"`, `"Subdirectory (optional)"`, `"Map To"`, `"Map all files to (optional):"`, `"output-styles"`, `"[Enter] Skip  [Esc] Cancel"`, `"[Enter] Confirm  [Esc] Cancel"`, `"Git URL must not contain credentials"`, `"Only HTTPS git URLs are allowed"`, `"Branch name must not start with '-': {}"`, `"Invalid branch name: {}"`, `"Path traversal (..) not allowed in root"`, `"Path traversal (..) not allowed in source path: {}"`, `"Source path resolves to inside ~/.claude/: {}"`, `"Local source directory does not exist or cannot be accessed: {}"`
- **컨트롤**: `"Git repository"` → `handle_source_type_key`, `"Local directory"` → `handle_source_type_key`, 입력 Enter → `source_input_submit`, Esc → `source_cancel`, Map To 의 숫자와 Enter → `finish_with_map_to`
- **코드 경로**:
  - UI: `tools/installer/src/ui/source_wizard.rs` → `render_text_input`, `tools/installer/src/ui/source_wizard.rs` → `render_map_to_select`
  - 상태 / 핸들러: `tools/installer/src/app/sources.rs` → `handle_source_input_key`
  - 상태 / 핸들러: `tools/installer/src/app/source_wizard.rs` → `submit_url`, `tools/installer/src/app/source_wizard.rs` → `submit_root`, `tools/installer/src/app/source_wizard.rs` → `finish_with_map_to`
  - 데이터: 검증 `tools/installer/src/source/config.rs` → `validate_git_url`, 저장 `tools/installer/src/source/config.rs` → `save_config`, 저장 뒤 `tools/installer/src/app/sources.rs` → `source_start_resolve`
- **테스트**: `tools/installer/src/app/source_wizard.rs`, `tools/installer/src/source/config.rs`, `tools/installer/src/cli/tests.rs`, `tools/installer/tests/gui_smoke.py`
- **함정**: `git@github.com:...` 주소를 넣으면 credentials 오류 → `@` 가 들어간 URL 을 자격 증명으로 보고 거부하며 https 만 받는다, 근거: `tools/installer/src/source/config.rs` → `validate_git_url`
- **함정**: 소스를 수정하면 기존 map_to 가 사라짐 → TUI Map To 단계의 Enter는 매핑 없음으로 저장한다. GUI는 편집 중 기존 매핑을 표시한다, 근거: `tools/installer/src/app/source_wizard.rs` → `finish_with_map_to`
- **함정**: 수동으로 작성한 매핑의 결과가 비어 보임 → 정의되지 않은 매핑 값은 건너뛴다, 근거: `tools/installer/src/fs/scanner/mod.rs` → `parse_map_to`
- **함정**: 로컬 경로를 ~/.claude 안으로 주면 거부됨 → 설치 대상 안의 소스는 막는다, 근거: `tools/installer/src/source/config.rs` → `validate_local_path`
- **공유 의존**: `tools/installer/src/source/config.rs`
- **관련**: `sources-screen`, `source-sync`

### `source-sync`: 소스 동기화와 git 캐시

- **위치**: Sources 화면에서 `f`, 가운데 `Syncing sources...` 스피너 뒤 하단에 소스별 결과 줄
- **별칭**: 동기화, sync, 업데이트 받기, stale, 캐시, 오프라인, fetch 실패, 취소
- **UI 문구**: `"Syncing sources..."`, `"Resolved sources"`, `"Sync thread crashed"`, `"Cancelled"`, `"bundled: local"`, `": stale"`, `": updated"`, `"Git sync failed, using stale cache: {}"`, `"git is not installed or not in PATH"`, `"timed out after {}s"`
- **컨트롤**: `"[f]Sync all"` → `source_start_sync`, TUI의 q는 `tools/installer/src/cli/mod.rs` → `handle_source_syncing`에서 취소 신호를 보낸다. Sources 화면에서 동기화 결과가 표시되면 `i`로 전문을 열고 `j`와 `k`로 스크롤한다.
- **코드 경로**:
  - UI: `tools/installer/src/ui/source_wizard.rs` → `render_syncing`, 결과 줄은 `tools/installer/src/ui/sources.rs` → `render_footer`
  - 상태 / 핸들러: `tools/installer/src/app/sources.rs` → `source_start_sync` 가 스레드에서 `tools/installer/src/source/mod.rs` → `sync_all_sources` 를 돌리고 재스캔한다
  - 상태 / 핸들러: `tools/installer/src/app/sources.rs` → `check_source_sync`
  - 업데이트 확인: `tools/installer/src/source/updates.rs` → `SourceUpdateChecks`
  - 데이터: `cache_path_for`는 Git URL과 브랜치 조합마다 `~/.hibi/cache/git/` 아래에 캐시를 만든다. `clone_or_update`는 fetch 시각을 `.hibi_last_fetch`에 기록한다.
- **테스트**: `tools/installer/src/source/mod.rs`, `tools/installer/src/source/git.rs`, `tools/installer/tests/cli_smoke.py`, `tools/installer/tests/gui_smoke.py`
- **함정**: 대상을 고르기 전에는 동기화 뒤 컴포넌트가 보이지 않음 → 동기화는 대상 CLI를 선택한 상태에서만 해당 목록을 재스캔한다, 근거: `tools/installer/src/app/sources.rs` → `source_start_sync`
- **함정**: 오프라인에서 동기화하면 `(stale)` 이 붙음 → fetch 실패 때 이전 clone 이 있으면 그것을 stale 로 쓴다, 근거: `tools/installer/src/source/mod.rs` → `resolve_git`
- **업데이트 안내**: GUI와 TUI는 시작할 때 캐시를 읽고, `auto_update`가 켜져 있으면 백그라운드에서 공식 라이브러리와 Git 소스의 업데이트를 확인한다. 처음 내려받아야 하는 Git 소스는 자동 확인을 꺼도 양쪽에 동기화 안내가 표시된다. GUI에서는 알림을 눌러 상세 내역을 열고 **모두 동기화**를 누른다. TUI에서 알림이 뜨면 `U`로 상세 내역을 열고 닫은 뒤 `R`로 동기화할 수 있다. 열린 상세 화면에도 검사 결과가 들어오는 대로 표시된다. 작업 공간에서 동기화 오류가 발생하면 `U`에서 오류 전문을 확인할 수 있다.
- **수동 동기화**: 자동 갱신을 꺼도 `Sync`와 `hibi --sync`는 원격 소스를 갱신한다. 공식 카탈로그가 없는 번들도 작업 공간에서 GUI의 **모두 동기화**나 양쪽의 `R`로 동기화할 수 있다. 명령은 소스별 결과를 출력하고 실패한 소스가 있으면 0이 아닌 코드로 종료한다.
- **최초 Git 검사**: 자동 검사와 수동 복제는 같은 캐시 경로를 기준으로 경로별 Git 설정을 적용한다. 자동 검사는 원격 리비전을 확인한 뒤 검사에 사용한 저장소를 제거한다. 검사 중에도 미공개 캐시를 목록에서 제외하고 번들 작업 공간을 열 수 있다.
- **함정**: upstream 이 history 를 다시 쓴 뒤 동기화가 실패 → shallow 캐시라 ff merge 가 불가능했다, 근거: `f9b7b31`
- **Git 캐시 갱신**: 최초 복제는 최종 경로에서 진행하며 게시가 끝날 때까지 목록에서는 해당 캐시를 사용하지 않는다. 기존 캐시는 같은 상위 디렉터리의 임시 체크아웃에서 갱신해 새 파일 속성과 기존 sparse checkout 설정을 적용한다. 원본과 임시 체크아웃의 유효 설정이 일치하는지 확인한 뒤 Git 훅과 필터를 실행한다. 새 체크아웃을 최종 경로에서 검증하고 임시 설정 변경을 Git 잠금 아래 반영한 뒤 게시한다. 검증이나 게시가 실패하면 이전 체크아웃과 이미 반영한 설정을 복원한다.
- **Git 훅과 필터**는 원래 `HOME`과 `XDG_CONFIG_HOME`을 받는다. 동기화가 제공한 `PATH`로 호출한 `git config`는 임시 전역 설정을 사용한다. 직접 지정한 전역 설정 경로도 같은 임시 파일로 연결한다. 절대 경로로 Git을 실행하거나 셸에서 설정 파일을 직접 열면 이 연결을 거치지 않는다.
- **목록 스캔 잠금**: 실제로 소비하는 경로는 파일을 읽기 전에 경로와 심볼릭 링크가 거치는 Git 캐시를 잠그고 전체 스캔이 끝날 때까지 유지한다. 컴포넌트와 MCP, 플러그인, 훅 정의에 같은 기준을 적용하며 로컬 소스와 번들의 링크도 포함한다. 소비하지 않는 제외 항목과 연결되지 않은 최초 캐시 검사는 목록을 막지 않는다. 소비 경로의 링크가 64개를 넘거나 캐시가 미게시 상태이면 오류를 표시한다.
- **변경 대상 잠금**: 파일 설치와 삭제, 자동 정리, 설정 및 기록 저장은 실제로 바꾸는 Git 캐시를 배타로 잠근다. 중간 링크와 읽기 판단에 사용하는 기록은 공유 잠금으로 보호한다. 잠금은 실패 시 복원까지 유지한다. 소스로 읽는 캐시와 변경 대상이 겹치거나 다른 reader 또는 writer가 사용 중이면 변경을 적용하지 않는다. 링크 자체를 제거할 때는 저장 위치를 보호하고 링크 대상의 내용은 보존한다.
- **설치 전 검증**: 선택한 Git 원본이 목록에 표시했던 내용과 실행 권한을 유지하는지 확인한다. 훅은 실행 파일과 등록 정의인 `hook.yaml`을 함께 확인한다. Git 소스의 심볼릭 링크는 중간 경로와 실제 대상이 있는 캐시까지 잠근다. 설치 파일은 임시 파일로 복사한 뒤 다시 확인하고, 변경을 감지하면 설치 대상에 반영하기 전에 오류를 표시한다.
- **동기화 재시도**: Git 설정 반영 도중 종료되면 다음 동기화에서 미게시 설정을 복원하고 해당 작업이 만든 Git 잠금을 정리한다. 이미 게시가 끝난 경우에는 반영된 설정을 유지한다.
- **훅 재설치**: Hibi가 기록한 등록은 변경된 이벤트와 제한 시간에 맞춰 갱신한다. 등록 도중 종료되면 다음 훅 설치나 제거에서 실제 설정에 맞춰 소유권 기록을 복구한다. 사용자 등록과 소유권 기록이 없는 다른 이벤트의 등록은 보존한다.
- **취소**: 수동 동기화는 GUI의 **취소** 또는 TUI의 `q`로 취소한다. 진행 중인 소스 작업은 마무리한다. 남은 소스는 캐시로 갱신하고, 다른 프로세스가 캐시를 쓰고 있으면 작업 공간을 다시 열도록 안내한다. 취소 후 자동 갱신된 목록에서 새 항목은 체크가 해제된 상태로 표시된다.
- **선택 유지**: 사용자가 해제한 항목은 공급 소스나 훅의 디렉터리 이름이 바뀌어도 해제 상태를 유지한다. 이전에 변경이 없던 항목이 수정되면 새 목록의 기본 선택을 따른다. `CLAUDE.md` 같은 Claude 설정 파일은 직접 선택해야 한다. 실행 파일을 공유하는 훅은 등록 이벤트별로 선택을 유지한다. 체크한 MCP나 플러그인의 소스 또는 정의가 바뀌면 다시 검토할 수 있게 체크를 해제한다.
- **공유 의존**: git 실행 파일, `tools/installer/src/source/git.rs` → `git_output`
- **관련**: `cli-flags`, `sources-screen`, `component-list`
