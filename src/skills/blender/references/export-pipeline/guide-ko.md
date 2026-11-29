# 에셋 내보내기

FBX, GLTF, OBJ, USD와 Alembic으로 내보낼 때 크기, 피벗, 회전, 노멀, 재질, 애니메이션과 충돌 데이터를 검사한다.

대상 엔진에서 에셋의 스케일과 축, 피벗, 필요한 데이터가 올바른지 확인한다.

## 적용할 작업

- 최종 에셋 배송
- 엔진 수입 준비
- 애니메이션/리그 내보내기
- 모듈러 키트 일괄 내보내기

## 내보내기 전 게이트

필수: 내보내기 전 자산 최적화 검증 PASS.

## 작업 순서

```
Validation PASS → Export Settings → Test Export → Engine Verify
    → Fix Issues → Final Export → Documentation
```

## 형식 선택

| 형식 | 최고의 대상 |
|--------|----------|
| FBX | Unreal, Unity, 레거시, 애니메이션 |
| GLTF/GLB | 웹, Godot, 최신 Unity |
| OBJ | 정적 메시 상호 교환, 리그 없음 |
| USD | 파이프라인, VFX, 다중 자산 |
| Alembic | VFX 캐시, 애니메이션 조각 |

## FBX 설정, 게임 기본값

```
Scale: 1.0
Apply Scalings: FBX All
Forward: -Z Forward
Up: Y Up
Apply Unit: ON
Mesh: ON
Armature: ON (if rigged)
Bake Animation: ON (if animated)
Path Mode: Copy (embed textures)
```

## GLTF 설정

```
Format: GLB (single file) or GLTF Separate
Include: Selected Objects
Transform: +Y Up
Compression: Draco (if supported by engine)
```

## 검증 매트릭스 내보내기

| 확인 사항 | 방법 |
|-------|--------|
| 스케일 | 엔진의 알려진 치수 측정 |
| 피벗 | 바닥 접촉/그립 지점 확인 |
| 전방 축 | 엔진 컨벤션과 비교 |
| 노멀 | 엔진에서 셰이딩 확인 |
| 재질 | 슬롯 수 및 텍스처 확인 |
| 애니메이션 | 엔진에서 액션 재생 |
| 충돌 | 대상 엔진에서 생성된 충돌 형상을 확인한다 |

## 엔진별 참고 사항

### Unreal 엔진
- Blender에서 길이 1 m인 기준 모서리가 Unreal에서 100 cm인지 확인한다.
- 노멀 및 접선 가져오기
- 렌더 메시 `SM_Crate`와 볼록 충돌 메시 `UCX_SM_Crate_01`을 같은 FBX에 내보낸다.
- 자동 LOD의 LOD 이름: `SM_Asset_LOD0`

### Unity
- 일반적으로 척도 1.0이 정확함
- 최신 파이프라인에 선호되는 GLTF
- 캐릭터용 휴머노이드 리그 매핑

### Godot
- GLTF/GLB 선호
- +Y 기본값 위로

## 충돌 내보내기

대상 엔진의 규칙에 따라 프록시 이름과 함께 내보낼 메시를 정한다. [엔진별 충돌 메시 이름](../collision-proxy/engine-naming-ko.md)

- Godot 4. GLB에서 충돌 전용 메시 이름 끝에 `-colonly`를 붙이면 정적 삼각형 충돌체가, `-convcolonly`를 붙이면 볼록 충돌체가 생성된다.
- Unity. 프리팹에서 프록시 메시를 MeshCollider에 지정하거나 기본 콜라이더를 추가한다.

## 애니메이션 내보내기

- 내보내기 파일 또는 문서 작업 목록당 단일 작업
- 샘플링 속도: 기본값 30fps
- 내보내기 전 베이크 제약 조건
- 동일한 파일에 아마추어 + 스킨 처리된 메시 포함
- 리그에는 미적용 스케일 없음

## 일괄 내보내기, 모듈형 키트

```
1. Select COL_Export collection
2. Export each module OR combined atlas per project spec
3. Maintain consistent origin per module type
4. Document grid snap points in README
```

## MCP 연동

1. MCP를 통해 내보내기 컬렉션 선택
2. MCP를 통해 내보내기 설정 구성
3. MCP를 통해 내보내기 실행
4. 출력 파일이 있는지 확인
5. 배송 문서의 로그 내보내기 설정

## 배송 문서 템플릿

```markdown
## Export Package: [Asset Name]

**Format:** FBX / GLTF
**Scale:** 1 Blender unit = 1 meter
**Forward:** -Y / +X (document actual)
**Files:**
- SM_Asset.fbx
- T_Asset_BC.png, T_Asset_N.png, ...

**Import Notes:**
- [Engine-specific steps]

**Validation:** PASS — [date]
```

## 제약 조건

### 필수 작업
- 내보내기 전에 asset-optimization를 통과하세요.
- 필요한 회전과 스케일을 적용하고 내보낼 피벗 위치를 유지한다
- 대상 엔진에서 가져오기 테스트
- 문서 배율 및 축 규칙

### 피해야 할 작업
- 배율을 적용하지 않고 내보내기
- 검증 없이 내보내기
- 기본 FBX 설정이 모든 엔진에 대해 작동한다고 가정합니다.
- 엔진 결과 테스트 없이 모든 모디파이어 내보내기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 엔진 수입 | [엔진 가져오기](engine-import-ko.md) | 첫 번째 수입 테스트 |
| 검증 | [에셋 검수 항목](../shared/validation-checklist-ko.md) | 내보내기 전 게이트 |

## 관련 지침

[asset-optimization](../asset-optimization/guide-ko.md), [blender-modeler](../blender-modeler/guide-ko.md), [materials](../materials/guide-ko.md)

검색어 `export`, `FBX`, `GLTF`, `GLB`, `OBJ`, `USD`, `Alembic`, `Unity`, `Unreal`, `game engine import`.
