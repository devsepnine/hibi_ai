# 에셋 최적화

내보내기 전에 폴리곤 수, 토폴로지, UV 효율, 재질 수와 이름, 컬렉션을 확인하고 게임용 에셋을 최적화한다.

정해진 예산에 맞게 지오메트리를 정리하고 내보낼 수 있는 상태인지 검수한다.

## 적용할 작업

- 매번 내보내기 전에
- 모델링 완료 후
- LOD 세대
- 현장 전반의 성과 감사
- 배송 전 검증

## 작업 순서

```
Audit → Identify Issues → Fix → Re-Audit → LOD Generation → Validation Report
```

## 감사 체크리스트

가능한 경우 MCP 장면 쿼리를 통해 실행합니다.

### 지오메트리
- [ ] 삼각형 수와 예산 [폴리카운트 예산](../shared/polycount-budgets-ko.md)
- [ ] 중복된 버텍스가 병합되었습니다.
- [ ] 느슨한 지오메트리가 제거되었습니다.
- [ ] 비다양체 고정
- [ ] 내부 면이 삭제되었습니다.
- [ ] 적용된 변환, 배율 1,1,1

### UV
- [ ] 팩 효율성 > 75%
- [ ] 텍셀 밀도 일관성
- [ ] 의도하지 않은 중복 없음

### 재질
- [ ] 예산 범위 내에서 집계
- [ ] 사용하지 않은 슬롯 없음
- [ ] 이름은 `MAT_` 규칙을 따릅니다.

### 조직
- [ ] `SM_` 접두사로 명명된 모든 개체
- [ ] 컨벤션별로 정리된 컬렉션
- [ ] `COL_Collision`의 충돌 메시

## 최적화 기술

| 이슈 | 수정 |
|-------|-----|
| 예산 초과 | 보이지 않는 지역 제거, 데시메이트, 베이크 세부정보 |
| 평평한 표면에 삼각형 개수가 많음 | subdiv/베벨 세그먼트 줄이기 |
| 많은 드로우 콜 | 재질 병합; 아틀라스 텍스처 |
| 지오메트리 반복 | 인스턴스로 변환 |
| 헤비 모디파이어 | 전략적으로 적용 및 병합 |

## LOD 세대

```
LOD0: Full detail (hero)
LOD1: 50% tris — remove micro-bevels, small greebles
LOD2: 25% tris — decimate modifier; preserve silhouette
LOD3: 10% tris — impostor/card or simple proxy
```

명명: `SM_Asset_LOD0`, `SM_Asset_LOD1` 등

모디파이어 사용:
- 하드 서피스용 평면 모드
- 유기농의 축소 모드
- 데시메이션 후에는 항상 실루엣을 확인하세요.

## 모디파이어 정리

내보내기 전:
1. 엔진당 모디파이어 지원으로 스택 OR 내보내기 적용
2. 사용하지 않는 모디파이어 제거
3. 인스턴스가 필요하지 않은 경우 미러/배열 축소
4. 모디파이어가 계속 살아있는 문서

## 현장 감사 보고서 템플릿

```markdown
## Optimization Report: [Asset/Scene]

**Total Triangles:** [count] (budget: [target])
**Draw Calls (materials):** [count]
**Objects:** [count]
**Issues Fixed:** [list]

### Per-Object Breakdown
| Object | Tris | Materials | Status |
|--------|------|-----------|--------|
| SM_... | ... | ... | PASS/FAIL |
```

## MCP 연동

1. MCP를 통해 객체당 폴리카운트 쿼리
2. MCP를 통해 재질 개수 쿼리
3. MCP를 통해 정리 작업 실행
4. MCP를 통해 LOD 복제본 생성
5. MCP 장면 트리를 통해 명명 규칙을 확인합니다.

## 제약 조건

### 필수 작업
- 내보내기 전에 전체 검증 실행
- 생산 개요에 폴리카운트 문서화
- 게임에서 주요 에셋에 대한 LOD 생성
- 내보내기 전에 모든 비다양체 수정
- 출력 검증 보고서

### 피해야 할 작업
- 예산 확인 없이 내보내기
- 테스트 없이 메시 변형을 소멸합니다.
- 충돌 프록시 제거
- 명명 규칙 유효성 검사 건너뛰기
- 애니메이션 요구 사항 이하로 영웅 얼굴/손 최적화

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 전체 검증 | [에셋 검수 항목](../shared/validation-checklist-ko.md) | 최종 게이트 |
| 폴리카운트 예산 | [폴리카운트 예산](../shared/polycount-budgets-ko.md) | 예산 설정 |
| LOD 전략 | [LOD 전략](lod-strategies-ko.md) | LOD 생성 |

## 관련 지침

[export-pipeline](../export-pipeline/guide-ko.md), [blender-modeler](../blender-modeler/guide-ko.md), [uv-workflow](../uv-workflow/guide-ko.md)

검색어 `optimize`, `optimization`, `polycount`, `LOD`, `cleanup`, `performance`, `game ready`, `validate`, `triangle count`.
