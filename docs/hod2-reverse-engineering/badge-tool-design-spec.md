# Badge tool: design spec

**Status: PHASE 1 (Rust core `add_badge`, `parser/src/badge.rs`) and PHASE 2 (viewport tool, confirm dialog, Tauri command `add_badge`) IMPLEMENTED 2026-12-19; mirror, the `_TEAM` paint check and in-game verification are NOT done (see section 13 and 'Implementation notes' at the end). User-facing behaviour is described in `ui-source-of-truth/06-viewport-interactions.md` (Badge tool). The rest of this page is design for features that do not exist yet, not a description of current behaviour,
so it is deliberately *not* in `docs/ui-source-of-truth/` (that folder must only describe what the code does today).
When the tool is built, move the user-facing part into `ui-source-of-truth/` and keep this page as the rationale.

Background and retail facts: [`badge-authoring-guide.md`](badge-authoring-guide.md). Knowledge base section 7.

## 1. Goal

Let a user add a player badge to a HOD without leaving the editor: point at the hull where the emblem should go, orient and
size it, click, confirm. The result must be structurally identical to what retail HODs contain, so the game (and
`hwrm-modern`) treat it as a normal badge.

### Non-goals

* Authoring or embedding emblem artwork (there is no `$badge` param; the emblem comes from the player profile at run time).
* Editing/moving an existing badge (see 10, "Later").
* Painting the `_TEAM` texture (the tool only checks it, see 8).
* Free-form badge shapes. The footprint is a square (emblems are square images), scaled uniformly.

## 2. What the design rests on (retail facts)

All from the guide; verified items marked V, inferred items I.

1. V: the badge is its own mesh part with its own material, shader `badge`, bound to the **hull's four textures**.
2. V: UV0 = the hull texture under the patch, UV1 = 0..1 across the patch; vertex mask includes `0x10`; BMSH v1401 (`0x579`).
3. V: the patch **replaces** the hull surface. The hull has a hole exactly where the badge is; hole edge and badge edge coincide
   with no gap (Blender, retail `hgn_battlecruiser`; triangle survey on 5 ships).
4. V: the patch may have more than 4 vertices (battlecruiser: 5 vertices / 3 triangles).
5. V: retail repeats the badge in every LOD the ship has.
6. I: `_TEAM` must mark the area under the badge as paint, otherwise the emblem is not visible (`ship.frag`: `isPaint *= 1 - badge.a`).

## 3. UX

### 3.1 Entering the tool
* A **Badge tool** toggle (toolbar or Layers/viewport panel; exact location is a UI decision). Exclusive with other viewport
  interactions (engine shape point dragging, gizmos). `Esc` or toggling again exits.
* Available only when a model with at least one `ship`-shader material is loaded. Works in any shaded/textured render mode; in
  wireframe/untextured it still works but the preview is harder to read.
* Only LOD0 meshes are hit-tested (they are the visible ones by default; other LODs are handled by the same footprint, see 6.5).

### 3.2 Hover / placement
* The cursor raycasts the visible LOD0 hull meshes. The first hit gives the **hit triangle**, point, surface normal and the **host
  part** (and so the host material).
* A **footprint preview** follows the cursor: a square outline projected onto the hull along the hit normal, drawn as a decal
  (three.js `DecalGeometry` clips the target mesh to an oriented box; the same idea as the final cut), with an **arrow/notch on
  one edge marking the emblem's "up"** (+v of UV1) so the orientation is unambiguous.
* **Scroll** rotates the footprint about the normal (steps of 5 degrees; `Alt` = 1 degree).
* **Shift+scroll** scales the square (uniform, multiplicative steps, clamped to a minimum of a few model units and a maximum
  relative to the host bounding box so a mis-scroll cannot swallow the hull).
* While the tool is active and the cursor is over the viewport the wheel is captured (no camera zoom). Orbit/pan with the mouse
  buttons still work; zoom stays available through `Ctrl+scroll` (or a visible hint, to be decided in implementation).
* The preview turns red with a one-line reason when placement is not valid (see 5).

### 3.3 Confirm
* **Click** freezes the footprint and opens a confirm dialog (not an alert; same loading-overlay pattern as other heavy
  commands, see handbook section 6):
  * Host: `<mesh> / <material>` (read only, from the hit part).
  * Badge name: default `Badge<n>_MAT` for the new material (n = first free index).
  * [x] Cut the hole in the hull (default on; off = overlay, see 6.6)
  * [x] Add to every LOD (default on)
  * [ ] Mirror to the other side (X = 0 plane; default off, see 7)
  * Result summary before applying: number of hull triangles clipped / moved, LODs affected, warnings.
