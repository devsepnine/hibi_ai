# 품질 검수

뷰포트 캡처와 검수 목록으로 Blender 에셋을 검토한다. 이름 규칙과 제작 예산을 확인하고 납품 가능 여부를 판정한다.

캡처와 확인 결과를 근거로 납품 가능 여부를 명시한다.

## 적용할 작업

- 수출 또는 전달 전
- 주요 모델링/lookdev 이정표 이후
- 참조 일치 최종 비교
- 주기적인 현장 상태 점검

## 작업 순서

```
Gather brief budgets → Screenshot key angles → Run checklists
  → List defects (severity) → Fix or reject → Re-verify → Verdict
```

## 필수 스크린샷

1. 3/4 영웅 각도
2. 비율이 중요한 경우 직교 또는 프로파일
3. 와이어프레임 또는 폴리 개요, 선택 사항이지만 유용함
4. 재질/라이트 뷰티
5. 대 참조, 참조 작업인 경우

연결되면 MCP를 통해 `get_viewport_screenshot`를 사용하십시오.

## 체크리스트, 필요에 따라 로드

- [에셋 검수 항목](../shared/validation-checklist-ko.md)
- [시각적 일치 체크리스트](../shared/visual-match-checklist-ko.md), 참조 작업
- [명명 규칙](../shared/naming-conventions-ko.md)
- [폴리카운트 예산](../shared/polycount-budgets-ko.md)

## 결함 심각도

| 레벨 | 의미 |
|-------|---------|
| 차단제 | 잘못된 규모, 손상된 노멀, 심각한 예산 실패 |
| 전공 | 실루엣/가독성 문제, 잘못된 피벗 |
| 미성년자 | 명명, 보조 셰이딩, 작은 간격 |
| 참고 | 선택적 광택 |

## 평결 템플릿

```markdown
## QA Verdict: [Asset]

**Result:** SHIP / SHIP WITH NOTES / NO-SHIP
**Budgets:** [tris/textures] vs target
**Screenshots:** [listed]
**Blockers:** ...
**Majors:** ...
**Minors:** ...
**Next actions:** ...
```

## 제약 조건

### 필수 작업
- 명시적인 판결을 내리세요
- 시각적 주장을 위해 스크린샷을 첨부하거나 캡처하세요.
- SHIP로 전환하기 전에 수정 후 다시 확인하세요.

### 피해야 할 작업
- 시각적 작업에 스크린샷이 없는 고무 도장
- 승인 없이 예산 초과 실행 무시

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| Qa 평결 템플릿 | [QA 평결 템플릿](qa-verdict-template-ko.md) | 해당 작업 시 |
| 스크린샷 각도 | [필수 스크린샷 각도](screenshot-angles-ko.md) | 해당 작업 시 |

## 관련 지침

[asset-optimization](../asset-optimization/guide-ko.md), [export-pipeline](../export-pipeline/guide-ko.md), [blender-director](../blender-director/guide-ko.md), [lookdev](../lookdev/guide-ko.md)

검색어 `QA`, `quality assurance`, `review`, `validation`, `checklist`, `screenshot review`, `ship check`, `art review`.
