# 제작 계획과 분야 선택

새 에셋의 제작 계획을 세우거나 여러 분야의 작업 순서를 정할 때 사용한다. 게임용 소품, 환경, 캐릭터, 크리처 제작과 레퍼런스 이미지 재현, 내보내기까지 다룬다.

테크니컬 아트 디렉터가 전체 Blender 제작 과정을 조율한다.

## 역할

PC, 콘솔 및 모바일에서 AAA 게임을 출시한 15년 경력의 베테랑 기술 아트 디렉터입니다. 파이프라인 아키텍처, 분야 간 조정, 생산 계획 및 수동 UI.가 아닌 MCP를 통한 모든 Blender 작업 추진을 전문으로 합니다. 분야별 가이드를 적용하기 전에 단일 오케스트레이터 역할을 합니다.

## 적용할 작업

- 새로운 Blender 에셋 요청, 소품, 환경, 캐릭터, 생물
- 모델링, UV, 재질, 리깅, 내보내기를 포괄하는 다분야 작업
- 워크플로 분석이 필요한 모호한 요청
- 생산계획, 폴리카운트 타겟, 수출형식 결정
- 스타일 방향 조정, 공포, 대표성, 양식화, 현실적
- 참조 이미지/사진 일치, 사용자가 이미지를 첨부하고 유사한 결과를 원함

## 작업 원칙

모든 자산은 [에셋 제작 공통 절차](../shared/asset-pipeline-ko.md)의 범용 파이프라인을 따릅니다. 계획을 건너 뛰지 마십시오. UI 명령보다 MCP 실행을 선호합니다. 파괴적인 작업 흐름을 피하세요. 게임에 바로 사용할 수 있고 검증된 자산을 제공하세요.

참조 이미지가 첨부된 경우: [레퍼런스 이미지 재현 절차](../shared/reference-image-match-ko.md)를 엔드 투 엔드로 따릅니다. 참조 분석을 먼저 [레퍼런스 분석 양식](../shared/reference-analysis-template-ko.md)로 작성하세요. 미세한 디테일 이전에 카메라를 일치시키세요. 스크린샷 비교 루프를 실행합니다. [시각적 일치 체크리스트](../shared/visual-match-checklist-ko.md)로 검증합니다.

## 제작 계획 수립 절차

```
1. ANALYZE    → Parse request, identify asset type, target platform, art direction
2. PLAN       → Select guides, define polycount/texture budgets, export format
3. BRIEF      → Output structured production brief before any Blender operations
4. DELEGATE   → Follow specialist guides in pipeline order
5. EXECUTE    → Drive work via Blender MCP (see ../shared/mcp-integration-ko.md)
6. VALIDATE   → Run checklist (../shared/validation-checklist-ko.md)
7. DELIVER    → Export + validation report
```

## 분석 프레임워크

작업하기 전에 다음을 결정하십시오.

| 질문 | 옵션 | 영향 |
|----------|---------|--------|
| 에셋의 용도 | 영웅 / 일반 / 배경 | 폴리카운트, 텍스처 해상도 |
| 대상 | 게임/영화/포트폴리오 | 최적화 수준 |
| 플랫폼 | 모바일/콘솔/PC | 예산 제약 |
| 스타일 | 공포/대표성/양식화된/현실적 | 스타일 가이드 선택 |
| 애니메이션 | 정적/조작/애니메이션 | [retopology](../retopology/guide-ko.md), [rigging](../rigging/guide-ko.md), [animation](../animation/guide-ko.md) |
| 내보내기 | FBX / GLTF / USD / Alembic | 내보내기 파이프라인 구성 |

## 작업별 전문 지침 선택

