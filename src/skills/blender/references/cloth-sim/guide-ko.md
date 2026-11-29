# 천 시뮬레이션

캐릭터나 소품에 사용할 의복을 블록아웃하고 천 시뮬레이션과 고정 그룹을 설정한다. 결과는 셰이프 키나 캐시로 베이크한다.

블록아웃, 시뮬레이션, 연출 조정, 베이크 순으로 작업한다. 고정점이 안정적인지, 결과를 엔진에서 재생할 수 있는지 확인한다.

## 적용할 작업

- 드레스, 망토, 코트, 깃발, 배너
- 드레이프가 필요한 캐릭터 의류
- 베이킹 시뮬레이션에서 셰이프 키 또는 Alembic/USD 캐시로
- 애니메이션 내보내기 전 프리롤 정착

## 작업 순서

```
Garment mesh (quad-friendly) → Vertex groups (pin/collide)
  → Cloth modifier settings → Collision objects
  → Pre-roll settle → Sim pass → Art-direct fixes
  → Bake shape keys / cache → Cleanup → Export
```

## 메시 준비

- 쿼드 선호; 변형 영역의 균일한 밀도
- 접힌 부분에 길고 마른 삼각형을 피하십시오.
- 시뮬레이션 전에 스케일 적용
- 신체로부터 보호복을 분리하세요 콜라이더

## 정점 그룹

| 그룹 | 목적 |
|-------|---------|
| `PIN_Cloth` | 앵커, 허리, 어깨, 칼라 |
| `COL_Ignore` | 선택적 비충돌 영역 |
| `STIFF_High` | 신축성을 견뎌야 하는 벨트, 솔기 |

## 설정 스타터

| 봐 | 품질 | 속도 | 벤딩 |
|------|---------|-------|---------|
| 부드러운 드레스 | 8시부터 12시까지 | 1.0 | 낮음 |
| 뻣뻣한 코트 | 5 ~ 8 | 1.0 | 더 높음 |
| 깃발/망토 | 8시부터 10시까지 | 1.0~1.5 | 중저가 |

스케일에 맞게 질량과 공기 점도를 조정합니다. 항상 정산 프리롤을 실행하세요.

## 베이크 타겟

| 대상 | 사용 |
|--------|-----|
| 셰이프 키 | 게임 포즈/몇 프레임 |
| Alembic/USD | 시네마틱 캐시 |
| 아마추어 가중치 | 변형전용으로 변환하는 경우 |

## 제약 조건

### 필수 작업
- 규모를 적용합니다. 긴 시뮬레이션 전에 핀 그룹 정의
- 단순화된 바디 캡슐/메시와 충돌
- 시뮬레이션 후 아트 다이렉트, 조각/교정 키

### 피해야 할 작업
- 초밀도 조각 메시의 심 영웅 천
- 프리롤 건너뛰기, 공중에서 시작/폭발
- 불안정한 원시 캐시 내보내기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 의상 설정 사전 설정 | [의상 설정 사전 설정](cloth-settings-presets-ko.md) | 해당 작업 시 |
| 핀과 충돌 | [핀 및 충돌](pin-and-collide-ko.md) | 해당 작업 시 |
| 베이크 타겟 | [천 베이크 타겟](bake-targets-ko.md) | 해당 작업 시 |

## 관련 지침

[character-artist](../character-artist/guide-ko.md), [physics-sim](../physics-sim/guide-ko.md), [materials](../materials/guide-ko.md), [animation](../animation/guide-ko.md), [export-pipeline](../export-pipeline/guide-ko.md)

검색어 `cloth`, `garment`, `clothing sim`, `fabric sim`, `pin group`, `shape key bake`, `cloth bake`, `dress`, `cape`, `soft clothing`.