* **Proceed** applies; **Cancel** returns to placement with the footprint kept.
* The whole operation is one `onModelChange` commit, i.e. **one undo step** (App.tsx history, coalescing not needed).
* After applying: the tool exits, the new badge material is selected in the hierarchy, and a status message reports what was done.

## 4. Footprint definition

In **ship space** (the HOD's world frame, joints applied; the same frame the viewport uses):

```
center : [f32; 3]   point on the hull (hit point)
normal : [f32; 3]   unit surface normal at the hit (tangent plane normal)
up     : [f32; 3]   unit vector in the tangent plane = emblem +v direction (after rotation)
size   : f32        side length of the square, model units
```

`right = up x normal` (right-handed; sign fixed by the UV1 convention in 6.4). Footprint points are expressed per mesh in the
mesh's local space by inverting the mesh's joint transform before clipping.

## 5. Validation (preview colour + confirm warnings)

| Check | Result |
| --- | --- |
| Hit part's material shader is not `ship` | Invalid (other shaders were not verified against the classic/retail badge setup; relax later) |
| Footprint centre not on a front-facing hull triangle | Invalid |
| Fewer than N triangles intersect the prism (N small, e.g. 1) | Invalid |
| Selected triangles' normals deviate from the hit normal by more than a threshold (default 45 degrees) | Warning "wraps a corner, UV1 will distort" |
| Footprint overlaps parts of a **different** material (e.g. a bay) | Warning; only the host material is clipped |
| Footprint overlaps an existing `badge` part | Invalid (no overlapping badges) |
| Material name collision | Auto-suffix |

## 6. Data transformation (Rust, `parser`)

New method on `HODModel` (suggested home: new `parser/src/badge.rs`, re-exported through `hod.rs`):

```rust
pub struct BadgeSpec {
    pub center: [f32; 3], pub normal: [f32; 3], pub up: [f32; 3], pub size: f32,
    pub host_mesh: usize,          // index into model.meshes of the LOD0 hit mesh
    pub host_material: usize,      // material index of the hit part
    pub material_name: String,
    pub cut_hole: bool, pub all_lods: bool, pub mirror_x: bool,
}
pub struct BadgeReport {
    pub material_index: usize,
    pub per_lod: Vec<(i32 /*lod*/, usize /*hull tris clipped*/, usize /*patch tris*/)>,
    pub warnings: Vec<String>,
}
impl HODModel { pub fn add_badge(&mut self, spec: &BadgeSpec) -> Result<BadgeReport, String>; }
```

Tauri command `add_badge(model, spec) -> { model, report }` (same shape as `generate_team_textures`), TS side in the viewport tool.

### 6.1 Selection of the triangles to clip
For each target mesh (LOD0 host; other LODs see 6.5): consider only parts using the host material. Seed = the hit triangle; grow by
adjacency (shared positions) over triangles that (a) intersect the footprint prism (4 side planes, infinite along the normal
within a depth limit of `size`), (b) have a normal within the deviation limit of the hit normal. Triangles on the far side of a
thin hull are excluded by the connectivity + depth limit.

### 6.2 Clipping
Each selected triangle is clipped against the four side planes (Sutherland-Hodgman). The **inside polygon** becomes the badge
patch (fan-triangulated); the **outside polygons** stay in the hull (also fan-triangulated). Cut points are computed from the
original edge endpoint *positions* with a deterministic formula (smaller-index endpoint first) so the two triangles sharing a cut
edge produce bit-identical points: no cracks along the seam. Triangles entirely inside move to the patch unchanged; triangles
entirely outside are untouched. This reduces to retail's "faces moved into their own part" when the footprint follows hull edges.

All vertex attributes are linearly interpolated at cut points: position, normal (renormalised), UV0, colour, skinning data
(copied from the nearest original vertex). Tangent/binormal are not interpolated; the compiler regenerates them on save
(`should_gen_tangents`).

### 6.3 New part
A new `HODMeshPart` in the same `HODMesh` (same LOD) with `material_index` = the new badge material and `vertex_mask` = host mask | `0x10`.
Vertices are de-duplicated by (position, UV0, UV1). `u16` index limit is not a concern (patch is small).

### 6.4 UV1
For every patch vertex `p`: `x = (p - center) . right`, `y = (p - center) . up`; `UV1 = (x/size + 0.5, y/size + 0.5)`, clamped to 0..1
(cut points land exactly on the border, so clamping only removes float noise).
**Orientation convention is an open question (O1).** The retail battlecruiser patch observed: `u` increases toward the stern
(-z) and `v` increases toward the ship centreline. The tool defaults `up` to the direction that reproduces that mapping on a
side patch, and the first in-game test fixes the default. The user can always correct it with scroll rotation.

### 6.5 LODs
`all_lods`: for each other mesh of the same node (`name`/`parent_name` pair) with a different `lod`, apply 6.1-6.4 with the same
ship-space footprint (hull is coarser, the patch is coarser; that is what retail does). A LOD where no host triangles intersect
the prism is skipped and reported. LOD0 failing aborts the operation; other LODs failing only warn.

### 6.6 Hole vs overlay
`cut_hole = false` leaves the hull intact and adds a coplanar patch copy on top. Retail never does this and it may z-fight in game
(unverified), so the dialog marks it "not recommended".

### 6.7 Material
`HODMaterial { name, shader_name: "badge", texture_maps: host.texture_maps.clone(), params: host.params.clone(), .. }` (same as
`convert_classic_badges`). If the host has no `$team`, the dialog tells the user to run "Generate _TEAM" first (or auto-runs it
for `ship` materials with alpha masks).

## 7. Mirror (optional, default off)
Mirror the footprint across X = 0 (`center.x`, `up.x`, `normal.x` negated), run the same operation on the mirrored side, and flip
`up` handedness so the emblem reads correctly instead of mirrored (the mirrored patch has reversed winding relative to its UVs; the
UV1 handedness is recomputed from the mirrored `right`/`up`, not copied). Only offered when the host mesh is roughly X-symmetric
(bounding box centre |x| below a small fraction of the half-width).

## 8. Emblem brightness check (advisory) - IMPLEMENTED 2026-12-19, replaces the planned `_TEAM` paint check
The original plan (warn when `_TEAM` does not mark paint under the patch) rested on a wrong reading of `sob_ship.frag`: the badge
mix is not masked by `$team`. The real dependency, found when the first in-game test showed a black emblem, is the **luminance of
the host DIFF texture under the patch** (see the guide, requirement 7). `HODModel::badge_emblem_brightness` samples the diffuse at
the patch's UV0 (row = 1 - v, nearest, area weighted) and computes the brightness a pure white emblem gets from the shader formula;
`add_badge` puts it in `BadgeReport.emblem` and warns when it is below 0.6 (retail measures 0.44-0.96 per ship). The tool never edits
the texture. Possible later improvement: show the number in the confirm dialog before applying (needs a dry run).

## 9. Viewport implementation notes
* **There is no Raycaster in `Viewport.tsx` today** (picking elsewhere is screen-space distance tests). The tool adds one, limited
  to LOD0 meshes with `visible = true`, and needs a stable mapping from `THREE.Mesh` back to model data: add
  `userData.meshIndex` / `userData.partIndex` next to the existing `visKey` / `parentJointName` where meshes are created
  (`Viewport.tsx`, around the `threeMesh.userData.visKey = ...` assignment), and `faceIndex -> triangle` through the part's
  index buffer (indices are `Uint32` in the three.js geometry but come from `part.indices`, same order).
* Hit triangle -> host part -> host material gives the data for `BadgeSpec`.
* Preview: `DecalGeometry` (in `three/examples/jsm/geometries/DecalGeometry.js`, present in the installed three 0.184) with a
  small texture that draws the outline and the "up" arrow; `depthTest` on, `polygonOffset` to avoid z-fighting with the hull.
* Wheel capture: attach a non-passive `wheel` listener on the renderer element while the tool is active; `preventDefault()` so
  OrbitControls does not zoom.
* Joint transforms: hull meshes may be parented to joints; compute the ship-space hit point with the mesh's world matrix and send
  ship-space footprint values; Rust inverts per mesh.

## 10. Later (not in the first version)
* Move/resize/remove an existing badge (remove = merge the patch back into the host part, deleting the badge material if unused).
* Snap the footprint boundary to nearby hull edges/panel lines.
* Non-square footprints for custom badge layouts, if a use case appears.
* Optional automatic `_TEAM` paint under the badge.

## 11. Test plan
**Unit (Rust):**
1. Planar grid hull, axis-aligned footprint on grid lines: no clipping, triangles move, hull area + patch area = original area.
2. Planar grid, rotated footprint: clipped; total area preserved within 1e-4; every interior edge appears in exactly two
   triangles across hull + patch combined (watertight, no cracks).
3. UV1: corners map to (0,0), (1,0), (1,1), (0,1) for rotation 0 and rotate by quarter turns; interpolated UV0 equals the planar hull UV.
4. Hull with a bend (two planes at 60 degrees): the corner-wrap warning fires; footprint entirely on one plane has none.
5. Far-side exclusion: thin box hull, footprint on the top face does not touch the bottom face.
6. All-LOD copy: LOD1/LOD2 get the patch; a LOD without geometry under the footprint is skipped and reported.
7. Material: badge material copies the host's maps/params; name collision gets a suffix; saving + reloading keeps `$diffuse/$glow/$team/$normal`, mask `0x10`, UV1.
8. Mirror: mirrored patch has UV1 spanning 0..1 and the same orientation sense as the original when viewed from outside.

**Real data (no retail data in the repo; run locally):** run the tool on a retail hull (e.g. `hgn_scout`, `hgn_carrier`; a ship that
already has a badge is fine, place the new one elsewhere), save, reload, and compare the new badge's structure with the retail one: part
count, vertex mask, BMSH version, material bindings. `verify_lossless` must remain unchanged (the tool is edit-time only).

**Manual (user), recorded in `docs/manual-test-log.md`:** hover preview follows the hull and the "up" arrow is readable; scroll /
shift+scroll behave as specified; confirm creates the badge; undo removes it in one step; saved HOD loads in HWRM with the emblem
visible, right way up, no gap or crack at the seam; every LOD shows it.

## 12. Open questions / risks
* **O1 emblem orientation convention** (6.4): which image axis is "up" for the player's emblem TGA as the engine samples UV1. Needs one in-game test.
* **O2** whether retail requires the badge part to follow its host part in the part list (all retail examples put it after the hull); keep that order.
* **O3** z-fighting for `cut_hole = false` (unverified, see 6.6).
* **O4** hairline cracks where a hard edge inside the footprint separates two triangles that were excluded from the selection by the normal limit; mitigated by selecting by connectivity, to be checked on real hulls with sharp panel edges.
* **O5** `_TEAM` paint requirement (guide item 7) is inferred, not proven.
* **R1** The wheel override conflicts with camera zoom; the interaction needs a visible hint and an escape hatch (`Esc`).

## 13. Implementation phases
1. **P1 core:** `add_badge` for LOD0, hole cut, UV1, material, tests 1-5 and 7. No UI (callable from a test bin).
2. **P2 viewport tool:** raycast + preview + wheel/shift+wheel, confirm dialog, Tauri command, one undo step.
3. **P3 extras:** all LODs (done in P1), mirror, ~~`_TEAM` paint check~~ (replaced by the emblem brightness check, done), remaining tests.
4. **P4 in-game verification** and fixing O1/O2; then move the UX description into `ui-source-of-truth/` and update the guide's support matrix.

## 14. Implementation notes (Phase 1, what the code actually does)

`HODModel::add_badge(&BadgeSpec) -> Result<BadgeReport, String>` in `parser/src/badge.rs` (re-exported from `hod.rs`). It works on a
clone and only replaces the model on success, so any error leaves the model untouched. Differences from / additions to sections 6.x:

* **Not implemented yet:** `mirror_x` (returns an error). (Tauri command and UI came with Phase 2; the `_TEAM` paint check was replaced by the emblem brightness check, section 8.)
* **Frame:** `normal` is normalised, `up` is orthogonalised against it, `right = up x normal`; the footprint is transformed into each
  mesh's local space through its parent joint chain (affine inverse of the row-vector matrices, identity when the joint is missing).
* **Selection:** host-material triangles whose face normal is within ~80 deg of the hit normal, whose nearest vertex is within `size`
  of the footprint plane, and whose clip against the square is non-empty; the seed is the candidate nearest to the hit point; the
  selection is the connected set (shared quantised positions). A warning is added when any selected triangle is more than 45 deg
  off the hit normal ("wraps a corner"). A badge whose footprint overlaps an existing `badge` part is refused.
* **Clipping is not plain Sutherland-Hodgman any more.** Plain S-H cuts at the infinite plane lines, which creates vertices on
  original edges that never touch the square; an unselected neighbour keeps the whole edge, leaving a T-junction. Real implementation:
  1. every cut point on an ORIGINAL triangle edge is recomputed from that edge's original endpoints (polygon vertices carry an
     edge mask), never from sub-edge endpoints, so neighbours get bit-identical positions;
  2. cut points are registered per original edge and every unselected host triangle sharing such an edge is split at the same points
     (`conform_triangle`);
  3. outside pieces get the vertices of the other pieces that lie on their edges inserted (a chord cut by an early plane is later
     subdivided), and every piece is triangulated by ear clipping that is forced to use collinear vertices (a fan would leave them as
     T-junctions or produce zero-area triangles).
