# 리토폴로지

스컬프팅이나 하이 폴리 모델링이 끝난 뒤, 리깅과 UV 전개 전에 사각면 중심의 로우 폴리 메시를 만든다. 변형에 맞는 에지 루프와 폴리곤 흐름을 설계한다.

애니메이션 변형, UV와 성능을 고려해 토폴로지를 정리한다.

## 적용할 작업

- 스컬프팅 하이 폴리 캐릭터/생물 이후
- 리깅 이전에 메시 변형
- 실루엣을 유지하면서 폴리 감소
- 부울 또는 스캔 정리에서 토폴로지 수정

## 작업 순서

```
High-Poly Reference → Guide Setup → Block Retopo → Loop Refinement
    → Pole Placement → Triangle Cleanup → Validation → UV Handoff
```

## 리토폴로지 방법

| 방법 | 최고의 대상 | 속도 |
|--------|----------|-------|
| 수동, 폴리 빌드 도구 | 주요 캐릭터 | 천천히, 최고의 품질 |
| Shrinkwrap 리토폴로지 | 생물, 유기 | 중간 |
| 쿼드 리메쉬, 복셀 | 빠른 블록아웃 리토폴로지 | 빠르며 정리가 필요함 |
| 인스턴트 메시, 외부 | 배경 에셋 | 빠르게 |
| 대칭 리토폴로지 | 양자 캐릭터 | 중간 |

생산 기본값: 영웅용 수축 포장이 포함된 수동; 쿼드 리메시 + 배경 정리.

## 에지 루프 규칙

- 루프는 근육/변형 방향을 따릅니다.
- 주요 양식 변경당 하나의 루프
- 변형 영역에서 가장자리 길이를 균일하게 유지
- 극에서 루프 리디렉션, 최소 3개의 모서리가 만나기
- 머리 뒤, 겨드랑이, 사타구니에 막대를 숨깁니다.

## 극 관리

| 위치 | 허용됨 | 피하다 |
|----------|------------|-------|
| 머리 꼭대기 | 3~5극 | |
| 눈 안쪽 코너 | 극을 리디렉션 | 모퉁이에 직접 기둥 |
| 어깨 | 3개 모서리 기둥 숨김 | 삼각근의 별 패턴 |
| 무릎 뒤 | 극이 증가함 | 무릎 앞쪽에 폴 |

## 삼각정책

- 변형되지 않는 정적 메시의 삼각형 OK
- 얼굴, 관절, 손가락에서 삼각형를 쿼드로 변환
- 변형 표면에는 엔곤가 없습니다.
- 숨겨진 부분의 삼각형, 머리카락 밑의 두피, 입 내부

## 폴리카운트 타겟

[폴리카운트 예산](../shared/polycount-budgets-ko.md)를 참조하세요. 레토포는 예산이 집행되는 곳이다.

## Shrinkwrap 리토폴로지 설정

```
1. Duplicate high-poly to reference collection (hidden in render)
2. Create retopo mesh with Poly Build / manual extrude
3. Shrinkwrap modifier → Target: high-poly
4. Snap to face with project individual elements
5. Validate shrinkwrap distance (no intersection)
```

## 검수 항목

- [ ] 모든 변형 영역에서 쿼드 지배적
- [ ] 에지 루프 지원 계획된 리그 조인트
- [ ] 비다양체 지오메트리 없음
- [ ] 실루엣이 하이 폴리 참조와 일치합니다.
- [ ] 예산 내 폴리카운트
- [ ] 허용되는 위치에 기둥 배치
- [ ] 메시 매니폴드 및 방수, 필요한 경우

## MCP 연동

1. MCP를 통해 리토폴로지 메시 객체 생성
2. MCP를 통해 수축 포장 모디파이어 적용
3. 리토폴로지 중 면/에지 개수 쿼리
4. MCP 렌더링/쿼리를 통해 실루엣 비교
5. `COL_Geo_LowPoly` 컬렉션으로 전송

## 제약 조건

### 필수 작업
- 리깅가 메시를 변형하기 전의 리토폴로지
- 실루엣 유지 vs 하이 폴리 참조
- 표정, 캐릭터에 대한 루프 계획
- 폴리카운트 예산 시행
- UV 통과 전 매니폴드 검증

### 피해야 할 작업
- 수동 정리 없이 자동으로 복구되는 주요 에셋
- 변형면에 엔곤를 그대로 둡니다.
- 참조에 대한 검증 건너뛰기
- 리그 요구 사항을 모르는 리토폴로지
- 균일한 밀도, 얼굴/손의 밀도 증가

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 페이셜 리토폴로지 | [페이셜 리토폴로지](facial-retopo-ko.md) | 캐릭터 얼굴 |
| 게임 대 영화 | [게임 대 영화 토폴로지](game-cinematic-topo-ko.md) | 예산 결정 |

## 관련 지침

[character-artist](../character-artist/guide-ko.md), [creature-artist](../creature-artist/guide-ko.md), [sculpting](../sculpting/guide-ko.md), [uv-workflow](../uv-workflow/guide-ko.md)

검색어 `retopo`, `retopology`, `edge loop`, `quad`, `topology`, `animation ready`, `poly reduction`, `remesh`.
