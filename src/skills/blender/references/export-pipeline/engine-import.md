# Engine Import

## Unreal Engine 5

1. Import FBX with Combine Meshes off for modular
2. Import Normals: Import Normals and Tangents
3. Measure a known 1 m Blender edge after import. It should be 100 cm in Unreal.
4. Materials: Create Material Instances from imported slots
5. Export the render mesh `SM_Crate` and its convex proxy `UCX_SM_Crate_01` in the same FBX.

## Unity

1. GLTF or FBX import
2. Scale Factor: 1, verify
3. Generate Lightmap UVs if not provided
4. Humanoid rig: Configure Avatar mapping

## Godot 4

1. GLB preferred
2. Root scale 1.0
3. Materials: StandardMaterial3D from PBR textures
4. For a collision-only mesh in a GLB, append `-colonly` for a static triangle mesh or `-convcolonly` for convex collision shapes.

## First Import Test Checklist

- [ ] Known dimension matches, door = 2m
- [ ] Normals correct, no black faces
- [ ] Textures assigned
- [ ] Pivot at expected location
- [ ] Animation plays, if rigged
