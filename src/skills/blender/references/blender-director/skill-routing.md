# Guide Routing Reference

Extended routing tables for the Blender Director.

## By Engine Target

| Engine | Export Guide | Notes |
|--------|--------------|-------|
| Unity | [unity-export](../unity-export/guide.md) | GLB/GLTF modern; FBX for humanoid/legacy |
| Unreal | [unreal-export](../unreal-export/guide.md) | FBX; UCX collision; verify cm scale |
| Godot | [godot-export](../godot-export/guide.md) | GLTF/GLB preferred |
| Generic / multi | [export-pipeline](../export-pipeline/guide.md) | Confirm axis and scale; then engine guide if known |

## By Production Phase

| Phase | Lead Guide | Validators |
|-------|------------|------------|
| Reference analysis | [blender-director](../blender-director/guide.md) + [reference-image-match](../shared/reference-image-match.md) | [reference-analysis-template](../shared/reference-analysis-template.md) |
| Genre / style / world lock | matching genre/style/world/mood guide | production brief |
| Blockout | [blender-modeler](../blender-modeler/guide.md) / discipline guide | [blender-director](../blender-director/guide.md) |
| Detail pass | discipline guide | [asset-optimization](../asset-optimization/guide.md) |
| UV pass | [uv-workflow](../uv-workflow/guide.md) | [texture-workflow](../texture-workflow/guide.md) |
| Look dev | [lookdev](../lookdev/guide.md) + [materials](../materials/guide.md) | style guide, [qa-review](../qa-review/guide.md) |
| Camera / shot | [camera-cinematography](../camera-cinematography/guide.md) | [rendering](../rendering/guide.md) |
| FX / sim | [vfx-fx](../vfx-fx/guide.md) / [physics-sim](../physics-sim/guide.md) / [cloth-sim](../cloth-sim/guide.md) | [compositing](../compositing/guide.md) |
| Reference compare | [rendering](../rendering/guide.md) + [lighting](../lighting/guide.md) | [visual-match-checklist](../shared/visual-match-checklist.md) |
| Scene layout | [scene-assembly](../scene-assembly/guide.md) + [set-dressing](../set-dressing/guide.md) | [qa-review](../qa-review/guide.md) |
| Performance | [asset-optimization](../asset-optimization/guide.md) + [lod-pipeline](../lod-pipeline/guide.md) | [collision-proxy](../collision-proxy/guide.md) |
| Delivery | [unity-export](../unity-export/guide.md) / [unreal-export](../unreal-export/guide.md) / [godot-export](../godot-export/guide.md) / [export-pipeline](../export-pipeline/guide.md) | [qa-review](../qa-review/guide.md) + [validation-checklist](../shared/validation-checklist.md) |

## Style + Discipline Matrix, core

