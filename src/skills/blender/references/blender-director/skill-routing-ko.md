# 작업별 지침 선택표

대상 엔진과 제작 단계에 따라 먼저 열 지침을 고른다.

## 엔진 대상별

| 엔진 | 내보내기 지침 | 메모 |
|--------|--------------|-------|
| Unity | [unity-export](../unity-export/guide-ko.md) | 최신 워크플로는 GLB/GLTF, 휴머노이드와 기존 워크플로는 FBX |
| Unreal | [unreal-export](../unreal-export/guide-ko.md) | FBX; UCX 충돌; cm 단위 확인 |
| Godot | [godot-export](../godot-export/guide-ko.md) | GLTF/GLB 선호 |
| 공통 또는 다중 엔진 | [export-pipeline](../export-pipeline/guide-ko.md) | 축과 스케일을 확인한 뒤 대상 엔진이 정해지면 그 엔진의 지침을 연다. |

## 제작 단계별

| 제작 단계 | 주 지침 | 검수 지침과 산출물 |
|-------|------------|------------|
| 참고분석 | [blender-director](../blender-director/guide-ko.md) + 참조 이미지 일치 | [reference-analysis-template](../shared/reference-analysis-template-ko.md) |
| 장르/스타일/월드락 | 장르/스타일/세계/기분 가이드 매칭 | 생산 개요 |
| 블록아웃 | [blender-modeler](../blender-modeler/guide-ko.md) / 규율 가이드 | [blender-director](../blender-director/guide-ko.md) |
| 디테일 패스 | 분야별 가이드 | [asset-optimization](../asset-optimization/guide-ko.md) |
| UV 패스 | [uv-workflow](../uv-workflow/guide-ko.md) | [texture-workflow](../texture-workflow/guide-ko.md) |
| 룩 개발 | [lookdev](../lookdev/guide-ko.md) + [materials](../materials/guide-ko.md) | 스타일 가이드, [qa-review](../qa-review/guide-ko.md) |
| 카메라 / 샷 | [camera-cinematography](../camera-cinematography/guide-ko.md) | [rendering](../rendering/guide-ko.md) |
| FX / SIM | [vfx-fx](../vfx-fx/guide-ko.md) / [physics-sim](../physics-sim/guide-ko.md) / [cloth-sim](../cloth-sim/guide-ko.md) | [compositing](../compositing/guide-ko.md) |
| 참조 비교 | 렌더링 + 조명 | [visual-match-checklist](../shared/visual-match-checklist-ko.md) |
| 장면 레이아웃 | [scene-assembly](../scene-assembly/guide-ko.md) + [set-dressing](../set-dressing/guide-ko.md) | [qa-review](../qa-review/guide-ko.md) |
| 성능 | [asset-optimization](../asset-optimization/guide-ko.md) + [lod-pipeline](../lod-pipeline/guide-ko.md) | [collision-proxy](../collision-proxy/guide-ko.md) |
| 배송 | [unity-export](../unity-export/guide-ko.md) / [unreal-export](../unreal-export/guide-ko.md) / [godot-export](../godot-export/guide-ko.md) / [export-pipeline](../export-pipeline/guide-ko.md) | [qa-review](../qa-review/guide-ko.md) + 검증 체크리스트 |

## 스타일 + 분야 매트릭스, 핵심

