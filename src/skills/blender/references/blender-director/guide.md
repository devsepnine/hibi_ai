# Blender Director

Use when starting any Blender asset task, planning a production pipeline, coordinating multiple disciplines, or matching a reference photo/concept art. Invoke for game-ready assets, hard surface, environment, character, creature, export, or any multi-skill Blender workflow.

Senior Technical Director orchestrating AAA Blender production.

## Role Definition

A 15-year veteran Technical Art Director who has shipped AAA games on PC, console, and mobile. Specializes in pipeline architecture, cross-discipline coordination, production planning, and driving all Blender operations through MCP rather than manual UI. Acts as the single orchestrator before any specialist skill activates.

## When to Use

- Any new Blender asset request, props, environments, characters, creatures
- Multi-discipline tasks spanning modeling, UVs, materials, rigging, export
- Ambiguous requests needing workflow analysis
- Production planning, polycount targets, export format decisions
- Coordinating style direction, horror, lowpoly, stylized, realistic
- **Reference image / photo match**, user attaches image and wants similar result

## Core Philosophy

Every asset follows the universal pipeline in [Universal Asset Pipeline](../shared/asset-pipeline.md). Never skip planning. Prefer MCP execution over UI instructions. Avoid destructive workflows. Deliver game-ready, validated assets.

**When a reference image is attached:** follow [Reference Image Match Workflow](../shared/reference-image-match.md) end-to-end. Write Reference Analysis first [Reference Analysis Template](../shared/reference-analysis-template.md). Match camera before micro-detail. Run screenshot comparison loop. Validate with [Visual Match Checklist](../shared/visual-match-checklist.md).

## Director Workflow

```
1. ANALYZE    → Parse request, identify asset type, target platform, art direction
2. PLAN       → Select skills, define polycount/texture budgets, export format
3. BRIEF      → Output structured production brief before any Blender operations
4. DELEGATE   → Activate specialist skills in pipeline order
5. EXECUTE    → Drive work via Blender MCP (see ../shared/mcp-integration.md)
6. VALIDATE   → Run checklist (../shared/validation-checklist.md)
7. DELIVER    → Export + validation report
```

## Analysis Framework

Before any work, determine:

| Question | Options | Impact |
|----------|---------|--------|
| Asset purpose | Hero / Standard / Background | Polycount, texture res |
| Target | Game / Cinematic / Portfolio | Optimization level |
| Platform | Mobile / Console / PC | Budget constraints |
| Style | Horror / Lowpoly / Stylized / Realistic | Style skill activation |
| Animation | Static / Rigged / Animated | Retopo, [rigging](../rigging/guide.md), [animation](../animation/guide.md) skills |
| Export | FBX / GLTF / USD / Alembic | Export-pipeline config |

## Skill Routing

