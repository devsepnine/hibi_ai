# 지오메트리 노드

지오메트리 노드로 식생, 건물, 파이프, 케이블과 산포 시스템을 절차적으로 만든다. 반복 작업을 재사용할 노드 그룹으로 구성한다.

매개변수로 에셋을 조절하고 인스턴싱 비용을 관리한다.

## 적용할 작업

- 산란 시스템, 암석, 초목, 파편
- 파라메트릭 건물, 도로, 파이프, 케이블
- 고유한 모델링이 없는 절차적 변형
- 무작위 배정을 통한 키트 조립
- 대규모 장면에서 비파괴 반복

## 작업 순서

```
Define Parameters → Build Node Tree → Create Node Group (GN_)
    → Test Variations → Bake/Instance Decision → Export Integration
```

## 노드 그룹 표준

- 접두사: `GN_[System]_[Descriptor]`
- 필요한 입력, 시드, 밀도, 스케일 범위만 노출
- 그룹 이름 또는 사용자 정의 속성의 문서 입력 범위
- 버전 노드 그룹: `GN_Scatter_Rocks_v02`

## 핵심 패턴

### 분산 시스템
```
Mesh Surface → Distribute Points on Faces → Instance on Points
    → Randomize Rotation (Z) → Randomize Scale → Realize (optional)
```

### 건물 발전기
```
Floor Count (input) → Repeat Mesh → Stack Instances
    → Window Cut Pattern → Material Variation → Output
```

### 케이블/파이프 라우팅
```
Curve Input → Curve to Mesh (profile) → Subdivide → Set Material
    → Multiple curves from single path node
```

### 암석층
```
Ico Sphere → Displace (noise) → Decimate → Instance Scatter
```

## 무작위화

| 매개변수 | 일반적인 범위 |
|-----------|---------------|
| 스케일 | 0.8 ~ 1.2, 균일 또는 축당 |
| 회전 Z | 0~360° |
| 밀도 | m²당 0.1~2.0 |
| 종자 | 재현성을 위한 정수 |

항상 아트 디렉션 반복을 위한 그룹 입력으로 시드를 노출하세요.

## 성과 규칙

| 시나리오 | 접근 |
|----------|----------|
| 게임 수출 | 인스턴스 실현 → 데시메이트 → 메시 내보내기 |
| 배경 분산 | 인스턴스를 유지하세요. 개수 제한 |
| 영웅 절차 | 엔진용 베이크 ~ 정적 메시 |
| 뷰포트 미리보기 | 인스턴스 수 제한 속성 |

## 재사용 가능한 시스템 라이브러리

| 그룹 | 목적 |
|-------|---------|
| GN_Scatter_Objects | 일반 표면 분산 |
| GN_Array_Modular | 선형 모듈식 반복 |
| GN_Curve_Pipe | 곡선을 따른 파이프/케이블 |
| GN_Wall_Variant | 파라메트릭 벽 섹션 |
| GN_식생_클러스터 | 나무/덤불 클러스터링 |

## MCP 연동

1. MCP를 통해 지오메트리 노드 모디파이어 생성
2. MCP를 통해 그룹 입력 구성
3. 쿼리 인스턴스 수 및 최종 폴리카운트
4. MCP를 통한 수출을 위해 지오메트리 실현
5. 전용 컬렉션으로 GN 개체 구성

## 내보내기와의 통합

내보내기 전:
1. 지오메트리 노드 모디파이어 OR 적용
2. 인스턴스 실현 및 OR 병합
3. 엔진이 Unreal HISM를 지원하는 경우 인스턴스로 내보내기

대상 엔진별로 어떤 접근 방식을 문서화합니다.

## 제약 조건

### 필수 작업
- 일회용 트리가 아닌 재사용 가능한 노드 그룹 생성
- 시드와 밀도를 입력으로 노출
- 최소/최대 매개변수 극단에서 테스트
- 엔진이 인스턴스를 지원하지 않는 한 게임 내보내기 전에 Realize/베이크
- `GN_` 접두사가 있는 그룹 이름 지정

### 피해야 할 작업
- LOD/컬링 계획 없이 백만 인스턴스 분산
- 중첩된 실현 작업, 성능 킬러
- 입력되어야 하는 하드코드 값
- 폴리카운트 검증 없이 절차 내보내기
- 경계 값에서 변형 테스트 건너뛰기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 레시피 분산 | [분산 시스템](scatter-systems-ko.md) | 환경 분산 |
| 건물 발전기 | [건물 발전기](building-generators-ko.md) | 건축 절차 |

## 관련 지침

[procedural-modeling](../procedural-modeling/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [blender-modeler](../blender-modeler/guide-ko.md)

검색어 `geometry nodes`, `procedural`, `scatter`, `node group`, `GN_`, `instancing`, `parametric`.