* **UV1** = `(x/size + 0.5, y/size + 0.5)` clamped to 0..1; patch vertices are de-duplicated on (position, UV0); UV0/colour/normal are
  interpolated at cut points, tangents are left empty (the compiler regenerates them), skinning data is copied from the nearer vertex.
* **Patch part:** appended after the hull parts (O2 still open), `vertex_mask = host | 0x10`, material = clone of the host with
  shader `badge`, a unique name (`_2`, `_3`... on collision) and for other LODs `<name>_LOD<n>`. Other LODs use the host material
  when the LOD uses it, otherwise the `ship` material with the most vertices; a LOD without a hull under the footprint is skipped with a
  warning (the host LOD itself must succeed).
* **Hull vertices** that end up unused are compacted; more than 65535 vertices in a part is an error (indices are `u16`).

**Tests** (`badge::tests`, 7): axis-aligned footprint (area conserved), rotated footprint (area conserved + every edge shared by exactly
two triangles except the grid border: no cracks), UV1 corners and emblem rotation, material/mask/compiler keeps `0x10` + UV1, corner-wrap
warning and far-side sheet ignored, errors leave the model untouched (off hull, up || normal, non-ship host, overlapping badge), badge repeated
on a second LOD with one shared material.

**Real-ship smoke test** (throwaway probe, not committed): a 12-unit badge on a mid-hull triangle of `hgn_battlecruiser` and `hgn_destroyer`
(vanilla HWRM): total mesh surface area before/after identical to 4 decimals on every LOD; save with `generate_v2_from_model` and reload keeps
the new `badge` material and part with mask `0x601B` and UV1. On the battlecruiser LOD1/LOD2 were skipped ("no hull triangle ... under the
footprint": the simplified hull does not lie under the same footprint at that spot), on the destroyer all three LODs got a patch. The compiler
saves the patch as an un-indexed triangle list (9 vertices for 3 triangles, retail uses 5); functionally equivalent.
**Not verified in game:** emblem orientation (O1), part order (O2), z-fighting without the hole (O3).

### 14.1 Phase 2 notes (viewport tool)
* Code: `src/badge_tool.ts` (frame helpers, footprint texture, `footprintSubset`), `Viewport.tsx` (effect "Badge tool", HUD, `userData.meshIndex/partIndex`), `BadgeDialog.tsx`, `App.tsx` (state, button, `handleBadgeProceed`), `src-tauri/src/lib.rs` (`add_badge` command returning `{ model, report }`).
* **Deviation from section 3.3:** no "result summary before applying" (a dry run would ship the whole model over IPC twice); the report is shown after applying only when it has warnings, and undo reverts it.
* **Preview = cut.** `DecalGeometry` alone projects onto every triangle in its box (other hull layers, steep walls), which does not match what the core cuts. The preview therefore first reduces the mesh to the triangles the core would take (normal within ~80 degrees of the hit normal, a vertex within `size` of the footprint plane, connected to the hit triangle by shared positions) and projects the decal box `size x size x 2*size` onto those. Verified headlessly on `hgn_scout` (5 hit points x 3 rotations, node + three.js `Raycaster`/`DecalGeometry`, spec fed to the Rust core): decal area equals patch area to 2 decimals and the decal UV equals the patch UV1 at every decal vertex (error 0.0000) in all 12 placements that the core accepted, i.e. basis handedness, UV orientation and the rotation convention agree. Before the connectivity filter a second hull layer 1.9 units under the surface made the decal 1.4x larger than the cut.
* Placement frame sent to the core: `center` = ray hit, `normal` = world face normal (winding), `up` = ship +Y projected on the surface then rotated about the normal by the wheel angle. The core refuses a footprint that overlaps an existing badge; the preview only flags hits on `badge`/non-`ship` materials.
* **Live emblem brightness (added after the first in-game test):** `badge_tool.ts` `estimateEmblem` / `DiffuseLumaCache`, shown in the HUD and the dialog (`BadgePlacement.emblem`). Headless check against the Rust core (`hgn_scout`, 71 hit points x one rotation, JS estimator with a PIL-decoded 512 px luminance image vs `BadgeReport.emblem`): mean |difference| 0.032 in emblem brightness (max 0.29) over a 0.14-0.83 range, and the 0.6 warning decision differs in 2 of 71. This removes the need for a dry run for the brightness question.
* **Not verified:** the DOM interaction itself (wheel capture, click vs orbit-drag threshold, dialog flow, loading overlay) was only type-checked and built; there was no browser in the dev environment to drive it. See `docs/manual-test-log.md` 2026-12-19 entry.

