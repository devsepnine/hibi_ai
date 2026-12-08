---
description: Create a commit following project conventions and security rules
allowed-tools: Bash, Read, Grep
model: haiku
effort: low
---

커밋 생성을 위한 얇은 진입점이다. 사용자가 명시적으로 커밋을 요청할 때 호출한다.

**필수 준수 3원칙. 항상 적용하며 절대 제거하지 않는다:**
1. **이모지와 AI 생성 표기 금지.** AI를 공동 저자로 추가하거나 AI 생성 마커를 넣지 않는다. 사람 공동 저자는 저장소 규칙에 따라 기록한다.
2. **사용자가 명시적으로 요청한 경우에만 커밋**. 작업 완료 후 자동 커밋은 절대 금지.
3. **커밋 형식.** 저장소의 기여 지침을 우선한다. 저장소에서 정하지 않은 형식과 티켓 처리 방식은 `commit-rules`의 기본값을 따른다.

시크릿 발견 시 **즉시 커밋을 중단하고** 위치를 명시한다.

**전체 커밋 컨벤션은 `commit-rules` skill을 source of truth로 삼아 따른다.**
