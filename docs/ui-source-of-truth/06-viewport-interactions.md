# 06 Viewport Interactions

## Scope

This spec covers 3D viewport rendering, controls, selection coupling, transform gizmo behavior, overlays, and animation display.

Primary sources:

- `src/components/Viewport.tsx`
- `src/App.tsx`
- `src/components/AnimationDock.tsx` when animation state affects viewport behavior

## Controls

Viewport uses orbit controls for camera navigation and transform controls for selected editable nodes.

Transform mode supports translate and rotate modes as exposed by current UI buttons/state. Transform changes must flow back to `App.tsx` through callbacks.

Root joint transform editing is excluded where current code prevents it.

## Coordinate Space Toggle

A single app-level toggle switches the viewport transform gizmo between **Global** (world-aligned) and **Local** (node-aligned) axes, for both translate and rotate modes.

- Global mode calls `TransformControls.setSpace("world")`; Local mode calls `setSpace("local")`.
- The toggle is shared with the Inspector position/rotation fields (see `05-inspector-behavior.md`), so both surfaces always show the same coordinate space. Both the viewport toolbar and the Inspector header expose Local/Global buttons bound to the same `App.tsx` state.
- Transform commits continue to convert the gizmo result back into the node's parent-relative local transform before calling `onNodeTransform`; changing the display space must not change the stored HOD data format.
- The toggle state is owned by `App.tsx`, not by `Viewport.tsx` or `Inspector.tsx` independently.
- Animation keyframe values are excluded from the Inspector coordinate toggle: they store deltas relative to the joint rest pose and are always shown in animation space. The viewport gizmo space still applies when dragging a keyframe, but commits store the resulting keyframe delta unchanged.

## Joint Click Selection

Left-click (press/release within 4 px) on the canvas selects the visible joint whose sphere is nearest the cursor in screen space, within 14 px, as `{type: "joint", name}`. Left button is unused by orbit (right/middle). Clicking empty space does not change selection; a pick is suppressed while a gizmo handle is hovered or dragged. Hidden joints (eye toggle) are not pickable. Source: `Viewport.tsx` `onPickDown`/`onPickUp`.

## Nav Light Preview

Source: `Viewport.tsx` (nav light build block + render-loop block). Based on the executable reading in the `hwrm-modern` repo (`docs/evidence/effects.md` §19, `renderNavLights` 0x0058A4BB).

- Each NAVL is a Group (`navlight:<name>`, so selection/gizmo/animation code is unchanged) holding two camera-facing additive quads: the light's colour quad with edge = `size` world units (modelScale 0), and a white core quad of edge `level * 0.5`. Quads never go below ~7 px on screen (the game's ~5 px corner minimum).
- Blink: `t = (clock + phase) * frequency`, `frac = t - floor(t)`; level 1 for `frac < 0.1`, then `1 - frac/0.25` until 0.25, else 0 (retail `.navs` styles; the style name is not read). `frequency 0` = constant on. One random clock seed per viewport.
- `sprite_visible = false` lights draw no sprite. Editor aid: dark/invisible lights remain as a faint 12% ghost quad so the node can be found and selected. Depth test is off (lights show through the hull) unlike the game.
- The wireframe sphere of radius `distance` is kept as the point-light radius indicator and is drawn **only while that nav light is selected** (hierarchy or viewport); it is hidden otherwise (in game `distance` only drives the point light, not sprite visibility). Visibility is toggled in the selection effect in `Viewport.tsx` (spheres carry `userData.navRange`), not by a scene rebuild.
- Not matched: the retail `navlight.tga` texture (a soft radial gradient stands in), team-dependent draw predicate, `highEndOnly`, thrust-linked styles.

## Selection Coupling

Viewport behavior follows `selectedNode` from app state. Selecting a tree row or viewport target should keep Inspector and Viewport synchronized.

The gizmo attaches only when the selected node type is supported by current `Viewport.tsx` logic.

## Rendered Helpers

Viewport renders model meshes and helper visuals for supported data collections, including:

- Joints and bones.
- Markers.
- Nav lights.
- Dockpaths.
- Engine burns.
- Engine glows (previewed like retail at full thrust: faint additive shell, `srcAlpha/one` blending with depth test, fading out over 30 mesh-z units from the nozzle and brightest where facing the camera; outer shell plus an inner one at z scale 0.8^1.5; colour/strength are fixed editor defaults because retail takes them from the `.ship` `setEngineGlow` call). Glow/shape groups ignore joint "scale" (HIER bounds).
- Engine shapes (ETSH points). Drawn as the point outline (violet loop), amber point markers and a cyan circle of radius `minDimension` (smallest sqrt(x²+y²)), in the nozzle joint's frame; NOT as a triangle mesh. With an engine shape selected, its points are pickable (left click within 14 px of a point; points of unselected shapes are not pickable) and the selected point (white ring) gets a translate-only gizmo; the outline, markers and circle update live while dragging and the point is committed on release (one undo step, `onShapePointChange` in `App.tsx`). Handles live in `engine_shape_handles.ts` (`shapepoint:<i>` Object3Ds under the shape group). Retail only keeps `minDimension` to size the small-craft engine trail ribbon (`diameter × minDimension`).
- Engine Trail Simulation (layer toggle in the Layers panel and in the engine shape inspector; viewer-only, nothing saved): `engine_trail.ts::EngineTrailSim` flies the ship forward (+Z, straight or weaving) and draws a camera-facing ribbon per engine shape, anchored at the joint `EngineNozzle<digit>` named by the shape's last character (falls back to the shape's parent joint). Frame logic is a port of retail `EngineTrail::Update/expireFrames` and the ribbon builder; `linger/bulge/uscroll/ufactor/diameter` are editor inputs (they live in the `.ship` `setEngineTrail` call, not the HOD); palette and ribbon texture are approximations; animated nozzles are drawn at their rest position; the simulation restarts whenever the scene is rebuilt.
- Collision hulls.
- Target boxes.

