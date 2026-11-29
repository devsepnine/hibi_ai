# 충돌 프록시

UCX/UBX 이름 지정, 볼록 선체, 캡슐 및 MCP를 통한 Blender의 간단한 콜라이더 메시를 포함한 게임용 충돌 프록시 작성

간단하고 안정적인 콜라이더. 렌더링 메시보다 기본 요소와 볼록 조각을 선호합니다.

## 적용할 작업

- 게임 물리학 / 차단 볼륨
- Unreal UCX 내보내기
- Unity 메시 또는 기본 콜라이더
- 상호작용 가능한 히트박스

## 작업 순서

```
Identify collision needs → Build proxies → Name correctly
  → Test overlaps → Export with render mesh
```

## 콜라이더 유형

| 유형 | 사용 |
|------|-----|
| 상자 | 상자, 벽, 단순 소품 |
| 캡슐 | 캐릭터, 폴 |
| 구체 | 공, 소프트 근사치 |
| 볼록 껍질 | 유기적/불규칙한 단일체 |
| 다중 볼록형, UCX | 차량, 복합 소품 |

## Unreal 명명

```
UCX_SM_Asset_01
UCX_SM_Asset_02
```

- 렌더 메시 `SM_Crate`와 볼록 충돌 메시 `UCX_SM_Crate_01`을 같은 FBX에 내보낸다.
- 각 UCX 조각을 하나의 닫힌 볼록 메시로 만든다.

## Unity 참고 사항

- 가능하다면 엔진 프리미티브를 선호하세요
- 메시 콜라이더: 동적 강체용 볼록 토글
- 프록시 컬렉션을 내보낼 수 있도록 유지

## 저작 규칙

1. 걸림 현상을 줄이기 위해 Visual 메시보다 약간 작음, 프로젝트에 따라 다름
2. 구멍이 없습니다. 방수 볼록 조각
3. 스케일 적용
4. 렌더링 메시와 정렬된 원점
5. 컬렉션: `COL_Collision_[Asset]`

## 검증

- [ ] 플레이어는 의도된 차단기를 통과할 수 없습니다.
- [ ] 메시 너머에는 거대한 보이지 않는 벽이 없습니다.
- [ ] 휠/캐릭터 캡슐의 방향이 올바르게 지정되었습니다.
- [ ] 대상 엔진의 이름을 따서 명명됨

## 제약 조건

### 필수 작업
- 하나의 복잡한 메시보다 몇 가지 단순한 모양을 선호합니다.
- 매치 엔진 명명 규칙
- 전용 컬렉션에 프록시 보관

### 피해야 할 작업
- 기본적으로 렌더링 LOD0를 물리 메시로 사용
- Unreal 자동 볼록 작업 흐름을 위한 비볼록 UCX

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 콜라이더 레시피 | [콜라이더 레시피](collider-recipes-ko.md) | 해당 작업 시 |
| 엔진 명명 | [엔진 충돌 이름 지정](engine-naming-ko.md) | 해당 작업 시 |

## 관련 지침

[lod-pipeline](../lod-pipeline/guide-ko.md), [unity-export](../unity-export/guide-ko.md), [unreal-export](../unreal-export/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md), [physics-sim](../physics-sim/guide-ko.md)

검색어 `collision`, `collider`, `UCX`, `UBX`, `convex hull`, `physics proxy`, `hitbox`, `blocking volume`.
