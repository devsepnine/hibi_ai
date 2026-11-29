# 식생

나무, 식물, 잔디 카드, 캐노피 LOD 및 MCP를 통한 게임 친화적인 나뭇잎 아틀라스를 포함한 Blender용 식생 및 나뭇잎 저작

믿을 수 있는 식물. 카드 효율성. 바람에 대비한 피벗. 캐노피 LOD.

## 적용할 작업

- 나무, 관목, 잔디, 담쟁이, 꽃
- 포레스트 키트와 히어로 트리
- 잔디 카드/잎 아틀라스 워크플로우

## 작업 방식 선택

```
Hero tree close-up → Branch hierarchy + leaf cards
Background forest → Billboards / GN instances + heavy LOD
Grass field → Cards + GN scatter
```

## 작업 순서

```
Trunk/branch blockout → Branch levels → Leaf/card placement
  → Atlas materials → Wind vertex colors → LODs → Scatter
```

## 게임플랜트 구조

| 부품 | 메모 |
|------|-------|
| 트렁크 | 불투명; 솔리드 재질 |
| 지점 | LOD 초기에 작은 나뭇가지 병합 |
| 나뭇잎 | 알파 카드; 아틀라스 |
| 임포스터 | 원거리 LOD용 빌보드 또는 베이크한 카드 |

## 아틀라스 규칙

- 하나의 아틀라스에 잎 변형을 담습니다.
- 카드 베이스의 일관된 피벗
- 엔진에 대한 알파 테스트 또는 디더링

## 바람 준비

- 정점 색상: `VC_Wind`, 트렁크=0 → 팁=1
- 지상 플랜트 베이스에서 피벗
- 영화 전용 GN 바람 옵션

## 제약 조건

### 필수 작업
- 캐노피 실루엣으로 LOD 계획
- 리프 알파를 저렴하게 유지
- 산란에 맞는 그라운드 피벗

### 피해야 할 작업
- 게임 트리의 잎당 고유한 잎 메시
- 울창한 숲을 위한 스킵 임포스터

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 리프 아틀라스 | [나뭇잎 아틀라스](leaf-atlas-ko.md) | 해당 작업 시 |
| 나무 막대 | [트리 LOD](tree-lod-ko.md) | 해당 작업 시 |
| 바람 정점 색상 | [바람 정점 색상](wind-vertex-colors-ko.md) | 해당 작업 시 |

## 관련 지침

[environment-artist](../environment-artist/guide-ko.md), [geometry-nodes](../geometry-nodes/guide-ko.md), [materials](../materials/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md), [procedural-modeling](../procedural-modeling/guide-ko.md)

검색어 `vegetation`, `foliage`, `tree`, `plant`, `grass`, `bush`, `leaf cards`, `canopy`, `ivy`, `forest`.
