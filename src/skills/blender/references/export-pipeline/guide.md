# Export Pipeline

Production export from Blender to FBX, GLTF, OBJ, USD, and Alembic with scale, pivot, rotation, normals, materials, animation, and collision verification via MCP.

Verified, engine-ready exports. Correct scale, axis, pivots, and data.

## When to Use

- Final asset delivery
- Engine import preparation
- Animation/rig export
- Batch export of modular kits

## Pre-Export Gate

**Required:** asset-optimization validation PASS before export.

## Workflow

```
Validation PASS → Export Settings → Test Export → Engine Verify
    → Fix Issues → Final Export → Documentation
```

## Format Selection

| Format | Best For |
|--------|----------|
| FBX | Unreal, Unity, legacy, animation |
| GLTF/GLB | Web, Godot, modern Unity |
| OBJ | Static mesh interchange, no rig |
| USD | Pipelines, VFX, multi-asset |
| Alembic | VFX caches, sculpt animation |

## FBX Settings, Game Default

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

## GLTF Settings

```
Format: GLB (single file) or GLTF Separate
Include: Selected Objects
Transform: +Y Up
Compression: Draco (if supported by engine)
```

## Export Verification Matrix

| Check | Method |
|-------|--------|
| Scale | Measure known dimension in engine |
| Pivot | Verify floor contact / grip point |
| Forward axis | Compare to engine convention |
| Normals | Check shading in engine |
| Materials | Verify slot count and textures |
| Animation | Play action in engine |
| Collision | Inspect the collision shape in the target engine |

## Engine-Specific Notes

### Unreal Engine
- Measure a known 1 m Blender edge after import. It should be 100 cm in Unreal.
- Import normals and tangents
- Export the render mesh `SM_Crate` and its convex proxy `UCX_SM_Crate_01` in the same FBX.
- LOD naming for auto-LOD: `SM_Asset_LOD0`

### Unity
- Scale 1.0 typically correct
- GLTF preferred for modern pipelines
- Humanoid rig mapping for characters

### Godot
- GLTF/GLB preferred
- +Y up default

## Collision Export

Choose the proxy name and export grouping for the target importer. [Engine collision naming](../collision-proxy/engine-naming.md)

- Godot 4. For a collision-only mesh in a GLB, append `-colonly` for a static triangle mesh or `-convcolonly` for convex collision shapes.
- Unity. Assign the proxy mesh to a MeshCollider or add a primitive collider on the prefab.

## Animation Export

- Single action per export file, or document action list
- Sample rate: 30fps default
- Bake constraints before export
- Include armature + skinned mesh in same file
- No unapplied scale on rig

## Batch Export, Modular Kits

```
1. Select COL_Export collection
2. Export each module OR combined atlas per project spec
3. Maintain consistent origin per module type
4. Document grid snap points in README
```

## MCP Integration

1. Select export collection via MCP
2. Configure export settings via MCP
3. Execute export via MCP
4. Verify output file exists
5. Log export settings in delivery documentation

## Delivery Documentation Template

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

## Constraints

### MUST DO
- Pass asset-optimization before export
- Apply rotation and scale as required while preserving the export pivot
- Test import in target engine
- Document scale and axis conventions

### MUST NOT DO
- Export with unapplied scale
- Export without validation
- Assume default FBX settings work for all engines
- Export all modifiers without testing engine result

## Reference Guide

| Topic | Reference | Load When |
|-------|-----------|-----------|
| Engine import | [Engine Import](engine-import.md) | First import test |
| Validation | [Asset Validation Checklist](../shared/validation-checklist.md) | Pre-export gate |

## Related guides

[asset-optimization](../asset-optimization/guide.md), [blender-modeler](../blender-modeler/guide.md), [materials](../materials/guide.md)

Search terms: `export`, `FBX`, `GLTF`, `GLB`, `OBJ`, `USD`, `Alembic`, `Unity`, `Unreal`, `game engine import`.