Visibility layer toggles and `visibleMeshes` should hide/show matching helpers consistently with hierarchy eye toggles.

## Geometry Safety

Viewport sanitizes invalid or extreme vertex values before use. Non-finite or outlier coordinates should not break camera framing or rendering.

## Texture Rendering

Viewport-created material textures should use sRGB color space, repeat wrapping, linear filtering, and the renderer's maximum available anisotropy so full-resolution texture previews stay crisp and visibly match imported texture files.

## Render Modes And Overlays

Render mode, helper layers, and viewport overlays are controlled by app state and passed into Viewport. Agents should not introduce independent duplicate toggles inside Viewport when the behavior is global.

Navlight markers are expected to remain visible when collision hull helpers are enabled. Collision helpers should render as lower-order transparent overlays that do not write depth, while navlight marker/range helpers should render above them without depth testing or depth writes.

## Animation Display

Loaded animations can influence joint transforms and attached mesh deltas for playback/preview. Animation editing and compilation are owned by `AnimationDock.tsx`; viewport should consume app animation state rather than own animation CRUD.

## Team colour preview (Textured+Team / Shaded+Team)
The `_TEAM` map's R channel masks the base colour and G the stripe colour (0 = team colour). Painted pixels are not replaced by a flat colour: the team colour modulates the diffuse with the HW2 Classic `ship.fp` tint `(tex - 0.5) + (tex + 0.5) * team` (clamped), evaluated in gamma (sRGB) space like the original fixed-function shader (the viewport shades in linear space, where the 0.5 pivot is far too dark and paint areas go black), so the diffuse detail stays visible under the paint. For a mid-grey diffuse texel this equals the flat team colour. The retail HWRM `d_lo`/`d_hi` composition is not reproduced. Implemented in `Viewport.tsx` (`onBeforeCompile` of the team material).

## Viewport lighting (Shaded / Shaded+Team)
Fixed world-space rig in `Viewport.tsx`: a hemisphere light (sky `#9fb4d4` / ground `#2a2f3a`, 0.9) as ambient, a white sun at (150, 80, 100) with intensity 2.8, a cool fill at (-150, 40, -100) with intensity 1.0 (above the horizon so surfaces sloping away from the sun are still lit) and a faint warm bottom bounce (0.5). Intensities are in three.js >= r155 physical units (direct and ambient light contribute `albedo * I * cos / PI`), so they are roughly PI times a legacy-unit rig. Textured / Textured+Team modes are unlit.

## Badge tool
Toggle: button "Badge tool" in the Viewport Layers panel (section "Tools"); disabled when no material uses the `ship` shader. State (`badgeToolActive`, the frozen `badgePlacement`) lives in `App.tsx`; `Viewport` gets `badgeTool={{ active, frozen, onPlace }}`; helpers in `src/badge_tool.ts`; confirm dialog `src/components/BadgeDialog.tsx`. Design and rationale: `docs/hod2-reverse-engineering/badge-tool-design-spec.md`.
* While active, the transform gizmo and the joint click-pick are disabled; left click is the tool's. Orbit (right/middle button) still works. Ctrl+wheel stays camera zoom; plain and Shift wheel are captured (capture-phase listener on the canvas parent, so OrbitControls never sees them).
* Hover raycasts the visible hull meshes (`userData.meshIndex` / `partIndex` on each part mesh map a hit back to `model.meshes[i].parts[j]`); back faces are skipped. A `DecalGeometry` footprint (cyan = valid, red = invalid, with an arrow on the "up" edge and a tick at the UV1 origin) is projected onto the triangles the Rust cut would take (`footprintSubset`: within ~80 degrees of the hit normal, near the footprint plane, connected to the hit triangle). Invalid (red, click does nothing): host material not `ship`, or already a `badge`.
* The HUD also shows a live **emblem brightness** estimate (green >= 60%, amber below with a hint): the host material's diffuse (slot 0) is decoded once into a small luminance image (`DiffuseLumaCache`, <= 512 px, honours the texture's manual `legacy_storage_y_flipped` toggle) and sampled on a 9 x 9 grid over the footprint through the UV0 mapping of the hit triangle (`estimateEmblem`; exact on a flat panel, approximate across folds). It is advisory only and never blocks placement; the same number appears in the confirm dialog, and the Rust core re-measures the real patch after applying (warning below 60%). Meaning: the game scales the player emblem by the hull diffuse luminance under the patch (see the badge guide, requirement 7), so hover for a light panel.
* Wheel rotates the footprint about the normal (5 degrees per notch, Alt = 1 degree); Shift+wheel scales (x1.08 per notch, clamped to 0.4%..50% of the hull extent; default 4%). At rotation 0 "up" is the ship's +Y projected onto the surface (-Z on near-horizontal surfaces). A HUD at the bottom shows hints, host `mesh (LOD) / material`, size and angle or the invalid reason.
* Click (left, moved less than 4 px) freezes the footprint and opens the confirm dialog: material name (default `Badge<n>_MAT`), "Cut the hole" (default on), "Add to every LOD" (default on). Cancel/Esc returns to placement with the footprint kept; Esc with no dialog leaves the tool. Add badge calls the Tauri command `add_badge` (loading overlay + 50 ms yield like other heavy commands), commits ONE model change (one undo step), selects the new material, exits the tool, and shows an alert only when the core reports warnings. Errors keep the footprint and show an alert.
* Not implemented: mirror to the other side, `_TEAM` paint check, a pre-apply dry run summary (the result is reported after applying; undo reverts it).