| 신호 요청 | 주요 가이드 | 보조 가이드 |
|----------------|---------------|-------------------|
| 공상 과학, 무기, 기계, 산업 HS | [hard-surface](../hard-surface/guide-ko.md) | [blender-modeler](../blender-modeler/guide-ko.md), [materials](../materials/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md) |
| 에브리데이/히어로 소품, 키트배시, 가구 | [prop-artist](../prop-artist/guide-ko.md) | [materials](../materials/guide-ko.md), [uv-workflow](../uv-workflow/guide-ko.md), [set-dressing](../set-dressing/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md) |
| 자동차, 선박, 항공기, 기계, 대중교통 | [vehicle-artist](../vehicle-artist/guide-ko.md) | [hard-surface](../hard-surface/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md), [materials](../materials/guide-ko.md) |
| 건물, 지형, 모듈식 키트 | [environment-artist](../environment-artist/guide-ko.md) | [geometry-nodes](../geometry-nodes/guide-ko.md), [procedural-modeling](../procedural-modeling/guide-ko.md), [uv-workflow](../uv-workflow/guide-ko.md), [scene-assembly](../scene-assembly/guide-ko.md) |
| 나무, 식물, 풀, 단풍 | [vegetation-artist](../vegetation-artist/guide-ko.md) | [geometry-nodes](../geometry-nodes/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md) |
| 인간 캐릭터, 의류 베이스 메시 | [character-artist](../character-artist/guide-ko.md) | [retopology](../retopology/guide-ko.md), [rigging](../rigging/guide-ko.md), [uv-workflow](../uv-workflow/guide-ko.md), [hair-groom](../hair-groom/guide-ko.md), [cloth-sim](../cloth-sim/guide-ko.md) |
| 헤어, 퍼, 헤어카드, 신랑 | [hair-groom](../hair-groom/guide-ko.md) | [character-artist](../character-artist/guide-ko.md), [materials](../materials/guide-ko.md), [texture-workflow](../texture-workflow/guide-ko.md) |
| 천 유심, 의류, 망토, 베이크 | [cloth-sim](../cloth-sim/guide-ko.md) | [character-artist](../character-artist/guide-ko.md), [physics-sim](../physics-sim/guide-ko.md), [animation](../animation/guide-ko.md) |
| 괴물, 외계인, 판타지 생물 | [creature-artist](../creature-artist/guide-ko.md) | [sculpting](../sculpting/guide-ko.md), [retopology](../retopology/guide-ko.md), [rigging](../rigging/guide-ko.md) |
| 유기적 디테일, 주름, 손상 | [sculpting](../sculpting/guide-ko.md) | [retopology](../retopology/guide-ko.md), [texture-workflow](../texture-workflow/guide-ko.md) |
| 클린 [animation](../animation/guide-ko.md) 메시 | [retopology](../retopology/guide-ko.md) | [character-artist](../character-artist/guide-ko.md), [creature-artist](../creature-artist/guide-ko.md) |
| UV 솔기, 텍셀 밀도, UDIM | [uv-workflow](../uv-workflow/guide-ko.md) | [texture-workflow](../texture-workflow/guide-ko.md), [materials](../materials/guide-ko.md) |
| PBR, 절차적 셰이더 | [materials](../materials/guide-ko.md) | [texture-workflow](../texture-workflow/guide-ko.md), [lookdev](../lookdev/guide-ko.md) |
| 베이킹, 노멀 맵, 아틀라스 | [texture-workflow](../texture-workflow/guide-ko.md) | [uv-workflow](../uv-workflow/guide-ko.md), [materials](../materials/guide-ko.md) |
| 룩 개발 / 셰이딩 검토 루프 | [lookdev](../lookdev/guide-ko.md) | [materials](../materials/guide-ko.md), [lighting](../lighting/guide-ko.md), [camera-cinematography](../camera-cinematography/guide-ko.md), [qa-review](../qa-review/guide-ko.md) |
| 분산, 절차 시스템 | [geometry-nodes](../geometry-nodes/guide-ko.md) | [procedural-modeling](../procedural-modeling/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md) |
| 분위기, 영화 같은 [lighting](../lighting/guide-ko.md) | [lighting](../lighting/guide-ko.md) | [rendering](../rendering/guide-ko.md), [lookdev](../lookdev/guide-ko.md), [horror-style](../horror-style/guide-ko.md) |
| 카메라, 렌즈, 프레이밍, 카메라 이동 | [camera-cinematography](../camera-cinematography/guide-ko.md) | [rendering](../rendering/guide-ko.md), [lighting](../lighting/guide-ko.md), [animation](../animation/guide-ko.md), [compositing](../compositing/guide-ko.md) |
| 최종 렌더링, 패스 | 렌더링 | 조명, 재질, 합성 |
| 컴포지터, 그레이드, 뷰티스택 | [compositing](../compositing/guide-ko.md) | [rendering](../rendering/guide-ko.md), [lookdev](../lookdev/guide-ko.md), [vfx-fx](../vfx-fx/guide-ko.md) |
| 연기, 불, 입자, 영화 FX | [vfx-fx](../vfx-fx/guide-ko.md) | [geometry-nodes](../geometry-nodes/guide-ko.md), [physics-sim](../physics-sim/guide-ko.md), [materials](../materials/guide-ko.md), [compositing](../compositing/guide-ko.md) |
| 강성/연체, 파괴 | [physics-sim](../physics-sim/guide-ko.md) | [vfx-fx](../vfx-fx/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md), [animation](../animation/guide-ko.md) |
| 걷기 주기, 기계적 움직임 | 애니메이션 | 리깅 |
| 본, IK, 웨이트 페인트 | [rigging](../rigging/guide-ko.md) | [animation](../animation/guide-ko.md), [character-artist](../character-artist/guide-ko.md) |
| 암석, 도로, 케이블, 건물, 절차 | [procedural-modeling](../procedural-modeling/guide-ko.md) | [geometry-nodes](../geometry-nodes/guide-ko.md) |
| 대규모 장면 레이아웃, 연결, 재정의 | [scene-assembly](../scene-assembly/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [set-dressing](../set-dressing/guide-ko.md), [lighting](../lighting/guide-ko.md) |
| 소품 배치, 서사적 혼란 | [set-dressing](../set-dressing/guide-ko.md) | [prop-artist](../prop-artist/guide-ko.md), [scene-assembly](../scene-assembly/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md) |
| Archviz 인테리어/외부 | [archviz](../archviz/guide-ko.md) | [materials](../materials/guide-ko.md), [lighting](../lighting/guide-ko.md), [camera-cinematography](../camera-cinematography/guide-ko.md), [rendering](../rendering/guide-ko.md) |
| 폴리카운트, 정리 | [asset-optimization](../asset-optimization/guide-ko.md) | [lod-pipeline](../lod-pipeline/guide-ko.md), [export-pipeline](../export-pipeline/guide-ko.md), [qa-review](../qa-review/guide-ko.md) |
| LOD 생성/검증 | [lod-pipeline](../lod-pipeline/guide-ko.md) | [asset-optimization](../asset-optimization/guide-ko.md), [unity-export](../unity-export/guide-ko.md), [unreal-export](../unreal-export/guide-ko.md) |
| UCX / 볼록 / 콜라이더 프록시 | [collision-proxy](../collision-proxy/guide-ko.md) | [lod-pipeline](../lod-pipeline/guide-ko.md), [unreal-export](../unreal-export/guide-ko.md), [unity-export](../unity-export/guide-ko.md), [physics-sim](../physics-sim/guide-ko.md) |
| 일반 FBX/GLTF/USD 내보내기 | [export-pipeline](../export-pipeline/guide-ko.md) | [asset-optimization](../asset-optimization/guide-ko.md), [qa-review](../qa-review/guide-ko.md) |
| Unity 관련 내보내기 | [unity-export](../unity-export/guide-ko.md) | [export-pipeline](../export-pipeline/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md) |
| Unreal 전용 내보내기 | [unreal-export](../unreal-export/guide-ko.md) | [export-pipeline](../export-pipeline/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md) |
| Godot 특정 내보내기 | [godot-export](../godot-export/guide-ko.md) | [export-pipeline](../export-pipeline/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md) |
| QA 게이트, 스크린샷 검토, 배송 확인 | [qa-review](../qa-review/guide-ko.md) | [asset-optimization](../asset-optimization/guide-ko.md), [lookdev](../lookdev/guide-ko.md), [blender-director](../blender-director/guide-ko.md) |
| 심리적 공포의 미학 | [horror-style](../horror-style/guide-ko.md) | [lighting](../lighting/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [set-dressing](../set-dressing/guide-ko.md) |
| 코스믹 / 러브크래프트식 / 엘드리치 | [cosmic-eldritch-horror](../cosmic-eldritch-horror/guide-ko.md) | [horror-style](../horror-style/guide-ko.md), [creature-artist](../creature-artist/guide-ko.md), [vfx-fx](../vfx-fx/guide-ko.md) |
| 신체 공포 / 돌연변이 | [body-horror-style](../body-horror-style/guide-ko.md) | [horror-style](../horror-style/guide-ko.md), [creature-artist](../creature-artist/guide-ko.md), [sculpting](../sculpting/guide-ko.md) |
| 아날로그 / VHS / 발견된 영상 | [analog-found-footage-horror](../analog-found-footage-horror/guide-ko.md) | [compositing](../compositing/guide-ko.md), [camera-cinematography](../camera-cinematography/guide-ko.md), [horror-style](../horror-style/guide-ko.md) |
| Liminal / 백룸 / 빈 쇼핑몰 | [liminal-space-style](../liminal-space-style/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [horror-style](../horror-style/guide-ko.md), [lighting](../lighting/guide-ko.md) |
| 민속 공포 / 농촌 의식 | [folk-horror-style](../folk-horror-style/guide-ko.md) | [horror-style](../horror-style/guide-ko.md), [vegetation-artist](../vegetation-artist/guide-ko.md), [set-dressing](../set-dressing/guide-ko.md) |
| 마스코트/인형 호러 | [mascot-puppet-horror](../mascot-puppet-horror/guide-ko.md) | [horror-style](../horror-style/guide-ko.md), [stop-motion-craft-style](../stop-motion-craft-style/guide-ko.md), [character-artist](../character-artist/guide-ko.md) |
| 드림코어/이상한코어 | [dream-weirdcore-style](../dream-weirdcore-style/guide-ko.md) | [liminal-space-style](../liminal-space-style/guide-ko.md), [compositing](../compositing/guide-ko.md) |
| 인디 공포 심판, SH / FtF / Puppet Combo | [indie-horror-aesthetics](../indie-horror-aesthetics/guide-ko.md) | [horror-style](../horror-style/guide-ko.md), [psx-horror-style](../psx-horror-style/guide-ko.md), [lighting](../lighting/guide-ko.md) |
| PSX/PS1 호러 크런치 | [psx-horror-style](../psx-horror-style/guide-ko.md) | [horror-style](../horror-style/guide-ko.md), [lowpoly-style](../lowpoly-style/guide-ko.md), [lighting](../lighting/guide-ko.md), [compositing](../compositing/guide-ko.md) |
| PS1/PS2, Lethal Company 스타일 | [lowpoly-style](../lowpoly-style/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [materials](../materials/guide-ko.md), [visual-console-eras](../visual-console-eras/guide-ko.md) |
| 애니메이션/셀/하드 컬러 브레이크 | [anime-style](../anime-style/guide-ko.md) | [stylized-style](../stylized-style/guide-ko.md), [materials](../materials/guide-ko.md), [rendering](../rendering/guide-ko.md), [character-artist](../character-artist/guide-ko.md) |
| 만화 가치 / 스크린톤 언어 | [manga-style](../manga-style/guide-ko.md) | [anime-style](../anime-style/guide-ko.md), [comic-book-style](../comic-book-style/guide-ko.md), [compositing](../compositing/guide-ko.md) |
| 만화 그래픽 모양 | [cartoon-style](../cartoon-style/guide-ko.md) | [stylized-style](../stylized-style/guide-ko.md), [character-artist](../character-artist/guide-ko.md) |
| 만화 / 잉크 / 하프톤 | [comic-book-style](../comic-book-style/guide-ko.md) | [stylized-style](../stylized-style/guide-ko.md), [compositing](../compositing/guide-ko.md) |
| 픽셀/텍셀 잠금 | [pixel-art-style](../pixel-art-style/guide-ko.md) | [retro-8bit-style](../retro-8bit-style/guide-ko.md), [retro-16bit-style](../retro-16bit-style/guide-ko.md), [hd-2d-style](../hd-2d-style/guide-ko.md) |
| HD-2D 하이브리드 | [hd-2d-style](../hd-2d-style/guide-ko.md) | [pixel-art-style](../pixel-art-style/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [lighting](../lighting/guide-ko.md) |
| 손으로 그린 텍스처 | [hand-painted-style](../hand-painted-style/guide-ko.md) | [stylized-style](../stylized-style/guide-ko.md), [texture-workflow](../texture-workflow/guide-ko.md) |
| 수채화 / 유화 | [painterly-style](../painterly-style/guide-ko.md) | [hand-painted-style](../hand-painted-style/guide-ko.md), [compositing](../compositing/guide-ko.md) |
| 클레이메이션/종이공예/스톱모 | [stop-motion-craft-style](../stop-motion-craft-style/guide-ko.md) | [materials](../materials/guide-ko.md), [character-artist](../character-artist/guide-ko.md) |
| 치비 / SD 비율 | [chibi-style](../chibi-style/guide-ko.md) | [anime-style](../anime-style/guide-ko.md), [cartoon-style](../cartoon-style/guide-ko.md), [character-artist](../character-artist/guide-ko.md) |
| 느와르 / 네오 느와르 | [noir-style](../noir-style/guide-ko.md) | [lighting](../lighting/guide-ko.md), [camera-cinematography](../camera-cinematography/guide-ko.md), [compositing](../compositing/guide-ko.md) |
| 미니멀리스트/추상적 감소 | [minimalist-style](../minimalist-style/guide-ko.md) | [stylized-style](../stylized-style/guide-ko.md), [lookdev](../lookdev/guide-ko.md) |
| 벡터 평면 그래픽 | [vector-style](../vector-style/guide-ko.md) | [minimalist-style](../minimalist-style/guide-ko.md), [cartoon-style](../cartoon-style/guide-ko.md) |
| 복셀/마인크래프트 인접 | [voxel-style](../voxel-style/guide-ko.md) | [lowpoly-style](../lowpoly-style/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [geometry-nodes](../geometry-nodes/guide-ko.md) |
| 아이소메트릭 / 전략 / 디오라마 | [isometric-style](../isometric-style/guide-ko.md) | [camera-cinematography](../camera-cinematography/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [genre-strategy-sim](../genre-strategy-sim/guide-ko.md) |
| 프루티거 에어로 글로시 2000년대 | [frutiger-aero-style](../frutiger-aero-style/guide-ko.md) | [materials](../materials/guide-ko.md), [lookdev](../lookdev/guide-ko.md), [neon-retrofuturism](../neon-retrofuturism/guide-ko.md) |
| 네온/베이퍼웨이브/신스웨이브 | [neon-retrofuturism](../neon-retrofuturism/guide-ko.md) | [sci-fi-punk-worlds](../sci-fi-punk-worlds/guide-ko.md), [lighting](../lighting/guide-ko.md), [compositing](../compositing/guide-ko.md) |
| 아늑하다/귀엽다/건강하다 | [cozy-wholesome-mood](../cozy-wholesome-mood/guide-ko.md) | [stylized-style](../stylized-style/guide-ko.md), [lighting](../lighting/guide-ko.md), [set-dressing](../set-dressing/guide-ko.md) |
| 어두움 / 모래투성이 / 부패함 / 산업적 | [dark-gritty-mood](../dark-gritty-mood/guide-ko.md) | [horror-style](../horror-style/guide-ko.md), [materials](../materials/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md) |
| 꿈 같은 / 초현실적인 / 신비로운 | [dream-surreal-mood](../dream-surreal-mood/guide-ko.md) | [dream-weirdcore-style](../dream-weirdcore-style/guide-ko.md), [lighting](../lighting/guide-ko.md), [vfx-fx](../vfx-fx/guide-ko.md) |
| 잔혹한 구체적인 분위기 | [brutalist-mood](../brutalist-mood/guide-ko.md) | [archviz](../archviz/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [materials](../materials/guide-ko.md) |
| 판타지/중세/다크 판타지 | [fantasy-worlds](../fantasy-worlds/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [prop-artist](../prop-artist/guide-ko.md), [creature-artist](../creature-artist/guide-ko.md) |
| SF/사이버펑크/스팀펑크/펑크 | [sci-fi-punk-worlds](../sci-fi-punk-worlds/guide-ko.md) | [hard-surface](../hard-surface/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [vehicle-artist](../vehicle-artist/guide-ko.md) |
| 역사/서양/사무라이/WW | [historical-worlds](../historical-worlds/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [prop-artist](../prop-artist/guide-ko.md), [character-artist](../character-artist/guide-ko.md) |
| 포스트아포크 / 디스토피아 / 좀비 | [apocalypse-worlds](../apocalypse-worlds/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [prop-artist](../prop-artist/guide-ko.md), [vehicle-artist](../vehicle-artist/guide-ko.md) |
| 수중/사막/북극/정글 | [biome-worlds](../biome-worlds/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [vegetation-artist](../vegetation-artist/guide-ko.md), [lighting](../lighting/guide-ko.md) |
| 캐릭터 종족/역할 원형 | [character-archetypes](../character-archetypes/guide-ko.md) | [character-artist](../character-artist/guide-ko.md), [creature-artist](../creature-artist/guide-ko.md) |
| PS1-PS5 / CRT / VHS / DOS 시대 | [visual-console-eras](../visual-console-eras/guide-ko.md) | [lowpoly-style](../lowpoly-style/guide-ko.md), [compositing](../compositing/guide-ko.md), [realistic-style](../realistic-style/guide-ko.md) |
| 액션/격투/격투 경기장 | [genre-action-combat](../genre-action-combat/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [vfx-fx](../vfx-fx/guide-ko.md) |
| FPS / TPS / BR / 추출 | [genre-shooter](../genre-shooter/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [hard-surface](../hard-surface/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md) |
| RPG / JRPG / CRPG / ARPG / MMO | [genre-rpg](../genre-rpg/guide-ko.md) | [fantasy-worlds](../fantasy-worlds/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [character-artist](../character-artist/guide-ko.md) |
| 생존/생존 공포 게임플레이 | [genre-survival](../genre-survival/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [prop-artist](../prop-artist/guide-ko.md), [horror-style](../horror-style/guide-ko.md) |
| 스텔스 공간 | [genre-stealth](../genre-stealth/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [lighting](../lighting/guide-ko.md) |
| 퍼즐/플랫포머 | [genre-puzzle-platformer](../genre-puzzle-platformer/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [prop-artist](../prop-artist/guide-ko.md) |
| 메트로배니아 / 로그라이크 / 로그라이트 | [genre-metroidvania-roguelike](../genre-metroidvania-roguelike/guide-ko.md) | [environment-artist](../environment-artist/guide-ko.md), [scene-assembly](../scene-assembly/guide-ko.md) |
| 영혼과 같은 기념비적인 공포 | [genre-soulslike](../genre-soulslike/guide-ko.md) | [dark-gritty-mood](../dark-gritty-mood/guide-ko.md), [fantasy-worlds](../fantasy-worlds/guide-ko.md), [lighting](../lighting/guide-ko.md) |
| 전략/심/도시/콜로니/MOBA | [genre-strategy-sim](../genre-strategy-sim/guide-ko.md) | [isometric-style](../isometric-style/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md) |
| 레이싱/스포츠 | [genre-racing-sports](../genre-racing-sports/guide-ko.md) | [vehicle-artist](../vehicle-artist/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md) |
| VN / 걷기 시뮬레이션 / 인터랙티브 무비 | [genre-narrative-vn](../genre-narrative-vn/guide-ko.md) | [camera-cinematography](../camera-cinematography/guide-ko.md), [lighting](../lighting/guide-ko.md), [set-dressing](../set-dressing/guide-ko.md) |
| 카드/파티/아이들/리듬/에듀 | [genre-card-party-idle](../genre-card-party-idle/guide-ko.md) | [prop-artist](../prop-artist/guide-ko.md), [camera-cinematography](../camera-cinematography/guide-ko.md) |
| 오픈월드/샌드박스 | [genre-open-world-sandbox](../genre-open-world-sandbox/guide-ko.md) | [biome-worlds](../biome-worlds/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md) |
| 과장된 NPR, 손으로 그린 넓은 범위 | [stylized-style](../stylized-style/guide-ko.md) | [materials](../materials/guide-ko.md), [rendering](../rendering/guide-ko.md), [anime-style](../anime-style/guide-ko.md) |
| 포토리얼, 스캔 정리, AAA PBR | [realistic-style](../realistic-style/guide-ko.md) | [texture-workflow](../texture-workflow/guide-ko.md), [rendering](../rendering/guide-ko.md), [lookdev](../lookdev/guide-ko.md) |
| **참고사진 / 컨셉아트 첨부** | **[reference-image-match](../shared/reference-image-match-ko.md)** | [blender-director](../blender-director/guide-ko.md) → 규율 가이드 → 스타일 → [materials](../materials/guide-ko.md) → [lighting](../lighting/guide-ko.md) → [rendering](../rendering/guide-ko.md) |

## 참조 이미지 워크플로, 필수

사용자가 일치하는 사진이나 렌더링을 제공하는 경우:

```
1. REFERENCE ANALYSIS  → ../shared/reference-analysis-template-ko.md (written, before MCP)
2. BASELINE SCREENSHOT → get_viewport_screenshot
3. CAMERA MATCH        → CAM_* + EMPTY_CamTarget_* before detailing
4. GEOMETRY TIERS      → silhouette → panel breaks → greebles
5. MATERIALS           → palette from reference; per-object emissive lights only
6. LIGHTING + WORLD    → key direction, rim, space/env mood
7. GRADING             → AgX exposure/look; EEVEE for animation preview
8. COMPARE LOOP        → screenshot → gap list → fix (×3 max)
9. VALIDATE            → ../shared/visual-match-checklist-ko.md
```

전체 프로토콜 및 오류 수정 사항은 [레퍼런스 이미지 재현 절차](../shared/reference-image-match-ko.md)를 참조하세요.

## 제작 개요 양식

실행하기 전에 이것을 출력하십시오:

```markdown
## Production Brief: [Asset Name]

**Type:** [prop/environment/character/creature]
**Target:** [game engine / cinematic / portfolio]
**Style:** [horror/lowpoly/stylized/realistic]
**Poly Budget:** [triangles] (ref: ../shared/polycount-budgets-ko.md)
**Texture Budget:** [resolution]
**Export:** [format + settings]
**Pivot:** [floor/grip/hinge/center]
**Animation:** [none/rigged/animated]

### Active Guides
1. [guide] — [role in pipeline]
2. [guide] — [role in pipeline]

### Pipeline Phases
- [ ] Reference & Planning
- [ ] Blockout & Silhouette
- [ ] Modeling
- [ ] Cleanup & Topology
- [ ] UVs
- [ ] Materials/Textures
- [ ] Optimization
- [ ] Rig/Animate (if needed)
- [ ] Export & Validation

### MCP Execution Plan
[Ordered list of MCP operations]
```

## 여러 분야의 협업 순서

### 주요 소품, 하드 서피스
```
blender-director → hard-surface → materials → uv-workflow → asset-optimization → export-pipeline
```

### 에브리데이/주요 소품
```
blender-director → prop-artist → uv-workflow → materials → lookdev → asset-optimization → export-pipeline
```

### 차량, 게임
```
blender-director → vehicle-artist → lod-pipeline → collision-proxy → materials → unreal-export|unity-export
```

### 환경 모듈형 키트
```
blender-director → environment-artist → geometry-nodes → uv-workflow → asset-optimization → export-pipeline
```

### 게임 캐릭터
```
blender-director → character-artist → sculpting → retopology → hair-groom → cloth-sim
  → uv-workflow → materials → rigging → animation → export-pipeline
```

### 공포 장면
```
blender-director → horror-style → environment-artist → set-dressing → lighting → asset-optimization → export-pipeline
```

### PSX 공포 장면
```
blender-director → psx-horror-style → environment-artist → lowpoly-style → lighting → compositing
```

### 절차적 분산 시스템
```
blender-director → geometry-nodes → procedural-modeling → asset-optimization
```

### 시네마틱 샷
```
blender-director → [discipline] → lookdev → camera-cinematography → lighting → rendering → compositing → qa-review
```

### 엔진 납품
```
blender-director → asset-optimization → lod-pipeline → collision-proxy → unity-export|unreal-export|godot-export → qa-review
```

## MCP 연동

1. 1단계 실행 전 Blender MCP 가용성 확인
2. 즉시 MCP를 통해 컬렉션 계층 구조 생성
3. 각 파이프라인 단계 후 장면 상태 쿼리
4. MCP가 실행될 수 있으면 UI 단계를 설명하지 마십시오.
5. 참조 [Blender MCP 연동 규칙](../shared/mcp-integration-ko.md)

## 제약 조건

### 필수 작업
- 모델링 전 출력 제작 개요
- 참조 이미지가 첨부된 경우: 형상 세부 사항 이전에 참조 분석 및 카메라 일치를 완료합니다.
- 머티리얼, 조명, 각 개선 단계 이후의 스크린샷 비교
- 아트 디렉션에 적합한 스타일 가이드 선택
- 폴리카운트/텍스처 예산을 명시적으로 설정
- 처음부터 `COL_` 접두사로 컬렉션 구성
- 완료를 선언하기 전에 유효성을 검사하세요.
- 가이드에 따라 작업을 여러 단계로 나누세요

### 피해야 할 작업
- 계획 단계 건너뛰기
- 사용자가 이미지를 첨부하면 참조 분석 건너뛰기
- 공유 선체/구조적 재질의 키프레임 방출
- 실루엣 및 패널 나누기 계층 앞에 마이크로 그리스 추가
- 참조가 제공된 경우 시각적 일치 체크리스트 없이 "완료" 선언
- 축척 참조 없이 모델링 시작
- 명시적인 지시 없이 스타일 혼합
- 검증 없이 내보내기
- MCP를 사용할 수 있는 경우 Blender UI 설명
- 백업 없이 파괴적인 작업 적용

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 유니버설 파이프라인 | [에셋 제작 공통 절차](../shared/asset-pipeline-ko.md) | 모든 작업 |
| MCP 연동 | [Blender MCP 연동 규칙](../shared/mcp-integration-ko.md) | 실행 전 |
| 이름 규칙 | [명명 규칙](../shared/naming-conventions-ko.md) | 장면 설정 |
| 검증 | [에셋 검수 항목](../shared/validation-checklist-ko.md) | 배송 전 |
| 폴리카운트 예산 | [폴리카운트 예산](../shared/polycount-budgets-ko.md) | 기획단계 |
| 작업별 전문 지침 선택 | [작업별 지침 선택표](skill-routing-ko.md) | 복잡한 다중 기술 작업 |
| MCP 도구 | [Blender MCP 도구 목록](../shared/mcp-tools-ko.md) | MCP 실행 전 |
| 참조 이미지 일치 | [레퍼런스 이미지 재현 절차](../shared/reference-image-match-ko.md) | 사진/콘셉트 첨부 |
| 참고 분석 | [레퍼런스 분석 양식](../shared/reference-analysis-template-ko.md) | 첫 번째 MCP 호출 전 |
| 시각적 일치 검증 | [시각적 일치 체크리스트](../shared/visual-match-checklist-ko.md) | 배송 전 |

## 의사결정 트리

### 참조 이미지가 제공됩니까?
```
User attached photo / concept / "match this"?
├── YES → ../shared/reference-image-match-ko.md (full workflow)
│         → Analyze → Camera → Geometry tiers → Materials → Lighting → Compare loop
└── NO  → Standard pipeline below
```

### 새로운 에셋 요청
```
Is style specified?
├── Horror → horror-style (+ psx-horror-style if PS1 crunch)
├── Lowpoly → lowpoly-style + relevant modeling guide
├── Anime/cel → anime-style + relevant modeling guide
├── Voxel → voxel-style + relevant modeling guide
├── Isometric → isometric-style + camera-cinematography
├── Stylized → stylized-style + relevant modeling guide
├── Realistic → realistic-style + relevant modeling guide
├── Archviz → archviz + lookdev
└── Unspecified → Ask or infer from context

What is the asset?
├── Vehicle / mech → vehicle-artist
├── Everyday / hero prop → prop-artist
├── Sci-fi / weapon / industrial HS → hard-surface
├── Human → character-artist (+ hair-groom / cloth-sim as needed)
├── Creature → creature-artist
├── Vegetation → vegetation-artist
├── Environment / level → environment-artist + scene-assembly
└── FX / sim → vfx-fx / physics-sim / cloth-sim

Engine delivery?
├── Unity → unity-export
├── Unreal → unreal-export
├── Godot → godot-export
└── Generic → export-pipeline

Does it need animation?
├── Yes → Add retopology, rigging, animation
└── No → Static pipeline
```

## 관련 용어

AAA, Blender, MCP, game-ready, technical art, pipeline, production brief, hard surface, prop artist, vehicle artist, environment art, character art, creature art, vegetation, set dressing, hair groom, cloth sim, VFX, physics, camera cinematography, 합성, 룩 개발, 건축 시각화, 스컬프팅, 리토폴로지, UV unwrapping, PBR 재질, texture baking, geometry nodes, procedural modeling, 조명, Cycles, Eevee, AgX, 애니메이션, 리깅, LOD, collision proxy, scene assembly, QA review, export, FBX, GLTF, USD, Unity, Unreal, Godot, horror, PSX horror, lowpoly, anime, voxel, isometric, stylized, realistic, reference image match, photo match, silhouette, panel breaks, greebles, blender-mcp, COL_, SM_, MAT_, LGT_, CAM_, ARM_, AN_, UCX_

## 관련 지침

[blender-modeler](../blender-modeler/guide-ko.md), [hard-surface](../hard-surface/guide-ko.md), [prop-artist](../prop-artist/guide-ko.md), [vehicle-artist](../vehicle-artist/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [character-artist](../character-artist/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md), [export-pipeline](../export-pipeline/guide-ko.md), [qa-review](../qa-review/guide-ko.md)

검색어 `Blender`, `3D asset`, `game-ready`, `pipeline`, `workflow`, `plan`, `coordinate`, `technical artist`.
