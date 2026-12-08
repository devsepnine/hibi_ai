---
description: Build or refresh docs/FEATURES.md, a feature map indexed by screen region, user words, and literal UI strings, so a vague report lands on the right files.
argument-hint: "[update]"
allowed-tools: Read, Write, Edit, Grep, Glob, Bash
model: sonnet
effort: high
---

# Feature Map

프로젝트의 증상→코드 기능맵을 작성하는 얇은 진입점이다. 맵이 없으면 사용자에게
보이는 표면에서 안쪽으로 새로 만든다. 맵이 이미 있거나 `$ARGUMENTS` 가 `update`
이면 헤더의 소스 상태를 확인한다. 검증된 커밋이면 맵 범위의 서브모듈 내부 변경과 미추적 소스를 포함해 변경 경로를 추적하고, 미커밋 소스를 포함했거나 상태 기록이 없으면 전체 맵을 재검증한다. 특정 커밋을 요청받으면 해당 커밋에서 비교·검증하고 그 SHA를 기록한다.

호출 방법: 처음 한 번 실행해 맵을 만들고, 이후 기능이 배포되거나 UI 문구가 바뀐
뒤에 실행한다. 결과물은 `docs/FEATURES.md` 이고, 커지면 `docs/features/` 로 분할한다.

조회 포인터 한 줄은 프로젝트 루트 `AGENTS.md`에 넣고, 없으면 새로 만든다.
Claude Code가 원본을 직접 읽는지 확인하고, 필요하면 실제 로드되는 프로젝트 지침 파일에서 상대 경로로 import한다.

인용한 파일을 직접 읽고, 각 UI 문구를 소스의 텍스트나 유효한 JSON 카탈로그에서 디코딩한 값과 대조한다. 함정마다 근거를 인용한다.

**전체 방법론과 문서 템플릿은 `feature-map` skill을 source of truth로 삼아 따른다.**
