---
description: Promote a session-derived improvement into the distributed config as a reviewable PR by locating the upstream from the install manifest, gating candidates by blast radius, and opening the PR with its evidence.
argument-hint: "[topic]"
allowed-tools: Read, Write, Edit, Grep, Glob, Bash
model: sonnet
effort: high
---

# Upstream PR

세션에서 얻은 것을 다른 사용자에게 배포되는 설정으로 되돌리기 위한 얇은 진입점이다.
업스트림은 `~/.hibi/install.json` 에서 확인한다. 설치만 한 사용자는 clone이 없다.
대상 CLI의 항목별 설치 기준을 확인해 후보를 모으고, 게이트를 통과시킨 뒤
`improve/<topic>` 브랜치에서 변경을 준비한다.

호출 방법: 배포되는 규칙·스킬·에이전트·커맨드가 바뀌어야 한다는 것이 세션에서 드러났을
때, 또는 개선을 로컬에만 적용해 두어 다른 사용자에게 전달할 필요가 있을 때 실행한다.
`$ARGUMENTS` 가 있으면 그 주제로 범위를 좁힌다.

로컬 변경을 준비하고 diff를 보여준다. 사용자가 해당 커밋을 명시적으로 요청한 경우에만 커밋한다. 공개하기 전에는 비공개 정보를 제거한 내용을 보여주고 해당 push와 PR 생성에 대한 승인을 확인한다.

**먼저 `pull-request` skill을 로드한다. 이 경로를 소유한 스킬이다.** 전체 방법론은 소스 확인, 후보 선별, 4단 게이트, PR 본문 구성을 포함하며 그 스킬의 `references/upstream-config.md` 를 source of truth로 삼아 따른다. 그것이 딛고 있는 규약은 같은 스킬의 §1부터 §7까지에 있다: 제목은 §1, diff에서 도출하는 본문은 §2, 브랜치 네이밍은 §7이다.