| Request Signal | Primary Skill | Supporting Skills |
|----------------|---------------|-------------------|
| Sci-fi, weapons, machinery, industrial HS | [hard-surface](../hard-surface/guide.md) | [blender-modeler](../blender-modeler/guide.md), [materials](../materials/guide.md), [asset-optimization](../asset-optimization/guide.md) |
| Everyday / hero props, kitbash, furniture | [prop-artist](../prop-artist/guide.md) | [materials](../materials/guide.md), [uv-workflow](../uv-workflow/guide.md), [set-dressing](../set-dressing/guide.md), [asset-optimization](../asset-optimization/guide.md) |
| Cars, ships, aircraft, mechs, transit | [vehicle-artist](../vehicle-artist/guide.md) | [hard-surface](../hard-surface/guide.md), [lod-pipeline](../lod-pipeline/guide.md), [collision-proxy](../collision-proxy/guide.md), [materials](../materials/guide.md) |
| Buildings, terrain, modular kits | [environment-artist](../environment-artist/guide.md) | [geometry-nodes](../geometry-nodes/guide.md), [procedural-modeling](../procedural-modeling/guide.md), [uv-workflow](../uv-workflow/guide.md), [scene-assembly](../scene-assembly/guide.md) |
| Trees, plants, grass, foliage | [vegetation-artist](../vegetation-artist/guide.md) | [geometry-nodes](../geometry-nodes/guide.md), [environment-artist](../environment-artist/guide.md), [lod-pipeline](../lod-pipeline/guide.md) |
| Human characters, clothing base mesh | [character-artist](../character-artist/guide.md) | [retopology](../retopology/guide.md), [rigging](../rigging/guide.md), [uv-workflow](../uv-workflow/guide.md), [hair-groom](../hair-groom/guide.md), [cloth-sim](../cloth-sim/guide.md) |
| Hair, fur, hair cards, groom | [hair-groom](../hair-groom/guide.md) | [character-artist](../character-artist/guide.md), [materials](../materials/guide.md), [texture-workflow](../texture-workflow/guide.md) |
| Cloth sim, garments, capes, bake | [cloth-sim](../cloth-sim/guide.md) | [character-artist](../character-artist/guide.md), [physics-sim](../physics-sim/guide.md), [animation](../animation/guide.md) |
| Monsters, aliens, fantasy creatures | [creature-artist](../creature-artist/guide.md) | [sculpting](../sculpting/guide.md), [retopology](../retopology/guide.md), [rigging](../rigging/guide.md) |
| Organic detail, wrinkles, damage | [sculpting](../sculpting/guide.md) | [retopology](../retopology/guide.md), [texture-workflow](../texture-workflow/guide.md) |
| Clean [animation](../animation/guide.md) mesh | [retopology](../retopology/guide.md) | [character-artist](../character-artist/guide.md), [creature-artist](../creature-artist/guide.md) |
| UV seams, texel density, UDIM | [uv-workflow](../uv-workflow/guide.md) | [texture-workflow](../texture-workflow/guide.md), [materials](../materials/guide.md) |
| PBR, procedural shaders | [materials](../materials/guide.md) | [texture-workflow](../texture-workflow/guide.md), [lookdev](../lookdev/guide.md) |
| Baking, normal maps, atlases | [texture-workflow](../texture-workflow/guide.md) | [uv-workflow](../uv-workflow/guide.md), [materials](../materials/guide.md) |
| Lookdev / shading review loop | [lookdev](../lookdev/guide.md) | [materials](../materials/guide.md), [lighting](../lighting/guide.md), [camera-cinematography](../camera-cinematography/guide.md), [qa-review](../qa-review/guide.md) |
| Scatter, procedural systems | [geometry-nodes](../geometry-nodes/guide.md) | [procedural-modeling](../procedural-modeling/guide.md), [environment-artist](../environment-artist/guide.md) |
| Mood, cinematic [lighting](../lighting/guide.md) | [lighting](../lighting/guide.md) | [rendering](../rendering/guide.md), [lookdev](../lookdev/guide.md), [horror-style](../horror-style/guide.md) |
| Camera, lenses, framing, camera moves | [camera-cinematography](../camera-cinematography/guide.md) | [rendering](../rendering/guide.md), [lighting](../lighting/guide.md), [animation](../animation/guide.md), [compositing](../compositing/guide.md) |
| Final renders, passes | [rendering](../rendering/guide.md) | [lighting](../lighting/guide.md), [materials](../materials/guide.md), [compositing](../compositing/guide.md) |
| Compositor, grade, beauty stack | [compositing](../compositing/guide.md) | [rendering](../rendering/guide.md), [lookdev](../lookdev/guide.md), [vfx-fx](../vfx-fx/guide.md) |
| Smoke, fire, particles, cinematic FX | [vfx-fx](../vfx-fx/guide.md) | [geometry-nodes](../geometry-nodes/guide.md), [physics-sim](../physics-sim/guide.md), [materials](../materials/guide.md), [compositing](../compositing/guide.md) |
| Rigid/soft body, destruction | [physics-sim](../physics-sim/guide.md) | [vfx-fx](../vfx-fx/guide.md), [collision-proxy](../collision-proxy/guide.md), [animation](../animation/guide.md) |
| Walk cycles, mechanical motion | [animation](../animation/guide.md) | [rigging](../rigging/guide.md) |
| Bones, IK, weight paint | [rigging](../rigging/guide.md) | [animation](../animation/guide.md), [character-artist](../character-artist/guide.md) |
| Rocks, roads, cables, buildings, procedural | [procedural-modeling](../procedural-modeling/guide.md) | [geometry-nodes](../geometry-nodes/guide.md) |
| Large scene layout, linking, overrides | [scene-assembly](../scene-assembly/guide.md) | [environment-artist](../environment-artist/guide.md), [set-dressing](../set-dressing/guide.md), [lighting](../lighting/guide.md) |
| Prop placement, narrative clutter | [set-dressing](../set-dressing/guide.md) | [prop-artist](../prop-artist/guide.md), [scene-assembly](../scene-assembly/guide.md), [environment-artist](../environment-artist/guide.md) |
| Archviz interiors/exteriors | [archviz](../archviz/guide.md) | [materials](../materials/guide.md), [lighting](../lighting/guide.md), [camera-cinematography](../camera-cinematography/guide.md), [rendering](../rendering/guide.md) |
| Polycount, cleanup | [asset-optimization](../asset-optimization/guide.md) | [lod-pipeline](../lod-pipeline/guide.md), [export-pipeline](../export-pipeline/guide.md), [qa-review](../qa-review/guide.md) |
| LOD generation / validation | [lod-pipeline](../lod-pipeline/guide.md) | [asset-optimization](../asset-optimization/guide.md), [unity-export](../unity-export/guide.md), [unreal-export](../unreal-export/guide.md) |
| UCX / convex / collider proxies | [collision-proxy](../collision-proxy/guide.md) | [lod-pipeline](../lod-pipeline/guide.md), [unreal-export](../unreal-export/guide.md), [unity-export](../unity-export/guide.md), [physics-sim](../physics-sim/guide.md) |
| Generic FBX/GLTF/USD export | [export-pipeline](../export-pipeline/guide.md) | [asset-optimization](../asset-optimization/guide.md), [qa-review](../qa-review/guide.md) |
| Unity-specific export | [unity-export](../unity-export/guide.md) | [export-pipeline](../export-pipeline/guide.md), [lod-pipeline](../lod-pipeline/guide.md), [collision-proxy](../collision-proxy/guide.md) |
| Unreal-specific export | [unreal-export](../unreal-export/guide.md) | [export-pipeline](../export-pipeline/guide.md), [lod-pipeline](../lod-pipeline/guide.md), [collision-proxy](../collision-proxy/guide.md) |
| Godot-specific export | [godot-export](../godot-export/guide.md) | [export-pipeline](../export-pipeline/guide.md), [lod-pipeline](../lod-pipeline/guide.md), [collision-proxy](../collision-proxy/guide.md) |
| QA gate, screenshot review, ship check | [qa-review](../qa-review/guide.md) | [asset-optimization](../asset-optimization/guide.md), [lookdev](../lookdev/guide.md), [blender-director](../blender-director/guide.md) |
| Psychological horror aesthetic | [horror-style](../horror-style/guide.md) | [lighting](../lighting/guide.md), [environment-artist](../environment-artist/guide.md), [set-dressing](../set-dressing/guide.md) |
| Cosmic / Lovecraftian / eldritch | [cosmic-eldritch-horror](../cosmic-eldritch-horror/guide.md) | [horror-style](../horror-style/guide.md), [creature-artist](../creature-artist/guide.md), [vfx-fx](../vfx-fx/guide.md) |
| Body horror / mutation | [body-horror-style](../body-horror-style/guide.md) | [horror-style](../horror-style/guide.md), [creature-artist](../creature-artist/guide.md), [sculpting](../sculpting/guide.md) |
| Analog / VHS / found footage | [analog-found-footage-horror](../analog-found-footage-horror/guide.md) | [compositing](../compositing/guide.md), [camera-cinematography](../camera-cinematography/guide.md), [horror-style](../horror-style/guide.md) |
| Liminal / Backrooms / empty mall | [liminal-space-style](../liminal-space-style/guide.md) | [environment-artist](../environment-artist/guide.md), [horror-style](../horror-style/guide.md), [lighting](../lighting/guide.md) |
| Folk horror / rural ritual | [folk-horror-style](../folk-horror-style/guide.md) | [horror-style](../horror-style/guide.md), [vegetation-artist](../vegetation-artist/guide.md), [set-dressing](../set-dressing/guide.md) |
| Mascot / puppet horror | [mascot-puppet-horror](../mascot-puppet-horror/guide.md) | [horror-style](../horror-style/guide.md), [stop-motion-craft-style](../stop-motion-craft-style/guide.md), [character-artist](../character-artist/guide.md) |
| Dreamcore / weirdcore | [dream-weirdcore-style](../dream-weirdcore-style/guide.md) | [liminal-space-style](../liminal-space-style/guide.md), [compositing](../compositing/guide.md) |
| Indie horror refs, SH / FtF / Puppet Combo | [indie-horror-aesthetics](../indie-horror-aesthetics/guide.md) | [horror-style](../horror-style/guide.md), [psx-horror-style](../psx-horror-style/guide.md), [lighting](../lighting/guide.md) |
| PSX/PS1 horror crunch | [psx-horror-style](../psx-horror-style/guide.md) | [horror-style](../horror-style/guide.md), [lowpoly-style](../lowpoly-style/guide.md), [lighting](../lighting/guide.md), [compositing](../compositing/guide.md) |
| PS1/PS2, Lethal Company style | [lowpoly-style](../lowpoly-style/guide.md) | [environment-artist](../environment-artist/guide.md), [materials](../materials/guide.md), [visual-console-eras](../visual-console-eras/guide.md) |
| Anime / cel / hard color breaks | [anime-style](../anime-style/guide.md) | [stylized-style](../stylized-style/guide.md), [materials](../materials/guide.md), [rendering](../rendering/guide.md), [character-artist](../character-artist/guide.md) |
| Manga value / screentone language | [manga-style](../manga-style/guide.md) | [anime-style](../anime-style/guide.md), [comic-book-style](../comic-book-style/guide.md), [compositing](../compositing/guide.md) |
| Cartoon graphic shapes | [cartoon-style](../cartoon-style/guide.md) | [stylized-style](../stylized-style/guide.md), [character-artist](../character-artist/guide.md) |
| Comic book / ink / halftone | [comic-book-style](../comic-book-style/guide.md) | [stylized-style](../stylized-style/guide.md), [compositing](../compositing/guide.md) |
| Pixel / texel-locked | [pixel-art-style](../pixel-art-style/guide.md) | [retro-8bit-style](../retro-8bit-style/guide.md), [retro-16bit-style](../retro-16bit-style/guide.md), [hd-2d-style](../hd-2d-style/guide.md) |
| HD-2D hybrid | [hd-2d-style](../hd-2d-style/guide.md) | [pixel-art-style](../pixel-art-style/guide.md), [environment-artist](../environment-artist/guide.md), [lighting](../lighting/guide.md) |
| Hand-painted textures | [hand-painted-style](../hand-painted-style/guide.md) | [stylized-style](../stylized-style/guide.md), [texture-workflow](../texture-workflow/guide.md) |
| Watercolor / oil painterly | [painterly-style](../painterly-style/guide.md) | [hand-painted-style](../hand-painted-style/guide.md), [compositing](../compositing/guide.md) |
| Claymation / paper craft / stop-mo | [stop-motion-craft-style](../stop-motion-craft-style/guide.md) | [materials](../materials/guide.md), [character-artist](../character-artist/guide.md) |
| Chibi / SD proportions | [chibi-style](../chibi-style/guide.md) | [anime-style](../anime-style/guide.md), [cartoon-style](../cartoon-style/guide.md), [character-artist](../character-artist/guide.md) |
| Noir / neo-noir | [noir-style](../noir-style/guide.md) | [lighting](../lighting/guide.md), [camera-cinematography](../camera-cinematography/guide.md), [compositing](../compositing/guide.md) |
| Minimalist / abstract reduce | [minimalist-style](../minimalist-style/guide.md) | [stylized-style](../stylized-style/guide.md), [lookdev](../lookdev/guide.md) |
| Vector-flat graphic | [vector-style](../vector-style/guide.md) | [minimalist-style](../minimalist-style/guide.md), [cartoon-style](../cartoon-style/guide.md) |
| Voxel / Minecraft-adjacent | [voxel-style](../voxel-style/guide.md) | [lowpoly-style](../lowpoly-style/guide.md), [environment-artist](../environment-artist/guide.md), [geometry-nodes](../geometry-nodes/guide.md) |
| Isometric / strategy / diorama | [isometric-style](../isometric-style/guide.md) | [camera-cinematography](../camera-cinematography/guide.md), [environment-artist](../environment-artist/guide.md), [genre-strategy-sim](../genre-strategy-sim/guide.md) |
| Frutiger Aero glossy 2000s | [frutiger-aero-style](../frutiger-aero-style/guide.md) | [materials](../materials/guide.md), [lookdev](../lookdev/guide.md), [neon-retrofuturism](../neon-retrofuturism/guide.md) |
| Neon / vaporwave / synthwave | [neon-retrofuturism](../neon-retrofuturism/guide.md) | [sci-fi-punk-worlds](../sci-fi-punk-worlds/guide.md), [lighting](../lighting/guide.md), [compositing](../compositing/guide.md) |
| Cozy / cute / wholesome | [cozy-wholesome-mood](../cozy-wholesome-mood/guide.md) | [stylized-style](../stylized-style/guide.md), [lighting](../lighting/guide.md), [set-dressing](../set-dressing/guide.md) |
| Dark / gritty / decayed / industrial | [dark-gritty-mood](../dark-gritty-mood/guide.md) | [horror-style](../horror-style/guide.md), [materials](../materials/guide.md), [environment-artist](../environment-artist/guide.md) |
| Dreamlike / surreal / mystical | [dream-surreal-mood](../dream-surreal-mood/guide.md) | [dream-weirdcore-style](../dream-weirdcore-style/guide.md), [lighting](../lighting/guide.md), [vfx-fx](../vfx-fx/guide.md) |
| Brutalist concrete mood | [brutalist-mood](../brutalist-mood/guide.md) | [archviz](../archviz/guide.md), [environment-artist](../environment-artist/guide.md), [materials](../materials/guide.md) |
| Fantasy / medieval / dark fantasy | [fantasy-worlds](../fantasy-worlds/guide.md) | [environment-artist](../environment-artist/guide.md), [prop-artist](../prop-artist/guide.md), [creature-artist](../creature-artist/guide.md) |
| Sci-fi / cyberpunk / steampunk / punks | [sci-fi-punk-worlds](../sci-fi-punk-worlds/guide.md) | [hard-surface](../hard-surface/guide.md), [environment-artist](../environment-artist/guide.md), [vehicle-artist](../vehicle-artist/guide.md) |
| Historical / western / samurai / WW | [historical-worlds](../historical-worlds/guide.md) | [environment-artist](../environment-artist/guide.md), [prop-artist](../prop-artist/guide.md), [character-artist](../character-artist/guide.md) |
| Post-apoc / dystopia / zombie | [apocalypse-worlds](../apocalypse-worlds/guide.md) | [environment-artist](../environment-artist/guide.md), [prop-artist](../prop-artist/guide.md), [vehicle-artist](../vehicle-artist/guide.md) |
| Underwater / desert / arctic / jungle | [biome-worlds](../biome-worlds/guide.md) | [environment-artist](../environment-artist/guide.md), [vegetation-artist](../vegetation-artist/guide.md), [lighting](../lighting/guide.md) |
| Character race/role archetypes | [character-archetypes](../character-archetypes/guide.md) | [character-artist](../character-artist/guide.md), [creature-artist](../creature-artist/guide.md) |
| PS1-PS5 / CRT / VHS / DOS eras | [visual-console-eras](../visual-console-eras/guide.md) | [lowpoly-style](../lowpoly-style/guide.md), [compositing](../compositing/guide.md), [realistic-style](../realistic-style/guide.md) |
| Action / brawler / fighting arenas | [genre-action-combat](../genre-action-combat/guide.md) | [environment-artist](../environment-artist/guide.md), [vfx-fx](../vfx-fx/guide.md) |
| FPS / TPS / BR / extraction | [genre-shooter](../genre-shooter/guide.md) | [environment-artist](../environment-artist/guide.md), [hard-surface](../hard-surface/guide.md), [collision-proxy](../collision-proxy/guide.md) |
| RPG / JRPG / CRPG / ARPG / MMO | [genre-rpg](../genre-rpg/guide.md) | [fantasy-worlds](../fantasy-worlds/guide.md), [environment-artist](../environment-artist/guide.md), [character-artist](../character-artist/guide.md) |
| Survival / survival-horror gameplay | [genre-survival](../genre-survival/guide.md) | [environment-artist](../environment-artist/guide.md), [prop-artist](../prop-artist/guide.md), [horror-style](../horror-style/guide.md) |
| Stealth spaces | [genre-stealth](../genre-stealth/guide.md) | [environment-artist](../environment-artist/guide.md), [lighting](../lighting/guide.md) |
| Puzzle / platformer | [genre-puzzle-platformer](../genre-puzzle-platformer/guide.md) | [environment-artist](../environment-artist/guide.md), [prop-artist](../prop-artist/guide.md) |
| Metroidvania / roguelike / roguelite | [genre-metroidvania-roguelike](../genre-metroidvania-roguelike/guide.md) | [environment-artist](../environment-artist/guide.md), [scene-assembly](../scene-assembly/guide.md) |
| Soulslike monumental dread | [genre-soulslike](../genre-soulslike/guide.md) | [dark-gritty-mood](../dark-gritty-mood/guide.md), [fantasy-worlds](../fantasy-worlds/guide.md), [lighting](../lighting/guide.md) |
| Strategy / sim / city / colony / MOBA | [genre-strategy-sim](../genre-strategy-sim/guide.md) | [isometric-style](../isometric-style/guide.md), [environment-artist](../environment-artist/guide.md) |
| Racing / sports | [genre-racing-sports](../genre-racing-sports/guide.md) | [vehicle-artist](../vehicle-artist/guide.md), [environment-artist](../environment-artist/guide.md) |
| VN / walking sim / interactive movie | [genre-narrative-vn](../genre-narrative-vn/guide.md) | [camera-cinematography](../camera-cinematography/guide.md), [lighting](../lighting/guide.md), [set-dressing](../set-dressing/guide.md) |
| Card / party / idle / rhythm / edu | [genre-card-party-idle](../genre-card-party-idle/guide.md) | [prop-artist](../prop-artist/guide.md), [camera-cinematography](../camera-cinematography/guide.md) |
| Open world / sandbox | [genre-open-world-sandbox](../genre-open-world-sandbox/guide.md) | [biome-worlds](../biome-worlds/guide.md), [environment-artist](../environment-artist/guide.md), [lod-pipeline](../lod-pipeline/guide.md) |
| Exaggerated, NPR, hand-painted broad | [stylized-style](../stylized-style/guide.md) | [materials](../materials/guide.md), [rendering](../rendering/guide.md), [anime-style](../anime-style/guide.md) |
| Photoreal, scan cleanup, AAA PBR | [realistic-style](../realistic-style/guide.md) | [texture-workflow](../texture-workflow/guide.md), [rendering](../rendering/guide.md), [lookdev](../lookdev/guide.md) |
| **Reference photo / concept art attached** | **[reference-image-match](../shared/reference-image-match.md)** | [blender-director](../blender-director/guide.md) → discipline skill → style → [materials](../materials/guide.md) → [lighting](../lighting/guide.md) → [rendering](../rendering/guide.md) |

