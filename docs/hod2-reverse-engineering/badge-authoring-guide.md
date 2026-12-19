# Badges: what a ship HOD needs, and what the editor supports

Permanent how-to for player badges (the emblem decal on a ship hull) in HWRM HODs.
Background facts live in `hod2_reverse_engineering_knowledge_base.md` section 7; this page
turns them into a checklist and records what HODEditorJS can and cannot do today.

**Provenance.** The retail structure below was read from `hgn_scout.hod` and
`hgn_destroyer.hod` and from the engine's loader/shader by the `hwrm-modern` session
(`src/FileIO/HodMesh.cpp`, `shaders/ship.frag`). HODEditorJS additionally checked
`hgn_battlecruiser.hod` (retail HWRM and HW2 Classic). Items marked **inferred** are not
proven; items under *Unverified* were not checked at all.

## What retail ships do

* **Geometry:** the badge is a tiny flat quad inside the ship's normal mesh.
  Scout: one `badge` group, 12 vertices / 4 triangles (probably one quad per side).
  Destroyer: two groups, `badge` and `badge2`, 6 vertices / 2 triangles each (probably one per side).
  Battlecruiser: one `Badge0_MAT` part, 9 unindexed vertices (3 triangles) over a 5-vertex quad.
* **LODs:** the quads are repeated in every LOD the ship has (scout LOD 0-1, destroyer LOD 0-2).
* **Vertex data:** mask `0x601B` = position, normal, UV0, UV1, tangent, binormal.
* **UVs:**
  * **UV1** spans 0..1 across the quad, so the emblem fills it (its orientation is the emblem's orientation).
  * **UV0** is a small patch of the *hull* texture under the quad (about 0.07 x 0.07 on scout/destroyer;
    about 0.06 x 0.12 on the battlecruiser, so it follows the quad's size on the hull, not a constant).
* **Material:** shader `badge`, bound to the **same four hull textures** (`$diffuse`, `$glow`, `$team`, `$normal`).
  Not separate badge art.
* **`.ship` file:** nothing. The destroyer's `.ship` has no badge reference.

## Requirements / steps for a new ship

1. **Pick the spot.** A flat quad on the hull, one per place you want an emblem.
2. **Own mesh part and material.** The quad needs its own material and sub-mesh: the shader is chosen per material,
   so it cannot share the hull's material.
3. **Material.** Shader name `badge`, texture bindings identical to the hull material
   (`$diffuse`, `$glow`, `$team`, `$normal`); reuse the hull's texture entries, do not add new textures.
4. **Two UV sets.**
   * UV0 = the hull texture region under the quad (supplies the underlying paint, lighting and glow).
   * UV1 = 0..1 across the quad (orientation sets which way the emblem points).
5. **Save format.** The vertex mask must include `0x10` (UV1) **and** the mesh must be BMSH version `0x579` (1401).
   The engine only reads UV1 from `0x579`; in a `0x578` (1400) mesh it sets `uv1 = uv0`
   (`hwrm-modern/src/FileIO/HodMesh.cpp:311`), so the emblem is wrong.
6. **Every LOD** that should show the badge (as retail does). *Inferred:* a missing LOD was not tested.
7. **A light area of the hull DIFF texture under the quad (confirmed in game 2026-12-19).** The emblem colour is NOT
   the player's badge image on its own: `sob_ship.frag` (`SOB_BADGE`) multiplies it by the luminance `L` of the hull
   diffuse at UV0 under the patch: `emblem = mix(clamp(3L - 0.5, 0, 1) * badgeRGB, 1, clamp(2L - 1, 0, 1))` with the
   default paint style (scale 3, offset 0.5). `L >= 0.5` gives the full player colour (a white emblem stays white, and
   bright texels push it toward white), `L ~ 0.2` gives about 10% (looks black), `L < 0.17` is pure black. A badge
   placed over dark hull texture shows a dark, correctly shaped and lit but black emblem. Retail plates measure about
   `L` 0.45 and 0.75-0.95 emblem brightness; paint a light panel under the patch's UV0 area. `add_badge` measures this
   and warns below 0.6. (The final `mix(paint, d_lo, badge.a)` is **not** masked by `$team`, so `_TEAM` does not decide
   where the emblem shows; the earlier "only where `$team` marks paint" note was wrong. `isPaint *= 1 - badge.a` only
   affects the specular/peak terms.)

   **The `$glow` texture under the patch matters too** (`sob_ship.frag` lines 452-500: `diffRGB = paint * (1 - glow.g) * (1 - spec)`,
   `glowRGB = paint * glow.g`, specular from `glow.b - glow.g`). Measured under 40 retail badge patches (HWRM hgn_/vgr_, LOD0,
   area-weighted at the patch UV0): glow G (self-lit mask) 0.00-0.02 (practically always 0), glow R (spec sharpness) 0.00-0.37,
   glow B (specular) 0.17-0.45 (typically 0.3), diffuse luminance 0.25-0.53 (typically 0.45). So a retail emblem is lit by the
   scene, not self-lit, with moderate specular. A high B under the patch (shiny metal) removes diffuse contribution and the emblem
   looks dark with a white sheen only where the highlight hits; a G above 0 would light the whole patch (plate and emblem) like a
   glow window. The tool measures only the diffuse luminance, not the glow channels.
   Because the factor is applied per texel, ALL of the patch's UV0 area must be light: dark specks or panel lines in the diffuse
   darken the matching parts of the emblem, which shows as an emblem that is white in places and black in others.

## What not to do

* **Do not embed the emblem image.** There is no `$badge` STAT parameter. Each player's emblem comes from the profile
  (`Badges/*.tga`) at run time (retail default profile: `Hiigaran.tga`).
* Do not give the badge material its own diffuse/glow images (that is the HW2 Classic layout, see below).

## Observed on retail (2026-12-19)

* **The badge patch replaces the hull surface, it is not floated above it.** Rough check (hull triangle centroids inside the
  badge's padded bounding box, LOD 0) on five retail ships: `hgn_battlecruiser`, `vgr_battlecruiser` and `hgn_destroyer`'s
  second badge have no hull triangles there; `hgn_destroyer`'s first badge and `hgn_carrier` have one coplanar triangle in
  the box; `hgn_scout` is inconclusive (small quad in a dense area). So the hull has a hole where the badge goes.
* **Confirmed in Blender on retail `hgn_battlecruiser` (user, 2026-12-19):** the badge is its own mesh part with its own
  material (`Badge0_MAT`) whose base colour is the hull's `Hgn_BattleCruiser_Main_DIFF` texture, and its UV0 island sits on
  the hull texture exactly over the panel the patch covers. The hull's panel detail continues seamlessly across the patch.
* **The hole is real (user, Blender, 2026-12-19):** with the badge part hidden, the retail `hgn_battlecruiser` hull mesh shows an
  open rectangular gap at the badge spot (the interior geometry underneath is visible through it).
* **The hole edge and the badge edge coincide exactly (user, Blender, 2026-12-19):** no gap and no overlap, so retail badges are
  hull faces moved into their own part, not a free-floating quad. A badge tool should remove the hull triangles fully covered
  by the patch and warn about partly covered ones (the patch does not follow the hull's edges), not clip by default.
* **The patch is not necessarily a 4-vertex quad.** The battlecruiser's has 5 vertices / 3 triangles: an extra vertex on one
  edge lets the patch follow the hull's bend. A badge tool must accept any small convex triangle patch, not just quads.

## Unverified

* Whether the hole is required (does overlaying a coplanar badge quad on an intact hull z-fight in game?). Retail never does it.
* Whether mixing `badge` and plain `ship` materials inside one group is allowed. Every retail example uses separate groups.

## What HODEditorJS supports today

| Task | Status |
| --- | --- |
| Load a retail HWRM HOD with badges and save it | Works. UV1, mask `0x10`, BMSH v1401 and the four `badge` bindings round-trip (fixed 2026-11-14; `compiler.rs` keeps `0x10` only when the part really carries UV1). |
| Convert a **HW2 Classic** HOD (badge quad with its own `$mask/$diffuse/$glow` images and UV0 `u in [1,2)`) | Works automatically on load: `HODModel::convert_classic_badges` (`parser/src/model_methods.rs`) sets UV1 = classic UV0 normalised to 0..1, UV0 = hull UV at the closest point on the host ship material's triangles, binds the host's textures, drops the unused classic badge images. Checked on `hgn_battlecruiser` against retail (UV0 within ~0.005). |
| `_TEAM` for the badge material | "Generate _TEAM from diffuse/glow alpha" also binds the generated texture to badge materials that share the ship's diffuse. |
| Create the `badge` material | Should work: set a material's shader to `badge` in the Inspector and bind the hull's four textures (not exercised in this session). |
| **Author a new badge quad from scratch** | **Not supported.** Neither OBJ import nor DAE import produces UV1 (`dae.rs` sets `uv1: None`), and the Inspector has no UV1 editing, so steps 4-5 cannot be done in the editor. A new ship needs a HOD that already contains the badge parts (a retail/converted ship), whose quad you then keep. |

Design for that feature: [`badge-tool-design-spec.md`](badge-tool-design-spec.md) (proposed, not implemented). Earlier sketch: "Add badge quad" that, for a selected hull face or rectangle, creates a separate
part with the `badge` material, UV0 projected from the hull, UV1 = 0..1, in every LOD, and saves as BMSH v1401.
`convert_classic_badges` already contains the projection (closest point on host triangles + barycentric UV0) that such a
feature would reuse.

## HW2 Classic differences

Classic badges are a 5-vertex indexed quad with UV0 `u in [1,2)` over the badge's own three images
(STAT `$mask/$diffuse/$glow`) and no UV1. Unconverted, those images land in HWRM's DIFF/GLOW/TEAM slots and the
quad shows up as a coloured square (seen as a yellow square on `hgn_battlecruiser` in the team preview).
Always go through the conversion above; see `PROGRESS.md` 2026-12-19.

## How to check a new ship

Load it in `hwrm-modern` and compare with the retail scout, which draws a badge. In the editor, switch the viewport to
a team mode: a correct badge quad should look like the surrounding hull, with no coloured square (the emblem itself is never
shown, it is supplied by the game at run time). Not rendered against a counterexample yet.
