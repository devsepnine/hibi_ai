# 엔진 충돌 이름 지정

| 엔진 | 패턴 |
|--------|---------|
| Unreal | 렌더 메시 `SM_Crate`와 볼록 충돌 메시 `UCX_SM_Crate_01`을 같은 FBX에 내보낸다. |
| Unity | 프리팹에서 MeshCollider 또는 기본 콜라이더를 지정한다. |
| Godot | GLB에서 충돌 전용 메시 이름 끝에 `-colonly`를 붙이면 정적 삼각형 충돌체가, `-convcolonly`를 붙이면 볼록 충돌체가 생성된다. |

[Unreal FBX 정적 메시 가져오기](https://dev.epicgames.com/documentation/en-us/unreal-engine/fbx-static-mesh-pipeline-in-unreal-engine) · [Godot 가져오기 접미사](https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_3d_scenes/node_type_customization.html)