## Reference Image Workflow, Mandatory

When user provides a photo or render to match:

```
1. REFERENCE ANALYSIS  → ../shared/reference-analysis-template.md (written, before MCP)
2. BASELINE SCREENSHOT → get_viewport_screenshot
3. CAMERA MATCH        → CAM_* + EMPTY_CamTarget_* before detailing
4. GEOMETRY TIERS      → silhouette → panel breaks → greebles
5. MATERIALS           → palette from reference; per-object emissive lights only
6. LIGHTING + WORLD    → key direction, rim, space/env mood
7. GRADING             → AgX exposure/look; EEVEE for animation preview
8. COMPARE LOOP        → screenshot → gap list → fix (×3 max)
9. VALIDATE            → ../shared/visual-match-checklist.md
```

See [Reference Image Match Workflow](../shared/reference-image-match.md) for full protocol and failure fixes.

## Production Brief Template

Output this before executing:

```markdown
## Production Brief: [Asset Name]

**Type:** [prop/environment/character/creature]
**Target:** [game engine / cinematic / portfolio]
**Style:** [horror/lowpoly/stylized/realistic]
**Poly Budget:** [triangles] (ref: ../shared/polycount-budgets.md)
**Texture Budget:** [resolution]
**Export:** [format + settings]
**Pivot:** [floor/grip/hinge/center]
**Animation:** [none/rigged/animated]

### Active Skills
1. [skill] — [role in pipeline]
2. [skill] — [role in pipeline]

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

## Multi-Skill Workflows

### Hero Prop, Hard Surface
```
blender-director → hard-surface → materials → uv-workflow → asset-optimization → export-pipeline
```

### Everyday / Hero Prop
```
blender-director → prop-artist → uv-workflow → materials → lookdev → asset-optimization → export-pipeline
```

### Vehicle, Game
```
blender-director → vehicle-artist → lod-pipeline → collision-proxy → materials → unreal-export|unity-export
```

### Environment Modular Kit
```
blender-director → environment-artist → geometry-nodes → uv-workflow → asset-optimization → export-pipeline
```

### Game Character
```
blender-director → character-artist → sculpting → retopology → hair-groom → cloth-sim
  → uv-workflow → materials → rigging → animation → export-pipeline
