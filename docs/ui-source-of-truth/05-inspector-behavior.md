# 05 Inspector Behavior

## Scope

This spec covers the right-side inspector for selected nodes, assembly repair, field editing, and import/export controls exposed from the inspector.

Primary sources:

- `src/components/Inspector.tsx`
- `src/components/Viewport.tsx` for model types
- `src/App.tsx` for transform/update callbacks

## Empty State

When no node is selected or no model is loaded, Inspector should show the corresponding empty state rather than editing stale data.

## Assembly Inspector

Inspector recognizes special group selections for weapon, hardpoint, capture, repair, and salvage assemblies.

For assemblies, Inspector shows completion state, missing component rows, and a repair action when required joints are missing. Repair recreates missing joints with default offsets and parent relationships from current code.

Assembly rename behavior must preserve related joint references and avoid duplicate names.

Weapon assemblies also expose their vanilla `${base}Slave`, `${base}Slave1`, ... barrel chains: the inspector lists them, can add a cloned slave chain (turret chains mirror the primary muzzle on X), and can remove one. Renaming/deleting/hiding the main assembly cascades to its slaves.

## Joint And Marker Editing

Joint and marker editing updates transform-related fields through the model update callbacks. Transform edits should remain synchronized with viewport gizmo behavior.

Marker edits update marker position/rotation data and parent association according to current Inspector code.

## Coordinate Space Toggle

The Inspector shares one app-level toggle with the viewport that switches transform fields between **Local** (parent-relative) and **Global** (world-space) coordinates.

- Applies to every position/rotation editor backed by a node transform: joint and engine-nozzle, marker, NavLight backing joint, dockpoint, weapon assembly joint, and point-group assembly joint. Animation keyframes are excluded: they store deltas relative to the joint rest pose and are always shown in animation/local space.
- Local mode shows the node's stored parent-relative transform.
- Global mode displays the composed world transform and converts edits back to the node's local transform before calling the existing update callbacks. The HOD model keeps storing local transforms in both modes.
- The toggle state is owned by `App.tsx`. Both `Viewport.tsx` and the Inspector panel header render Local/Global buttons that read and write that shared state; neither component owns an independent toggle.
- The keyframe editor displays a note that its values are animation deltas and are unaffected by the toggle.
- Viewport gizmo behavior for the same toggle is specified in `06-viewport-interactions.md`.

## NavLight Editing

NavLight editor fields include size, phase, frequency, style, distance, color, and enabled/toggle fields currently implemented in `Inspector.tsx`.

NavLight UI edits must update navlight data and any associated joint data through `onModelChange` or the relevant callback path.

## Dockpath And Dockpoint Editing

Dockpath/dockpoint inspector supports editing dockpoint position and properties such as tolerance and max speed according to current code.

Dockpoint selection names are derived from dockpath name and point index.

## Collision Editing

Collision inspector supports editing center/radius/extents and selecting one or more visual meshes from a checklist (with `Select All` / `Clear` helpers) to generate a combined collision surface (a tight, welded and simplified copy of the selected meshes in Root space, ~50–360 triangles, no inflation; convex hull only as fallback) or calculate combined box bounds covering all included meshes. When a visual mesh is parented to a joint below `Root`, its vertices are transformed into `Root` space before combining so multi-mesh ships receive a single coherent collision hull.

Collision mesh parent access may be optional in imported/malformed data; UI code should preserve null-safe handling.

Collision creation/removal controls belong to the COL/collision flow, not engine glow, engine nozzle, engine shape, or generic joint inspectors.

