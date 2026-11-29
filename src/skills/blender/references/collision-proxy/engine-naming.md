# Engine Collision Naming

| Engine | Pattern |
|--------|---------|
| Unreal | Export the render mesh `SM_Crate` and its convex proxy `UCX_SM_Crate_01` in the same FBX. |
| Unity | Assign a MeshCollider or primitive collider on the prefab. |
| Godot | For a collision-only mesh in a GLB, append `-colonly` for a static triangle mesh or `-convcolonly` for convex collision shapes. |

[Unreal FBX static mesh pipeline](https://dev.epicgames.com/documentation/en-us/unreal-engine/fbx-static-mesh-pipeline-in-unreal-engine) · [Godot import suffixes](https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_3d_scenes/node_type_customization.html)
