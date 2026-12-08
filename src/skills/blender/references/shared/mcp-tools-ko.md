# Blender MCP 도구 목록

ahujasid의 Blender MCP `blender-mcp`가 연결된 경우 에이전트에 대한 참조입니다.

**호출 전 Blender 도구 스키마 확인.** 호출하기 전에 항상 MCP에서 도구 스키마를 읽으십시오. 도구 이름은 버전에 따라 다를 수 있습니다.

## 핵심 역량

| 카테고리 | 일반적인 작업 |
|----------|-------------------|
| 현장점검 | 객체 나열, 장면 정보 가져오기, 뷰포트 스크린샷 |
| 객체 생성 | 기본 요소, 메시, 곡선, 빈 공간 |
| 객체 수정 | 변환, 이름 바꾸기, 삭제, 복제 |
| 재질 | PBR 매개변수 생성, 할당, 설정 |
| 코드 실행 | 실행 `bpy` Blender 컨텍스트의 Python |
| 에셋 | 활성화된 경우 Poly Haven HDRI/텍스처/모델 |
| 세대 | Hyper3D / Hunyuan3D, API 키가 구성된 경우 |

## 에이전트 프로토콜

```
1. Verify MCP connection (scene query)
2. Create collection hierarchy (COL_ prefix)
3. Execute operations incrementally
4. Query state after each phase
5. Screenshot viewport for validation
6. Run validation checklist before export
```

## 현장 점검, 먼저 실행

편집하기 전에 현재 상태를 쿼리합니다.

- 개체 이름 및 유형
- 다각형 수
- 활성 컬렉션
- 재질 할당
- 선택 상태

비어 있는 장면과 채워진 장면에 대한 가정을 방지합니다.

## MCP를 통한 객체 작업

전용 도구가 있는 경우 `execute_blender_code`보다 MCP 도구를 선호합니다.

다음 용도로 `execute_blender_code`를 사용하세요.
- 모디파이어 스택 작업
- UV 편집
- 일괄 이름 바꾸기/정리
- 전용 도구로 다루지 않는 내보내기 작업

**장면 변경 전 저장.** 장면 조회는 저장 없이 실행한다. 장면을 변경하는 코드를 실행하기 전에는 사용자가 승인한 경로에 `.blend` 파일을 저장한다.

## 일반적인 bpy 패턴, 대체

### 컬렉션 만들기

```python
import bpy
col = bpy.data.collections.new("COL_Props")
bpy.context.scene.collection.children.link(col)
```

### 개체 이름 바꾸기

```python
obj.name = "SM_Crate_01"
obj.data.name = "SM_Crate_01"
```

### 변환 적용

Object Mode에서 정적 메시를 활성화한다. 위치를 유지하면 문 경첩처럼 따로 잡아 둔 피벗도 보존된다.

```python
import bpy

obj = bpy.context.active_object
if obj is None or obj.type != 'MESH' or obj.mode != 'OBJECT':
    raise ValueError('Activate a mesh in Object Mode')
bpy.ops.object.select_all(action='DESELECT')
obj.select_set(True)
bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
```

### 거리별로 병합

```python
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.mesh.remove_doubles(threshold=0.0001)
bpy.ops.object.mode_set(mode='OBJECT')
```

## 폴리 헤이븐 통합

Blender 애드온에서 활성화된 경우:
- 조명용 HDRI 검색 및 가져오기
- PBR 텍스처 다운로드
- 무료 3D 모델 가져오기

신속한 룩 개발에 사용; 에셋 배송을 위한 라이센스 CC0를 확인하세요.

## 뷰포트 스크린샷

확인을 위해 뷰포트 캡처를 요청합니다.
- 게임플레이 각도의 실루엣
- 재질 외관
- 조명 분위기
- 스케일과 참조 객체

## 내보내기 도구가 없는 경우 코드를 통해 내보내기

```python
import bpy
bpy.ops.export_scene.fbx(
    filepath="C:/export/SM_Asset.fbx",
    use_selection=True,
    apply_scale_options='FBX_SCALE_ALL',
    axis_forward='-Z',
    axis_up='Y',
    object_types={'MESH', 'ARMATURE'},
    bake_anim=False
)
```

대상 엔진별로 축 설정을 조정합니다. [export-pipeline](../export-pipeline/guide-ko.md)를 참조하세요.

## 오류 복구

| 오류 | 액션 |
|-------|--------|
| 연결 끊김 | Blender에서 애드온 다시 연결 |
| 시간 초과 | 작업을 더 작은 단계로 나누기 |
| 개체를 찾을 수 없습니다. | 장면을 다시 쿼리합니다. 이름 확인 |
| 코드 실행 오류 | 역추적 읽기; 고치다; 재시도 |

## 버전 참고

BlenderMCP는 자주 진화합니다. 도구 이름과 매개변수는 이 참조와 다를 수 있습니다. MCP 도구 설명자는 신뢰할 수 있습니다.

출처: [아후자시드/블렌더-mcp](https://github.com/ahujasid/blender-mcp)
