# 절차적 모델링

지오메트리 노드 및 MCP를 통한 Blender의 수정자 기반 워크플로를 사용하여 암석, 건물, 초목, 도로, 지형, 파이프, 케이블 및 공상 과학 패널에 대한 절차적 에셋 생성

예술적으로 연출 가능한 변형을 갖춘 파라메트릭 에셋. 지오메트리 노드 우선순위. 게임 수출용 베이크.

## 적용할 작업

- 바위, 절벽, 지형 특징
- 모듈형 건물 생성
- 도로 및 경로 시스템
- 파이프/케이블 네트워크
- SF 패널 어레이
- 식생 배치 시스템

## 작업 순서

```
Define Parameters → Build Procedural System → Validate Variations
    → Realize/Bake → Optimize → Export
```

## 시스템 카테고리

| 시스템 | 기본 도구 | 출력 |
|--------|--------------|--------|
| 바위 | 지리 노드 + 노이즈 | 정적 메시 |
| 건물 | 지리적 노드 스택 | 모듈러 조각 |
| 도로 | 곡선 + 지리 노드 | 메시 스트립 |
| 파이프 | 메시로 곡선 | 네트워크 |
| 식생 | 스캐터 GN | 인스턴스화/베이크한 |
| SF 패널 | 배열 + 무작위 | 트림 시트 지리 |

## 록 세대

```
Base shape (ico sphere) → Displace (multi-scale noise)
    → Decimate → Subdivide (selective) → Weighted Normal
    → Variation: seed input controls all noise
```

노출: `seed`, `scale`, `roughness`, `density`

## 빌딩 세대

```
Footprint curve → Extrude floors → Window boolean pattern
    → Balcony probability → Roof type switch → Material ID
```

게임 키트용 바닥 모듈별로 별도의 메시를 출력합니다.

## 도로 시스템

```
Centerline curve → Resample → Cross-section profile
    → Bridge blend at intersections → UV follow curve
```

## 파이프/케이블 네트워크

```
Node graph points → Connect minimum spanning → Curve segments
    → Profile sweep → Collision offset → Clamp size range
```

## SF 패널

```
Grid subdivide → Random inset/extrude → Bevel
    → Panel index → Material variation
    → Bake to trim sheet layout
```

## 변형 테스트

매개변수 극단에서 테스트:
- 최소 규모/밀도
- 최대 규모/밀도
- 시드 0, 42, 9999, 재현성 확인

## 게임 수출 결정

| 접근 | 언제 |
|----------|------|
| Blender에서만 절차적 유지 | 반복 단계 |
| 단일 변형 실현 | 표준 게임 소품 |
| 베이크 다중 시드를 LOD 변형으로 사용 | 배경의 다양성 |
| 노드 그룹을 엔진으로 내보내기 | 엔진이 지원하는 경우에만 |

## MCP 연동

1. MCP를 통해 절차 시스템 구축
2. MCP를 통해 시드/밀도 매개변수 설정
3. MCP를 통해 지오메트리 실현
4. 변형당 쿼리 출력 폴리카운트
5. 수출실현 메시

## 제약 조건

### 필수 작업
- 재현성을 위해 시드 노출
- 최소/최대 매개변수 범위 테스트
- 게임엔진 내보내기 전 알아두기
- 실현 후 최적화, asset-optimization
- 생산 개요의 문서 매개변수 범위

### 피해야 할 작업
- 검증 없이 실현되지 않은 지오메트리 노드를 게임으로 내보내기
- 성능 테스트 없이 무한한 변형 가능
- 수동 영웅 품질이 필요한 절차
- 절차적 출력에 대한 UV 계획 건너뛰기
- 시드 제어 없이 무작위로 하드코드

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 지리 노드 패턴 | [geometry-nodes](../geometry-nodes/guide-ko.md) | 노드 설정 |
| 환경 통합 | [environment-artist](../environment-artist/guide-ko.md) | 장면 배치 |

## 관련 지침

[geometry-nodes](../geometry-nodes/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [blender-modeler](../blender-modeler/guide-ko.md)

검색어 `procedural modeling`, `procedural rock`, `procedural building`, `terrain`, `road`, `pipe`, `cable`, `sci-fi panel`, `parametric`.