## Engine Shape Inspector
`EngineShapeInspector.tsx`. An engine shape is a list of cross-section points, not a mesh (no OBJ import/export, no material assignment). Shows the nozzle chosen by the name's last digit (`EngineShape1` -> `EngineNozzle1`), the parent joint (with a one-click "Set parent" fix), trail size stats (point count, min dimension = the only value the engine uses, largest distance, ribbon half width = simulated `diameter × minDimension`), validation messages (`validateEngineShape`: name without digit 1-9, missing `EngineNozzle<n>` joint, parent mismatch, duplicate target, no points, closest point on the axis, z unused, only used when the `.ship` calls `setEngineTrail`), an editable point table (x, y, z; add/remove; clicking a row index or focusing a row selects that point in the viewport, highlighted in the table; every number box in this inspector also changes with the mouse wheel: wheel = one step, Shift = x10, Alt = x0.1), tools (regular polygon generator, scale to a target min dimension, copy points to all other shapes) and the Trail Simulation panel (enable, speed, straight/weave, `linger/diameter/bulge/uscroll/ufactor`, presets "Typical small craft" and "Engine defaults"). The Add Engine Shape action on an engine nozzle creates `EngineShape<digit>` (digit of the nozzle, else the first free 1-9) with a 4-point square of radius 1. Saving writes the first mesh part's vertices as the ETSH point list.

## Mesh Editing And OBJ Flow

Mesh inspector supports editing mesh name, LOD, parent, and materials according to current code. OBJ import/export controls are exposed from Inspector and route through app/Tauri callbacks.

Mesh OBJ import preserves `usemtl` groups as mesh parts. Each `usemtl` name reuses an existing HOD material with the same name (case-insensitive) or creates a placeholder material using the selected LOD's current shader. The mesh inspector also exposes **Import MTL Materials**: `newmtl` names are matched to HOD materials (created if absent), and the `map_Kd` path is matched by filename to textures already loaded in the model, ignoring folders, extensions, known texture-type suffixes, and compression suffixes. MTL import never reads image files from disk and must not overwrite an existing texture assignment when no matching loaded texture exists.

## Engine Nodes

Inspector contains editors for engine burn/glow/shape data. Agents must verify exact fields in `Inspector.tsx` before adding or documenting new engine-specific controls.

Engine Glow LOD rows may expose per-LOD visibility toggles that write through the shared `visibleMeshes` state using `engine_glow:<glow name>` keys, matching Viewport rendering. Mesh and Engine Glow LOD visibility is mutually exclusive per base node: enabling one LOD hides sibling LODs for the same node.

## Materials And Textures

Material and texture editing lives in Inspector and the Hierarchy tree's Materials tab. Do not duplicate material state outside model updates. 
The Hierarchy tree's Materials tab provides a comprehensive list of all loaded materials and textures.
Texture items in this list have a right-click context menu that can toggle the `legacy_storage_y_flipped` property, which directly controls the WebGL `flipY` parameter in the Viewport for accurate in-game orientation previews.

Material inspector action **Generate _TEAM from diffuse/glow alpha**: shown only for `ship`-shader materials whose slot 0 ($diffuse) is bound and slot 2 ($team) is empty. It calls the Tauri command `generate_team_textures` (the whole model round-trips through Rust behind the usual `setIsLoading` + 50 ms `setTimeout` trap), which runs `HODModel::generate_team_textures_from_alpha` (R = diffuse alpha, G = glow alpha, B = 0, A = paint amount so plain hull is transparent) for every eligible `ship` material in the model, adds `<diffuse group>_TEAM` textures (named from the diffuse texture so the Textures list groups them with DIFF/GLOW), binds them to the $team slot and sets `textures_modified`. An alert lists generated textures and skipped materials. Nothing changes when no material qualifies.

Material shader discovery must scan both `.prog` files and HOD alias manifests (`hod_alias.manifest`, `mod_alias.manifest`) in the configured shader directories. HOD shader names are aliases, not necessarily program filenames (for example `matteScissor` maps to `sob_matte_s`). The Inspector shader selector must also include every shader name already assigned to a loaded material, preserving its original casing, so existing HOD materials remain selectable even when the configured directory does not expose that exact alias. Texture-slot lookup remains case-insensitive.

Material inspector **Texture Group** picker: slots are filled by role suffix (`_DIFF`, `_GLOW`, `_TEAM`, `_NORM`...). Choosing "(None)" clears all slots. A group with no role-suffixed textures (classic names such as `insig1`, `Bomber05-01-Glow`) never wipes the material: a group of exactly one texture is bound to the first (diffuse) slot and the other slots keep their current values; a larger group shows an alert and leaves the material unchanged.