|  | Hard Surface | Prop | Vehicle | Environment | Character | Creature |
|--|-------------|------|---------|-------------|-----------|----------|
| Horror | + [horror-style](../horror-style/guide.md) | + [horror-style](../horror-style/guide.md) | + [horror-style](../horror-style/guide.md) | + [horror-style](../horror-style/guide.md) | + [horror-style](../horror-style/guide.md) | + [horror-style](../horror-style/guide.md) |
| PSX Horror | + [psx-horror-style](../psx-horror-style/guide.md) | + [psx-horror-style](../psx-horror-style/guide.md) | + [psx-horror-style](../psx-horror-style/guide.md) | + [psx-horror-style](../psx-horror-style/guide.md) | + [psx-horror-style](../psx-horror-style/guide.md) | + [psx-horror-style](../psx-horror-style/guide.md) |
| Lowpoly | + [lowpoly-style](../lowpoly-style/guide.md) | + [lowpoly-style](../lowpoly-style/guide.md) | + [lowpoly-style](../lowpoly-style/guide.md) | + [lowpoly-style](../lowpoly-style/guide.md) | + [lowpoly-style](../lowpoly-style/guide.md) | + [lowpoly-style](../lowpoly-style/guide.md) |
| Anime | + [anime-style](../anime-style/guide.md) | + [anime-style](../anime-style/guide.md) | + [anime-style](../anime-style/guide.md) | + [anime-style](../anime-style/guide.md) | + [anime-style](../anime-style/guide.md) | + [anime-style](../anime-style/guide.md) |
| Voxel | + [voxel-style](../voxel-style/guide.md) | + [voxel-style](../voxel-style/guide.md) | + [voxel-style](../voxel-style/guide.md) | + [voxel-style](../voxel-style/guide.md) | + [voxel-style](../voxel-style/guide.md) | + [voxel-style](../voxel-style/guide.md) |
| Isometric | + [isometric-style](../isometric-style/guide.md) | + [isometric-style](../isometric-style/guide.md) | + [isometric-style](../isometric-style/guide.md) | + [isometric-style](../isometric-style/guide.md) | + [isometric-style](../isometric-style/guide.md) | + [isometric-style](../isometric-style/guide.md) |
| Stylized | + [stylized-style](../stylized-style/guide.md) | + [stylized-style](../stylized-style/guide.md) | + [stylized-style](../stylized-style/guide.md) | + [stylized-style](../stylized-style/guide.md) | + [stylized-style](../stylized-style/guide.md) | + [stylized-style](../stylized-style/guide.md) |
| Realistic | + [realistic-style](../realistic-style/guide.md) | + [realistic-style](../realistic-style/guide.md) | + [realistic-style](../realistic-style/guide.md) | + [realistic-style](../realistic-style/guide.md) | + [realistic-style](../realistic-style/guide.md) | + [realistic-style](../realistic-style/guide.md) |

Add world/mood/genre packs on top e.g. `sci-fi-punk-worlds` + `neon-retrofuturism` + `genre-shooter`.

## Pack Routers, load references inside

| Pack | Examples covered in refs |
|------|--------------------------|
| [sci-fi-punk-worlds](../sci-fi-punk-worlds/guide.md) | hard sci-fi, space, cyber/steam/diesel/atom/solar/bio/clockpunk |
| [fantasy-worlds](../fantasy-worlds/guide.md) | medieval, high/dark/urban fantasy |
| [historical-worlds](../historical-worlds/guide.md) | western, pirate, samurai, viking, ancients, victorian, military |
| [apocalypse-worlds](../apocalypse-worlds/guide.md) | wasteland, zombie, dystopia/utopia, alien invasion |
| [biome-worlds](../biome-worlds/guide.md) | underwater, desert, arctic, jungle, underground, floating islands |
| [indie-horror-aesthetics](../indie-horror-aesthetics/guide.md) | Silent Hill, Fear to Fathom, Puppet Combo, corporate, cabin/hospital/forest |
| [character-archetypes](../character-archetypes/guide.md) | fantasy races, horror bodies, sci-fi bodies, role kits |
| [visual-console-eras](../visual-console-eras/guide.md) | PS1-PS5, CRT, VHS, DOS, arcade, film grain |
| [painterly-style](../painterly-style/guide.md) | watercolor, oil |
| [stop-motion-craft-style](../stop-motion-craft-style/guide.md) | claymation, paper craft |
| [genre-rpg](../genre-rpg/guide.md) | JRPG, CRPG, ARPG, MMORPG |
| [genre-shooter](../genre-shooter/guide.md) | FPS, TPS, BR, extraction |
| [genre-strategy-sim](../genre-strategy-sim/guide.md) | RTS, TBS, TD, MOBA, city/colony/life/farming sim |

## Parallel vs Sequential

**Sequential, default:** Genre/style lock → Modeling → UV → Materials → Lookdev → Export

**Parallel allowed:**
- Material prototyping while UVs in progress, separate collections
- Lighting setup while optimization runs on duplicate collection
- Collision proxies while LOD1+ generates
- Mood/world reference gathering during blockout

**Never parallel:**
- Retopology before sculpt complete
- Export before validation / qa-review
- Rigging before final topology locked
- Engine export before LOD/collision plan when required
