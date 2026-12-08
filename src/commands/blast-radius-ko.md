---
description: Find what a diff could break beyond itself before it merges, and verify the safety claim at the evidence level required for its tier.
argument-hint: "[file | symbol | PR number]"
allowed-tools: Read, Write, Grep, Glob, Bash, Agent
model: sonnet
effort: high
---

# Blast Radius

머지 전에 파일, 심볼, PR 번호 중 `$ARGUMENTS`로 지정한 대상을 검토한다. 인자가 없으면 커밋되지 않은 변경과 ignore되지 않은 미추적 파일을 확인한다. 작업 트리가 깨끗하면 PR 대상 브랜치 또는 확인한 저장소 기본 브랜치를 기준으로 `git diff <base>...HEAD`를 사용한다. 기준을 확인할 수 없으면 사용자에게 묻는다.

안전성이 의존하는 사실을 밝히고 `blast-radius` 스킬에서 해당 등급에 요구하는 근거를 제시한다. 그 수준에 못 미치면 `UNPROVEN`으로 표시한다. 확인한 호출자와 API만 인용하고, 입증 스크립트는 요청받은 경우에만 커밋한다.

**전체 방법, 증거 사다리, 보고 형식은 `blast-radius` skill에 있다. 그것을 단일 진실 원천으로 따른다.**
