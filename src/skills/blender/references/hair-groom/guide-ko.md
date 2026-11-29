# 헤어 그루밍

곡선, 파티클 헤어, 지오메트리 노드 및 게임 헤어 카드 워크플로우를 사용하여 Blender에서 헤어 및 털 손질. MCP를 통해 캐릭터, 생물, 실시간 헤어 카드에 사용

믿을 수 있는 머리카락 흐름. 두피 커버. 게임용 카드. 영화용 곡선/입자.

## 적용할 작업

- 캐릭터 두피 털, 턱수염, 눈썹
- 생물 모피 / 갈기 / 수염
- 게임 헤어 카드 생성 및 배치
- 시네마틱 커브/파티클 그루밍

## 작업 방식 선택

```
Target = Game / real-time  → Hair cards (+ optional proxy curves)
Target = Cinematic        → Curves or particle hair + materials
Target = Both             → High groom → bake cards / textures
```

## 워크플로우, 게임 카드

```
Scalp mesh → Guide curves → Card strips along flow
  → Atlas UVs → Alpha/normal hair texture → LOD cards → Export
```

## 워크플로우, 시네마틱

```
Scalp → Particle/curve groom → Clump/frizz/noise
  → Hair shader (melanin/roughness) → Render test → Cache if needed
```

## 신랑 원칙

1. 흐름 우선, 플라이어웨이 전 기본 방향
2. 밀도 계층, 조밀한 루트, 제어된 팁
3. 덩어리, 머리카락이 스파게티가 아닌 그룹으로 읽혀짐
4. 실루엣, 가닥 수보다 외형이 더 중요
5. 두피 출혈, 헤어라인 탈모 방지

## 카드 지침

| LOD | 카드, 가이드 | 메모 |
|-----|---------------|-------|
| 영웅 클로즈업 | 80~200 | 계층화된 껍질 |
| 표준 | 30~80 | 주요 대중 |
| 먼 | 8 ~ 20 | 캡 + 스트립 몇 개 |

- 이름: `SM_HairCard_[Region]`
- 아틀라스: `T_Hair_[Name]_RGBA`, A의 알파
- Eevee 미리보기에는 불투명 클립이나 해시를 선호합니다.

## 이름 규칙

- 가이드: `CRV_HairGuide_[Region]`
- 카드: `SM_HairCard_[Region]`
- 컬렉션: `COL_Hair_[Character]`

## 제약 조건

### 필수 작업
- 헤어라인 확립 및 조기 이별
- 카드 UV를 아틀라스 레이아웃에 일치시킵니다.
- 게임 카메라 각도에서 실루엣 테스트

### 피해야 할 작업
- 어디서나 균일한 카드 너비
- 두피 근처 뿌리 밀도 건너뛰기
- 기본 질량 이전에 세부적인 플라이어웨이

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 헤어 카드 아틀라스 | [헤어 카드 아틀라스](hair-card-atlas-ko.md) | 해당 작업 시 |
| 신랑 흐름 영역 | [두피 흐름 영역](groom-flow-regions-ko.md) | 해당 작업 시 |
| 시네마틱 대 게임 | [시네마틱 vs 게임 헤어](cinematic-vs-game-ko.md) | 해당 작업 시 |

## 관련 지침

[character-artist](../character-artist/guide-ko.md), [creature-artist](../creature-artist/guide-ko.md), [materials](../materials/guide-ko.md), [texture-workflow](../texture-workflow/guide-ko.md), [rendering](../rendering/guide-ko.md)

검색어 `hair`, `groom`, `fur`, `hair cards`, `particle hair`, `curves hair`, `scalp`, `bangs`, `beard`, `whiskers`.
