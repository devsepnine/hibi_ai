# 기본 모델링

편집 모드, 모디파이어와 컬렉션을 사용해 정밀 모델링, 블록아웃, 메시 정리와 장면 구성을 수행한다.

형상을 편집할 때는 원본을 보존하고, 사용 가능한 작업은 Blender MCP로 실행한다.

## 적용할 작업

- 블록아웃 및 기본/보조 형상 패스
- 분야 전문가가 다루지 않는 일반 메시 편집
- 장면 구성, 컬렉션, 인스턴스
- 모디파이어 스택 관리
- 정리: 병합, 노멀, 느슨한 지오메트리
- 스내핑 및 수치 입력을 통한 정밀 모델링

## 핵심 워크플로우

```
1. Scene Setup     → Collections, scale reference, naming
2. Blockout        → Primitives, mirror, array
3. Shape Refinement → Edit mode or modifier-based edits
4. Modifier Stack  → Non-destructive detail
5. Cleanup         → Merge, normals, manifold check
6. Handoff         → UV/materials or discipline specialist
```

## 장면 구성

MCP를 통해 즉시 설정:

```
COL_Project
├── COL_Reference      # Scale refs, ortho images
├── COL_Blockout       # Temporary blockout meshes
├── COL_Geo            # Final geometry
├── COL_Collision      # Proxy meshes
└── COL_Instances      # Empties/collections for instancing
```

명명: [명명 규칙](../shared/naming-conventions-ko.md)

## 모디파이어 스택 철학

선호하는 순서, 아래에서 위로:

```
1. Mirror          # Symmetry
2. Array           # Repetition
3. Solidify        # Thickness
4. Boolean         # Cuts (prefer live booleans until export)
5. Bevel           # Edge detail
6. Weighted Normal # Hard surface shading
7. Subdivision     # Only when topology supports it
```

**규칙:**
- 내보내기 준비까지 부울을 라이브로 유지합니다.
- 토폴로지가 완성된 경우에만 미러 적용
- 루프를 지원하지 않고 여러 하위 서핑을 쌓지 마십시오.
- 복잡한 경우 객체 사용자 정의 속성에 모디파이어 목적을 문서화하세요.

## 편집 모드 필수 사항

| 작업 | 사용 시기 |
|-----------|----------|
| 돌출, E | 얼굴에 깊이 추가 |
| 삽입, 나 | 패널라인, 프레임 |
| 루프 잘라내기, Ctrl+R | 해상도 추가 |
| 칼, K | 맞춤형 컷 |
| 거리별로 병합 | 중복 정리 |
| 노멀 다시 계산 | 셰이딩 문제 수정 |

MCP를 통해: 동등한 작업을 실행합니다. UI.에 대해 설명하지 마세요

## 정밀 모델링

- 적절하게 그리드/정점/가장자리에 스냅을 활성화합니다.
- 정확한 치수를 위해 숫자 입력을 사용하세요.
- 모듈식 정렬을 위해 커서를 세계 원점으로 설정
- 부울 연산 전에 배율 적용
- 건축적 정확성을 위해 직교 뷰 사용

## 인스턴스화 전략

| 방법 | 사용 사례 |
|--------|----------|
| 연결된 중복, Alt+D | 변형 가능성이 있는 동일한 소품 |
| 수집 인스턴스 | 모듈식 키트 조각 |
| 지오메트리 노드 | 절차적 분산, geometry-nodes 참조 |
| 어레이 모디파이어 | 선형 반복 |

반복되는 요소의 경우 중복 지오메트리보다 인스턴스를 선호합니다.

## 맞춤형 노멀

- 적절한 각도, 30°-60°로 자동 스무딩 활성화 하드 서피스
- 추가 지역이 없는 하드 서피스용 가중 노멀 모디파이어
- 베벨 제어를 위해 날카로운 모서리를 명시적으로 표시합니다.
- 리토폴로지 핸드오프 전에 사용자 정의 분할 노멀 지우기

## 청소 체크리스트

- [ ] 거리별 병합, 임계값: 기본값 0.0001m
- [ ] 느슨한 지오메트리 제거
- [ ] 내부 면 삭제
- [ ] 노멀 외부에서 다시 계산
- [ ] 모디파이어가 의존하는 경우 스케일 적용
- [ ] 매니폴드를 확인하고 의도하지 않는 한 구멍이 없음
- [ ] 삼각형 수와 예산 확인

## MCP 연동

```
1. Create mesh objects via MCP
2. Apply modifiers via MCP
3. Query polycount after each major edit
4. Organize into collections via MCP
5. Duplicate to backup collection before destructive ops
```

참조 [Blender MCP 연동 규칙](../shared/mcp-integration-ko.md)

## 제약 조건

### 필수 작업
- 내보내기 단계까지 비파괴적인 작업 흐름
- 즉시 객체에 `SM_` 접두사 이름 지정
- 블록아웃를 최종 지역과 별도로 유지
- 부울/내보내기 전에 변환 적용
- 핸드오프 전 토폴로지 검증

### 피해야 할 작업
- 실루엣이 승인되기 전에 블록아웃 삭제
- 모든 모디파이어를 조기에 적용하십시오.
- 기본 이름인 Cube.001을 그대로 둡니다.
- 스케일 참조가 없는 모델
- 정리 패스 건너뛰기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 모디파이어 심층 다이빙 | [모디파이어 스택 참조](modifier-stack-ko.md) | 복잡한 모디파이어 체인 |
| 장면 구성 | [장면 구성](scene-organization-ko.md) | 큰 장면 |
| 파이프라인 | [에셋 제작 공통 절차](../shared/asset-pipeline-ko.md) | 단계 상황 |

## 핸드오프 포인트

| 가이드로 | 언제 |
|----------|------|
| hard-surface | 기계/공상과학 디테일 패스 |
| environment-artist | 모듈식 환경 조각 |
| character-artist | 유기적인 인간 형태 |
| uv-workflow | 토폴로지 잠김, UV 준비 완료 |
| asset-optimization | 내보내기 전 성능 패스 |

## 관련 지침

[hard-surface](../hard-surface/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md), [uv-workflow](../uv-workflow/guide-ko.md)

검색어 `model`, `blockout`, `edit mode`, `modifier`, `collection`, `mesh`, `primitive`, `snap`, `pivot`, `scene organization`.
