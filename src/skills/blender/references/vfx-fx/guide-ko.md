# 시각 효과

연기, 불, 입자, 트레일 및 MCP를 통한 지오메트리 노드 FX 설정을 포함하는 Blender의 영화 및 게임 VFX

읽을 수 있는 효과. 제어된 시뮬레이션 도메인. 게임 스프라이트와 영화 볼륨.

## 적용할 작업

- 연기, 화재, 먼지, 스파크, 파편
- 마법/SF 에너지 FX
- 총구 섬광, 흔적, 충격
- 지오메트리 노드 구동 입자 시스템

## 작업 방식 선택

```
Game real-time → Meshes/cards/ribbons + emissive mats (+ GN)
Cinematic     → Mantaflow / particles / GN → render → comp
Hybrid        → Sim in Blender → bake flipbooks/meshes for engine
```

## 작업 순서

```
Brief (silhouette + timing) → Proxy emitter → Sim/GN prototype
  → Art-direct motion → Materials/lights → Cache → Render/comp or export
```

## 효과 유형

| 유형 | Blender 접근 방식 |
|------|------------------|
| 연기/불 | 맨타플로우 도메인 + 플로우; 도메인을 긴밀하게 유지 |
| 스파크 | 입자 뉴턴 + 충돌 + 흔적 |
| 잔해 | 강체 샤드 `physics-sim` |
| 매직 리본 | 곡선 / GN 돌출 + 방출 |
| 먼지 충돌 | 짧은 입자 버스트 + 소프트 스프라이트 |

## 도메인 규칙, 볼륨

- 필요한 만큼만 도메인 크기
- 모션 승인 후 해상도가 낮음 → 높음
- 의도적으로 국경을 개방합니다. 낭비되는 빈 복셀을 피하세요
- 컬렉션: `COL_FX_[Shot]`

## 이름 규칙

- 이미터: `FX_Emit_[Name]`
- 도메인: `FX_Domain_[Name]`
- 캐시: 문서 프레임 범위 요약

## 게임 수출 참고 사항

- 볼륨 내보내기보다 메시 카드/GN 인스턴스 선호
- 엔진용 베이킹 화재/연기가 발생하는 경우 Atlas 플립북
- 피벗을 논리적 생성 지점에 유지

## 제약 조건

### 필수 작업
- 고해상도 시뮬레이션 전에 저해상도에서 모션 승인
- 가벼운 FX 의도적으로 방출 + 키
- 최종 렌더링 전 캐시

### 피해야 할 작업
- 거대한 빈 도메인
- 무제한 입자 수
- 간략한 타이밍 건너뛰기, 시작/피크/끝 프레임

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| Fx 타이밍 개요 | [FX 타이밍 요약 템플릿](fx-timing-brief-ko.md) | 해당 작업 시 |
| 볼륨 도메인 규칙 | [볼륨 도메인 규칙](volume-domain-rules-ko.md) | 해당 작업 시 |
| 게임 FX 내보내기 | [게임 FX 내보내기 패턴](game-fx-export-ko.md) | 해당 작업 시 |

## 관련 지침

[geometry-nodes](../geometry-nodes/guide-ko.md), [physics-sim](../physics-sim/guide-ko.md), [materials](../materials/guide-ko.md), [lighting](../lighting/guide-ko.md), [rendering](../rendering/guide-ko.md), [compositing](../compositing/guide-ko.md)

검색어 `VFX`, `FX`, `smoke`, `fire`, `explosion`, `particles`, `sparks`, `trails`, `muzzle flash`, `magic effect`, `geometry nodes FX`.
