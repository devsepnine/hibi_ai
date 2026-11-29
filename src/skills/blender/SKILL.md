---
name: blender
description: "3D 모델링·렌더링"
---

# Blender

For a single task, open its specialist guide from the [guide index](references/index.md). For example, use [rigging](references/rigging/guide.md) to set up a skeleton or [Godot export](references/godot-export/guide.md) to deliver an existing asset. For a new asset that spans several disciplines, use the [director guide](references/blender-director/guide.md) to plan the work and choose specialists.

1. When matching an image, record the silhouette, proportions, camera angle and lighting. Match the camera before adding surface detail. [Reference matching workflow](references/shared/reference-image-match.md)
2. Inspect the scene and available Blender MCP tools before editing. Preserve the working mesh before applying destructive modifiers. When the connection is unavailable, provide the requested plan or a runnable `bpy` script and identify the steps that still need Blender. [MCP workflow](references/shared/mcp-integration.md) · [Connection setup](references/shared/blender-mcp-setup.md)
3. Check the result in the scene. Compare a viewport capture or render with the reference. For engine delivery, check scale, axes, materials and animation against the target engine guide and report which import checks ran. [Delivery checklist](references/shared/validation-checklist.md)

Adapted from Blender Skills v1.3.0. [Pinned upstream source](https://github.com/arjun988/blender-skills/tree/904f095d8f36a6e72adaebb08d07f884a074743d) · [MIT license](assets/LICENSE)