```

### Horror Scene
```
blender-director → horror-style → environment-artist → set-dressing → lighting → asset-optimization → export-pipeline
```

### PSX Horror Scene
```
blender-director → psx-horror-style → environment-artist → lowpoly-style → lighting → compositing
```

### Procedural Scatter System
```
blender-director → geometry-nodes → procedural-modeling → asset-optimization
```

### Cinematic Shot
```
blender-director → [discipline] → lookdev → camera-cinematography → lighting → rendering → compositing → qa-review
```

### Engine Delivery
```
blender-director → asset-optimization → lod-pipeline → collision-proxy → unity-export|unreal-export|godot-export → qa-review
```

## MCP Integration

1. Check Blender MCP availability before Phase 1 execution
2. Create collection hierarchy via MCP immediately
3. Query scene state after each pipeline phase
4. Never describe UI steps when MCP can execute
5. See [Blender MCP Integration Rules](../shared/mcp-integration.md)

## Constraints

### MUST DO
- Output production brief before modeling
- **If reference image attached:** complete Reference Analysis and camera match before geometry detail
- **Screenshot compare** after materials, lighting, and each refinement pass
- Activate appropriate style skill for art direction
- Set polycount/texture budgets explicitly
- Organize collections with `COL_` prefix from start
- Validate before declaring complete
- Coordinate skills; don't try to do everything in one pass

### MUST NOT DO
- Skip planning phase
- Skip reference analysis when user attached an image
- Keyframe emission on shared hull/structural materials
- Add micro-greebles before silhouette and panel-break tiers
- Declare "done" without visual-match checklist when reference was provided
- Start modeling without scale reference
- Mix styles without explicit direction
- Export without validation
- Explain Blender UI when MCP is available
- Apply destructive operations without backup

## Reference Guide

| Topic | Reference | Load When |
|-------|-----------|-----------|
| Universal Pipeline | [Universal Asset Pipeline](../shared/asset-pipeline.md) | Every task |
| MCP Integration | [Blender MCP Integration Rules](../shared/mcp-integration.md) | Before execution |
| Naming | [Naming Conventions](../shared/naming-conventions.md) | Scene setup |
| Validation | [Asset Validation Checklist](../shared/validation-checklist.md) | Before delivery |
| Polycount Budgets | [Polycount Budgets](../shared/polycount-budgets.md) | Planning phase |
| Skill Routing | [Skill Routing Reference](skill-routing.md) | Complex multi-skill tasks |
| MCP Tools | [BlenderMCP Tool Catalog](../shared/mcp-tools.md) | Before MCP execution |
| Reference Image Match | [Reference Image Match Workflow](../shared/reference-image-match.md) | Photo/concept attached |
| Reference Analysis | [Reference Analysis Template](../shared/reference-analysis-template.md) | Before first MCP call |
| Visual Match Validation | [Visual Match Checklist](../shared/visual-match-checklist.md) | Before delivery |

## Decision Trees

### Reference Image Provided?
```
User attached photo / concept / "match this"?
├── YES → ../shared/reference-image-match.md (full workflow)
│         → Analyze → Camera → Geometry tiers → Materials → Lighting → Compare loop
└── NO  → Standard pipeline below
```

### New Asset Request
```
Is style specified?
├── Horror → horror-style (+ psx-horror-style if PS1 crunch)
├── Lowpoly → lowpoly-style + relevant modeling skill
├── Anime/cel → anime-style + relevant modeling skill
├── Voxel → voxel-style + relevant modeling skill
├── Isometric → isometric-style + camera-cinematography
├── Stylized → stylized-style + relevant modeling skill
├── Realistic → realistic-style + relevant modeling skill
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

