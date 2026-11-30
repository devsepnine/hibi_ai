---
description: Review security and quality across the requested change scope. Checks hardcoded secrets, input validation, injection risks, code style violations.
allowed-tools: Read, Grep, Bash, Glob
model: sonnet
effort: medium
---

# Code Review

매 회차 사용자가 요청한 비교 범위와 요구사항을 `code-reviewer` 에이전트에 전달한다. 미커밋 작업 검토에는 HEAD 대비 추적 파일 변경과 관련 미추적 파일을 포함한다. 브랜치 리뷰는 지정된 기준과 대상을 비교하고 로컬 수정이 범위에 들면 함께 검토한다. 심각도 순으로 해당 파일과 줄, 수정안을 보고한다.

호출 방법: 코드를 작성하거나 수정한 직후 `code-reviewer` 에이전트에 위임한다. CRITICAL 또는 HIGH 이슈 발견 시 커밋을 차단한다.

필수 원칙: 보안 취약점이 있는 코드는 절대 승인하지 않는다.

**전체 리뷰 기준은 `coding-standards` skill의 references/review-checklist.md를 source of truth로 삼아 따른다.**
