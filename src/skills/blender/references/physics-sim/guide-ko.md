# 물리 시뮬레이션

강체와 연체, 제약 조건과 파괴 시뮬레이션을 설정한다. 셀 파쇄로 만든 파편과 시뮬레이션 캐시를 다룬다.

의도한 프레임에 파괴가 일어나도록 하고 안정적인 결과를 캐시에 베이크한다.

## 적용할 작업

- 강체 상호 작용 및 붕괴
- 연체 흔들림/러버/심플 소프트 소품
- 파괴 및 잔해, 세포파괴 / 미리 절단된 파편
- VFX 광택 이전의 사전 시각화 물리학

## 작업 순서

```
Simplify collision meshes → Assign rigid/soft bodies
  → Constraints → Passive settings → Bake → Art-direct → Export cache
```

## 강체 빠른 규칙

| 역할 | 설정 참고사항 |
|------|----------------|
| 액티브 | 잔해 이동 / 소품 |
| 패시브 | 바닥, 벽, 무거운 앵커 |
| 볼록 껍질 | 빠르고 대략적인 |
| 메시 | 정확하고 무겁다 |

- 시뮬레이션 전에 스케일 적용
- 크기에 맞는 여백을 사용하세요
- 컬렉션: `COL_Physics_[Shot]`

## 제약 조건

- 기계 링크용 힌지/고정/모터
- 파괴 비트에 대한 깨지기 쉬운 제약
- 이름: `RBCON_[Object]_[Type]`

## 파괴 접근법

```
1. Pre-cut shards (cell fracture or manual)
2. Island meshes as active rigid bodies
3. Passive shell until trigger frame
4. Animate trigger (force / keyframed activation)
5. Bake → cleanup interpenetrations
```

## 연체

- 단순하고 부드러운 소품을 선호합니다. 의류에는 `cloth-sim`를 사용하십시오.
- 모양을 유지하기 위한 목표 가중치
- 소프트 + 충돌 객체 필요

## 베이크 / 수출

- 렌더링 전에 캐시하는 베이크
- 영화 잔해를 위한 Alembic/USD
- 게임의 경우: 베이크 키 포즈 또는 플립북; 거의 라이브 Blender 물리학

## 제약 조건

### 필수 작업
- 규모를 적용합니다. 단순화된 콜라이더 사용
- 최종 배송 전 베이크
- 의도적으로 파괴를 유발, 프레임

### 피해야 할 작업
- 고해상도 조각 메시를 활성 콜라이더로 사용
- 무제한 샤드 수
- 최종 렌더링을 위해 시뮬레이션을 굽지 않은 상태로 둡니다.

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 강체 사전 설정 | [강체 사전 설정](rigid-body-presets-ko.md) | 해당 작업 시 |
| 파괴 파이프라인 | [파괴 파이프라인](destruction-pipeline-ko.md) | 해당 작업 시 |
| Sim 베이크 체크리스트 | [Sim 베이크 체크리스트](sim-bake-checklist-ko.md) | 해당 작업 시 |

## 관련 지침

[vfx-fx](../vfx-fx/guide-ko.md), [cloth-sim](../cloth-sim/guide-ko.md), [animation](../animation/guide-ko.md), [export-pipeline](../export-pipeline/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md)

검색어 `physics`, `rigid body`, `soft body`, `destruction`, `fracture`, `debris`, `constraint`, `simulation bake`, `collapse`.
