# Unreal Export

Unreal Engine-specific Blender export for FBX scale, LODs, UCX collision, sockets, materials, and skeletal mesh workflows via MCP.

UE-ready FBX. Correct centimeter scale awareness. UCX collision. LOD and socket naming.

## When to Use

- Static mesh or skeletal mesh to Unreal
- UCX/UBX collision export
- LOD chain import
- Socket / pivot setup for gameplay

## Pre-Flight

1. `asset-optimization` PASS
2. `lod-pipeline` for LOD0-N
3. `collision-proxy` for UCX meshes
4. Apply scale; pivots at intended UE origin

## Scale Note

Use the FBX unit conversion settings specified by the project. Measure a known 1 m Blender edge after import. It should be 100 cm in Unreal.

## FBX Defaults, Static

```
Selected Objects
Apply Scalings: FBX All
Forward: -Z Forward
Up: Y Up
Mesh: ON
Smoothing: Face
```

## Naming for UE

| Type | Pattern |
|------|---------|
| Static mesh | `SM_Name` |
| Skeletal | `SK_Name` |
| Skeleton | `SKEL_Name` |
| LOD | `SM_Name_LOD0` … |
| Collision | `UCX_SM_Name_01` |
| Socket empty | `SOCKET_SM_Name_01` |

## Collision

- Prefer convex UCX pieces over complex mesh colliders
- Export the render mesh `SM_Crate` and its convex proxy `UCX_SM_Crate_01` in the same FBX.
- See `collision-proxy`

## Skeletal

- UE mannequin-oriented proportions when required
- Root bone; no leftover Blender deform leftovers
- Export morph targets if needed, shape keys

## Verify in Unreal

- [ ] Scale, door ~200cm, character ~180cm
- [ ] Collision wireframe
- [ ] LODs auto-detected
- [ ] Materials / texture sampling
- [ ] Sockets transform

## Constraints

### MUST DO
- Confirm scale with known-dimension test
- Prefix each custom convex hull with `UCX_`
- Validate LODs and materials after import

### MUST NOT DO
- Export without collision plan for physics actors
- Mix unit systems undocumented

## Reference Guide

| Topic | Reference | Load When |
|-------|-----------|----------|
| Unreal Checklist | [Unreal Import Checklist](unreal-checklist.md) | When needed |
| Ucx Naming | [UCX Naming](ucx-naming.md) | When needed |

## Related guides

[export-pipeline](../export-pipeline/guide.md), [lod-pipeline](../lod-pipeline/guide.md), [collision-proxy](../collision-proxy/guide.md), [asset-optimization](../asset-optimization/guide.md), [materials](../materials/guide.md)

Search terms: `Unreal`, `UE5`, `UE4`, `Unreal export`, `UCX`, `Unreal LOD`, `skeletal mesh`, `Unreal FBX`, `socket`.