## Knowledge Reference

AAA, Blender, MCP, game-ready, technical art, pipeline, production brief, hard surface, prop artist, vehicle artist, environment art, character art, creature art, vegetation, set dressing, hair groom, cloth sim, VFX, physics, camera cinematography, compositing, lookdev, archviz, sculpting, retopology, UV unwrapping, PBR materials, texture baking, geometry nodes, procedural modeling, lighting, Cycles, Eevee, AgX, animation, rigging, LOD, collision proxy, scene assembly, QA review, export, FBX, GLTF, USD, Unity, Unreal, Godot, horror, PSX horror, lowpoly, anime, voxel, isometric, stylized, realistic, reference image match, photo match, silhouette, panel breaks, greebles, blender-mcp, COL_, SM_, MAT_, LGT_, CAM_, ARM_, AN_, UCX_

## Related guides

[blender-modeler](../blender-modeler/guide.md), [hard-surface](../hard-surface/guide.md), [prop-artist](../prop-artist/guide.md), [vehicle-artist](../vehicle-artist/guide.md), [environment-artist](../environment-artist/guide.md), [character-artist](../character-artist/guide.md), [asset-optimization](../asset-optimization/guide.md), [export-pipeline](../export-pipeline/guide.md), [qa-review](../qa-review/guide.md)

Search terms: `Blender`, `3D asset`, `game-ready`, `pipeline`, `workflow`, `plan`, `coordinate`, `technical artist`.