|  | 하드 서피스 | 소품 | 차량 | 환경 | 캐릭터 | 크리처 |
|--|-------------|------|---------|-------------|-----------|----------|
| 공포 | + [horror-style](../horror-style/guide-ko.md) | + [horror-style](../horror-style/guide-ko.md) | + [horror-style](../horror-style/guide-ko.md) | + [horror-style](../horror-style/guide-ko.md) | + [horror-style](../horror-style/guide-ko.md) | + [horror-style](../horror-style/guide-ko.md) |
| PSX 공포 | + [psx-horror-style](../psx-horror-style/guide-ko.md) | + [psx-horror-style](../psx-horror-style/guide-ko.md) | + [psx-horror-style](../psx-horror-style/guide-ko.md) | + [psx-horror-style](../psx-horror-style/guide-ko.md) | + [psx-horror-style](../psx-horror-style/guide-ko.md) | + [psx-horror-style](../psx-horror-style/guide-ko.md) |
| 대표성 | + [lowpoly-style](../lowpoly-style/guide-ko.md) | + [lowpoly-style](../lowpoly-style/guide-ko.md) | + [lowpoly-style](../lowpoly-style/guide-ko.md) | + [lowpoly-style](../lowpoly-style/guide-ko.md) | + [lowpoly-style](../lowpoly-style/guide-ko.md) | + [lowpoly-style](../lowpoly-style/guide-ko.md) |
| 애니메이션 | + [anime-style](../anime-style/guide-ko.md) | + [anime-style](../anime-style/guide-ko.md) | + [anime-style](../anime-style/guide-ko.md) | + [anime-style](../anime-style/guide-ko.md) | + [anime-style](../anime-style/guide-ko.md) | + [anime-style](../anime-style/guide-ko.md) |
| 복셀 | + [voxel-style](../voxel-style/guide-ko.md) | + [voxel-style](../voxel-style/guide-ko.md) | + [voxel-style](../voxel-style/guide-ko.md) | + [voxel-style](../voxel-style/guide-ko.md) | + [voxel-style](../voxel-style/guide-ko.md) | + [voxel-style](../voxel-style/guide-ko.md) |
| 아이소메트릭 | + [isometric-style](../isometric-style/guide-ko.md) | + [isometric-style](../isometric-style/guide-ko.md) | + [isometric-style](../isometric-style/guide-ko.md) | + [isometric-style](../isometric-style/guide-ko.md) | + [isometric-style](../isometric-style/guide-ko.md) | + [isometric-style](../isometric-style/guide-ko.md) |
| 양식에 일치시키는 | + [stylized-style](../stylized-style/guide-ko.md) | + [stylized-style](../stylized-style/guide-ko.md) | + [stylized-style](../stylized-style/guide-ko.md) | + [stylized-style](../stylized-style/guide-ko.md) | + [stylized-style](../stylized-style/guide-ko.md) | + [stylized-style](../stylized-style/guide-ko.md) |
| 현실적 | + [realistic-style](../realistic-style/guide-ko.md) | + [realistic-style](../realistic-style/guide-ko.md) | + [realistic-style](../realistic-style/guide-ko.md) | + [realistic-style](../realistic-style/guide-ko.md) | + [realistic-style](../realistic-style/guide-ko.md) | + [realistic-style](../realistic-style/guide-ko.md) |

예를 들어 세계/분위기/장르 팩을 맨 위에 추가하세요. `sci-fi-punk-worlds` + `neon-retrofuturism` + `genre-shooter`.

## 라우터 팩, 내부에 참조 로드

| 팩 | 심판에서 다루는 예 |
|------|--------------------------|
| [sci-fi-punk-worlds](../sci-fi-punk-worlds/guide-ko.md) | 하드 SF, 우주, 사이버/스팀/디젤/원자/태양광/바이오/클락펑크 |
| [fantasy-worlds](../fantasy-worlds/guide-ko.md) | 중세, 하이/다크/도시 판타지 |
| [historical-worlds](../historical-worlds/guide-ko.md) | 서부, 해적, 사무라이, 바이킹, 고대인, 빅토리아 시대, 군대 |
| [apocalypse-worlds](../apocalypse-worlds/guide-ko.md) | 황무지, 좀비, 디스토피아/유토피아, 외계인 침공 |
| [biome-worlds](../biome-worlds/guide-ko.md) | 수중, 사막, 북극, 정글, 지하, 떠 있는 섬 |
| [indie-horror-aesthetics](../indie-horror-aesthetics/guide-ko.md) | 사일런트 힐, 피어 투 패덤, Fear to Fathom, 퍼펫 콤보, 기업, 오두막/병원/숲 |
| [character-archetypes](../character-archetypes/guide-ko.md) | 판타지 레이스, 호러 바디, SF 바디, 역할 키트 |
| [visual-console-eras](../visual-console-eras/guide-ko.md) | PS1-PS5, CRT, VHS, DOS, 아케이드, 필름 그레인 |
| [painterly-style](../painterly-style/guide-ko.md) | 수채화, 기름 |
| [stop-motion-craft-style](../stop-motion-craft-style/guide-ko.md) | 클레이메이션, 종이공예 |
| [genre-rpg](../genre-rpg/guide-ko.md) | JRPG, CRPG, ARPG, MMORPG |
| [genre-shooter](../genre-shooter/guide-ko.md) | FPS, TPS, BR, 추출 |
| [genre-strategy-sim](../genre-strategy-sim/guide-ko.md) | RTS, TBS, TD, MOBA, 도시/식민지/생활/농업 시뮬레이션 |

## 병렬 대 순차

순차, 기본값: 장르/스타일 잠금 → 모델링 → UV → 재료 → Lookdev → 내보내기

병렬 허용:
- UV가 진행되는 동안 재질 프로토타이핑, 별도의 컬렉션
- 중복 컬렉션에서 최적화가 실행되는 동안 조명 설정
- LOD1+가 생성하는 동안 충돌 프록시
- 블록아웃 중 기분/세계 참조 수집

평행하지 않음:
- 조각 완료 전 리토폴로지
- 검증 전 내보내기 / qa-review
- 최종 토폴로지가 잠기기 전의 리깅
- 필요한 경우 LOD/충돌 계획 이전의 엔진 내보내기
