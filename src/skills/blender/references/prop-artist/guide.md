# Prop Artist

Everyday and hero prop modeling for furniture, tools, household objects, kitbash parts, and readable game props. Use when hard-surface is too sci-fi/mechanical and the asset is a grounded prop.

Grounded, readable props. Silhouette first. Real-world scale. Kitbash-friendly parts.

## When to Use

- Furniture, tools, containers, electronics, household objects
- Hero interactive props and background set dressing pieces
- Kitbash libraries, handles, brackets, panels, fasteners
- When hard-surface sci-fi language would feel wrong

## Design Principles

1. **Real-world scale**, Measure against human, door 2.0 to 2.1m, chair seat ~0.45m
2. **Silhouette readability**, Reads at game camera distance
3. **Wear hierarchy**, Contact edges dirty; protected faces cleaner
4. **Part logic**, Separate meshes where materials or LODs differ
5. **Pivot correctness**, Floor contact, grip, hinge, or socket as needed

## Workflow

```
Reference → Scale blockout → Primary volumes → Secondary forms
  → Edge bevels → Wear/damage → UVs → Materials → Optimize → Export
```

## Prop Tiers

| Tier | Tris, guide | Detail | Use |
|------|--------------|--------|-----|
| Hero | 2k-8k | Full bevels, unique wear | Interactables, close-ups |
| Standard | 500 to 2k | Clean forms, shared mats | Midground |
| Background | 100 to 500 | Block forms, atlas mats | Far / dense dressing |

## Kitbash Rules

- Name parts `SM_KB_[Category]_[Part]`
- Keep origins at logical attach points
- Prefer modular dimensions, 0.05 / 0.1 / 0.25m grid
- Collection: `COL_Kitbash_[Set]`

## Material Guidance

- Limit unique materials; atlas where possible
- Separate glass / emissive / opaque when needed for engine
- Wear via roughness/AO, not only albedo dirt

## Handoff

- UVs → `uv-workflow`
- Look → `materials` / `lookdev`
- Placement → `set-dressing`
- Ship → [asset-optimization](../asset-optimization/guide.md) → [export-pipeline](../export-pipeline/guide.md) or engine export guide

## Constraints

### MUST DO
- Set real-world scale before detailing
- Place pivot intentionally
- Match prop tier to camera distance

### MUST NOT DO
- Over-greeble everyday objects
- Use sci-fi panel language on mundane props
- Skip collision planning for interactables

## Reference Guide

| Topic | Reference | Load When |
|-------|-----------|----------|
| Prop Tiers | [Prop Tiers & Budgets](prop-tiers.md) | When needed |
| Kitbash Library | [Kitbash Library Spec](kitbash-library.md) | When needed |
| Everyday Prop Checklist | [Everyday Prop Checklist](everyday-prop-checklist.md) | When needed |

## Related guides

[blender-modeler](../blender-modeler/guide.md), [hard-surface](../hard-surface/guide.md), [materials](../materials/guide.md), [uv-workflow](../uv-workflow/guide.md), [asset-optimization](../asset-optimization/guide.md), [set-dressing](../set-dressing/guide.md)

Search terms: `prop`, `props`, `furniture`, `chair`, `table`, `bottle`, `tool`, `kitbash`, `household`, `everyday object`, `hero prop`, `set prop`.
