# Manual Testing for HODEditorJS inputs and outputs

## Objective

The objective of this document is to log happy path testing to make sure everything works as it should, any agent reading this document will be able to look at the testing history at each snapshot (by timestamp generated after changes were done). So when a change is applied, a new test section must be added following the current template.

Agent would create this file in the testing subdirectory for a HOD, adding test snapshots from the template for the user to fill in after manual testing (snapshot date should be added by the agent for when it changed something and asks the user to test). On every change there must be a commit to track the snapshots.

## Resources

All test resources (original files being edited and output files resulting from editing) are located here:

`testing/`

The files to look for contain the following naming conventions:

`*_2.0_original.hod` -> HOD 2.0 file that currently works 100% in game
`*_1.0_original.hod` -> For original HOD 1.0 file of the same ship (may contain differences from 2.0 original file)
`*_from_2.0_to_2.0.hod` -> original HOD 2.0 File opened in editor and saved directly to test similarity and compatibility to game engine
`*_from_1.0_to_2.0.hod` -> original HOD 1.0 file opened in editor and saved directly as HOD 2.0 to test compatibility with game engine (might be different to original HOD 2.0 file in terms of collision mesh and nodes, importance is compatibility in main meshes and textures with game)

## Test Template (steps and results)

---
SHA: ``
Timestamp: `DD/MM/YYYY HH:MM`
Test hod: `ter_zephyrus`

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: PASS
    - Textures orientation: PASS
    - Textures assigned to correct materials: PASS
    - Full meshes shown: PASS
    - Collision mesh loaded: PASS
    - All expected nodes loaded: PASS (this depends on user knowledge of the HOD file on which nodes should be present)
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: PASS
    - Textures orientation: PASS
    - Textures assigned to correct materials: PASS
    - Full meshes shown: PASS
    - Collision mesh loaded: PASS
    - All expected nodes loaded: PASS (this depends on user knowledge of the HOD file on which nodes should be present)
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: PASS
    - Textures orientation: PASS
    - Textures assigned to correct materials: PASS
    - Full meshes shown: PASS
    - Correct Ship Orientation: PASS
    - All expected nodes working: PASS (this depends on user knowledge of the HOD file on which nodes should be present)

1.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: PASS
    - Textures orientation: PASS
    - Textures assigned to correct materials: PASS
    - Full meshes shown: PASS
    - Collision mesh loaded: PASS
    - All expected nodes loaded: PASS (this depends on user knowledge of the HOD file on which nodes should be present)
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: PASS
    - Textures orientation: PASS
    - Textures assigned to correct materials: PASS
    - Full meshes shown: PASS
    - Collision mesh loaded: PASS
    - All expected nodes loaded: PASS (this depends on user knowledge of the HOD file on which nodes should be present)
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: PASS
    - Textures orientation: PASS
    - Textures assigned to correct materials: PASS
    - Full meshes shown: PASS
    - Correct Ship orientation [x] PASS
    - All expected nodes working: PASS (this depends on user knowledge of the HOD file on which nodes should be present)

---

## Test Runs

## 2026-12-19 - Badge tool (Phase 1 core + Phase 2 viewport tool)
- Automated: `cargo test --lib` 65 passed (7 `badge::tests`); `npx tsc --noEmit`, `npm run build`; `cargo check` of `src-tauri` (in `mesa-dev`); headless node run (three.js `Raycaster` + `DecalGeometry` + the Rust core on `hgn_scout`): decal area == patch area and decal UV == UV1 in 12/12 accepted placements; real-ship probe on `hgn_battlecruiser`/`hgn_destroyer`: hull surface area identical before/after on every LOD, save + reload keeps the `badge` material, mask `0x601B`, UV1. `verify_lossless` not run (serializer/parser/compiler untouched).
- In app (user): load a HWRM ship, Viewport Layers panel > Tools > "Badge tool": hovering the hull shows a cyan square with an up-arrow; red over a non-`ship` surface or an existing badge: [ ] NOT RUN (user)
- Wheel rotates the footprint, Shift+wheel scales it, Ctrl+wheel still zooms the camera, right-drag still orbits; the page does not scroll/zoom while over the viewport: [ ] NOT RUN (user)
- Click opens the dialog; Cancel/Esc keeps the footprint; Esc again leaves the tool: [ ] NOT RUN (user)
- Add badge: new `Badge<n>_MAT` material (shader `badge`, same 4 textures as the hull) selected, hull shows a hole filled by the patch (wireframe), nothing visibly cracked; Ctrl+Z restores the original in one step: [ ] NOT RUN (user)
- Save as HOD 2.0, reload in the editor: badge material/part still there: [ ] NOT RUN (user)
- In game (HWRM), 2026-12-19 first run (user): patch position and lighting correct, emblem BLACK because the hull diffuse under the patch was dark (shader multiplies the emblem by the diffuse luminance): [x] explained, see PROGRESS.md; fix = light area in the diffuse under the patch, the tool now warns
- Hover the hull: HUD shows `emblem brightness ~NN%` (amber and a hint below 60%) and it matches the in-game result (dark ship texture -> low number, light panel -> high number); the dialog repeats the number: [ ] NOT RUN (user)
- In game (HWRM) re-test with a light area under the patch: emblem shows in the player's colour, orientation correct (O1), nothing z-fights (O3), no visible seam around the patch: [ ] NOT RUN (user)

## 2026-12-18 - HW2 Classic load + _TEAM generation from alpha (SHA 527b7df + uncommitted)
- Automated: 562/562 HW2C HODs parse (throwaway example); `cargo test --lib` 55 passed incl. `team_texture_from_classic_alpha_masks`; `npm run build`; `cargo check` of `src-tauri`; `hgn_scout` classic -> generate -> `generate_v2_from_model` -> reparse keeps `$diffuse/$glow/$team` on both ship materials. Diffuse alpha verified equal to an independent DXT5 decode.
- In app (user): open an HW2C HOD (e.g. `HW2C/ship/hgn_scout/hgn_scout.hod`), select the `H_Scout_Skin` material, click "Generate _TEAM from diffuse/glow alpha": a `H_Scout_Skin_TEAM` texture appears and is bound to the Team slot; viewport team preview paints the same areas as the classic ship: [ ] NOT RUN (user)
- Save as HOD 2.0 and load in HWRM: ship loads, team colour appears on the same areas as the classic ship (colours may differ a little; B channel is 0): [ ] NOT RUN (user)
- Known not covered: badge material, `matte`/`thruster` shaders, no `$normal` on converted ships.


---
SHA: see git log (texture-binding fix after `1f8351e`)
Timestamp: `17/12/2026`
Test hod: `testing/vgr_j5.hod`

**Goal**: `hw2Shader` keeps both `$diffuse` and `$glow` bindings on load and the two PSD-layer textures group as `J5_EXPORT` (`_DIFF` + `_GLOW`).

Headless (parse + `auto_assign_and_resize_textures` + frontend normalizer): maps `[J5_EXPORT_DIFFDXT5, J5_EXPORT_GLOWDXT5]`, one group - [x] PASS. Editor UI group list, save/re-load and in-game: NOT run (user to confirm).

---
SHA: `818776e` + uncommitted trailing-garbage fix (see git log for the fix commit)
Timestamp: `17/12/2026`
Test hod: `testing/vgr_j5.hod`

**Goal**: Load a HOD with 90 stale bytes after the final top-level `INFO` form.

Headless parse (`HODModel::parse_with_external`): loads, Meshes=82, Joints=402, Markers=8, EngineGlows=3, CollisionMeshes=1, Dockpaths=2 - [x] PASS. Load in the editor UI, save and in-game test: NOT run (no GUI/game on the dev host).

---
SHA: `3dc8ed8b292cb0dbf0edafa17fd3979fc8ce79a7`
Timestamp: `01/06/2026 14:05`
Test hod: `ter_zephyrus`

**Goal**: Verify the restoration of texture flipping on load/save, fallback generation to fix material mismatches, and `sx/sy/sz` rotation fixes.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] FAIL - Docking path and points nodes are missing
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship orientation [x] PASS
    - All expected nodes working: [x] FAIL - Due to missing docking paths and points, ships can't dock

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x]
    - Textures orientation: [x] FAIL - Textures are Y Flipped (Loading error here)
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x]
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x]
    - Textures orientation: [x] FAIL - Textures are Y Flipped (no change from saving 1.0)
    - Textures assigned to correct materials: [x] FAIL - Some Textures are assigned to the wrong materials
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PARTIAL PASS - Apparently a new COL node was added when there was already one (this might be an effect from saving as HOD 2.0)
    - All expected nodes loaded: [x] FAIL - Docking path and points nodes are missing
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] FAIL - Textures are Y Flipped
    - Textures assigned to correct materials: [x] FAIL - Some Textures are assigned to the wrong materials
    - Full meshes shown: [X] PASS
    - Correct Ship Orientation: [x] FAIL - Ship not looking towards their forward vector
    - All expected nodes working: [x] FAIL - Due to missing docking paths and points, ships can't dock

---

SHA: `22ea37e51c6a138e61770e6e1a1ab6a747e445ec`
Timestamp: `01/06/2026 21:30`
Test hod: `ter_zephyrus`

**Goal**: Verify POOL mesh crash fix and DOCK chunk loss fix during save.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS 
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PARTIAL PASS - I see two COL nodes now, where is this being added? there should be no new node being added at any moment, only load if there is an existing one
    - All expected nodes loaded: [x ] PASS, docking nodes and points shown
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

---
SHA: `47c71bd`
Timestamp: `01/06/2026 18:00`
Test hod: `ter_zephyrus`

**Goal**: Verify STAT material shader parameters (glossiness, specular colors, team colors) are preserved during HOD 2.0 round-trip. Materials should render correctly in-game with proper shader uniforms.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - Material shader parameters correct (glossiness, specular, team colors): [x] PASS
    - All expected nodes working: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

---
SHA: `21c1324`
Timestamp: `01/06/2026 16:15`
Test hod: `ter_zephyrus`

**Goal**: Verify HOD 1.0 -> 2.0 material assignment fix and correct scaling extraction. Also fix correct creation of proxy engine burn nodes with correct EngineNozzle# naming convention

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x]  PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PARTIAL PASS - Something I skipped on noticing before, the engine nozzle nodes created are not following standard naming conventions (showing name `BurnProxy_EngineBurn4_from_e4` instead of `EngineNozzle#`)
2. Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] FAIL - Even thought when opening the original HOD 1.0 the editor was showing the correct textures in materials, when opening this edited version the materials are reassigned wrongly.
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] FAIL (reason stated on previous step)
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] FAIL, needs same correction for scaling I believe, it is oriented the same way as the `from_2.0_to_2.0` was before it got fixed on its creation.
    - All expected nodes working: [x] PASS

---
SHA: `c3ca158`
Timestamp: `01/06/2026 16:40`
Test hod: `ter_zephyrus`

**Goal**: Verify HOD 1.0 -> 2.0 material assignment fix and correct scaling extraction. Also fix correct creation of proxy engine burn nodes with correct EngineNozzle# naming convention

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x]  PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] FAIL - Even thought when opening the original HOD 1.0 the editor was showing the correct textures in materials, when opening this edited version the materials are reassigned wrongly.
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] FAIL (reason stated on previous step)
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] FAIL, needs same correction for scaling I believe, it is oriented the same way as the `from_2.0_to_2.0` was before it got fixed on its creation.
    - All expected nodes working: [x] PASS

---
SHA: `eef4d2b`
Timestamp: `01/06/2026 17:08`
Test hod: `ter_zephyrus`

**Goal**: Verify HOD 1.0 -> 2.0 conversion scaling and orientation fix. Check if the ship is properly scaled down (not 100x bigger) and not rotated sideways in game.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] FAIL - The mesh is scaled down! it used to show in proper size in renderer
    - Collision mesh loaded: [x] PARTIAL PASS - mesh loads, but also scaled down in size
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

---
SHA: `1e882cd1`
Timestamp: `01/06/2026 17:18`
Test hod: `ter_zephyrus`

**Goal**: Verify HOD 1.0 -> 2.0 conversion scaling fix (without making it an ant) and dynamic STAT/MATT generation for dropdown assignments.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] FAIL - Some materials got the wrong textures assigned after the save, instead of keeping the same (didn't read from editor values)
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] FAIL
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

---
SHA: `0e89a5`
Timestamp: `01/06/2026 17:43`
Test hod: `ter_zephyrus`

**Goal**: Verify HOD 1.0 -> 2.0 conversion scaling fix (without making it an ant) and dynamic STAT/MATT generation for dropdown assignments.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] FAIL - Some materials got the wrong textures assigned after the save, instead of keeping the same (didn't read from editor values)
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] FAIL - same reason as above
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

---
SHA: `9171f56`
Timestamp: `01/06/2026 18:09`
Test hod: `ter_zephyrus`

**Goal**: Verify HOD 2.0→2.0 texture assignment fix — `auto_assign_and_resize_textures` now correctly matches texture names with suffixes like `_GLOWDXT1`, `_TEAMDXT1` to shader slots, preserving all 3 textures per material.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

---

SHA: `9171f56`
Timestamp: `01/06/2026 18:15`
Test hod: `ter_centaur`

**Goal**: Verify HOD 2.0→2.0 mesh is saved completely without issues.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Removed Extra LODs (left LOD0), Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [ ] FAIL - Mesh is broken / incomplete with edges crossing on the inside. There was a fix for meshes missing faces before for ter_zephyrus before which could've affected smaller meshes like this one.
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Removed Extra LODs (left LOD0), Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [ ] FAIL - the original glass material is gone and not parsed (didn't have DIFF suffix or similar, just shows as "transparentDXT5" in editor when loading HOD 1.0 original)
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

---

SHA: `ab71c78`
Timestamp: `01/06/2026 16:45`
Test hod: `ter_centaur`

**Goal**: Verify MULT path mesh index fix and LMIP tiny chunk threshold fix.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Removed Extra LODs (left LOD0), Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. Removed Extra LODs (left LOD0), Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS

---

SHA: `ab71c78`
Timestamp: `01/06/2026 16:45`
Test hod: `ter_fenris`

**Goal**: Verify MULT path mesh index fix and LMIP tiny chunk threshold fix.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [ ] FAIL - No animations being loaded, this was working perfectly before!
2. Removed Extra LODs (left LOD0), Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [ ]
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [ ]
    - Textures orientation: [ ]
    - Textures assigned to correct materials: [ ]
    - Full meshes shown: [ ]
    - Collision mesh loaded: [ ]
    - All expected nodes loaded: [ ]
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [ ]
    - Textures orientation: [ ]
    - Textures assigned to correct materials: [ ]
    - Full meshes shown: [ ]
    - Correct Ship Orientation: [ ]
    - All expected nodes working: [ ]

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [ ] FAIL - No animations being loaded, this was working perfectly before!
2. Removed Extra LODs (left LOD0), Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [ ] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [ ]
    - Textures orientation: [ ]
    - Textures assigned to correct materials: [ ]
    - Full meshes shown: [ ]
    - Collision mesh loaded: [ ]
    - All expected nodes loaded: [ ]
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [ ]
    - Textures orientation: [ ]
    - Textures assigned to correct materials: [ ]
    - Full meshes shown: [ ]
    - Correct Ship Orientation: [ ]
    - All expected nodes working: [ ]

---

SHA: `5429cd4`
Timestamp: `01/06/2026 20:10`
Test hod: `ter_fenris`

**Goal**: Verify normalized companion MAD lookup restores animation loading for suffixed HOD test names.

2.0 HOD Test:

1. Opened `*_2.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
    - Animations loading: [x] PASS
2. Removed Extra LODs (left LOD0), Saved as `*_from_2.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_2.0_to_2.0.hod` in editor again:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
    - Animations Loading: [x] PASS
4. Loaded `_from_2.0_to_2.0.hod` in game:
    - No crash on loading: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Correct Ship Orientation: [x] PASS
    - All expected nodes working: [x] PASS
    - Animations Loading: [x] PASS

1.0 HOD Test:

1. Opened `*_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [ ] FAILED - Textures loaded y flipped
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
    - Animations loading: [x] PASS
2. Removed Extra LODs (left LOD0), Saved as `*_from_1.0_to_2.0.hod`:
    - No saving errors: [x] PASS
3. Opened `_from_1.0_to_2.0.hod` in editor again:
    - No loading errors: [ ]
    - Textures orientation: [ ]
    - Textures assigned to correct materials: [ ]
    - Full meshes shown: [ ]
    - Collision mesh loaded: [ ]
    - All expected nodes loaded: [ ]
    - Animations Loading: [ ]
4. Loaded `_from_1.0_to_2.0.hod` in game:
    - No crash on loading: [ ]
    - Textures orientation: [ ]
    - Textures assigned to correct materials: [ ]
    - Full meshes shown: [ ]
    - Correct Ship Orientation: [ ]
    - All expected nodes working: [ ]
    - Animations Loading: [ ]

Additional findings on HOD 1.0 loading regarding textures:
For HOD 1.0 files loaded onto editor from the `freespace_remastered/ship` directory of the game install (see `docs/testing-fixtures.md`)
Something we need to take a look at, strictly for fixing loading of textures in HOD 1.0 files

- ter_centaur: DXT1 textures loaded correctly, DXT5 texture is broken
- ter_zephyrus: all textures loading correctly and not flipped (all DXT1)
- ter_fenris: textures loading at full, but y flipped (all DXT1)
- ter_leviathan: texture leviathan DIFF (DXT5) corrupted on load.
- ter_demon: Texture Capital04-01 loaded corrupted (DXT5), all textures y flipped
- shi_azrael: all textures loaded correctly (DXT1)
- shi_scorpion: all textures loaded correctly (DXT1)
- if material has DIFF selected as (none), the texture defaults to another DIFF instead of no texture. (this is a regression of existing functionality)

Pattern here is weird, all DXT5 textures load corrupted and flipped, but not all DXT1 textures looks correct in orientation

---

SHA: `e17c44d`
Timestamp: `01/06/2026 21:19`
Test hod: `ter_fenris`, `ter_centaur`, `ter_leviathan`

**Goal**: Verify HOD 1.0 inline LMIP/TEXM multi-mip texture offset fix and `(None)` material texture slot regression fix.

Automated checks:

1. Parser/build verification:
    - `cargo check --lib`: [x] PASS - 38 pre-existing warnings only.
    - `cargo run --bin verify_lossless`: [x] PASS - structural re-parse counts match; expected size differences remain from recompression.
    - `npm run build`: [x] PASS - existing Vite large chunk warning only.
2. Targeted HOD 1.0 texture probes before cleanup:
    - `ter_centaur transparentDXT5`: [x] PASS - legacy DXT5 data starts immediately after base dimensions; parsed PNG length changed 370 -> 210 after offset fix.
    - `ter_fenris nameplateDXT5`: [x] PASS - multi-mip DXT5 no longer skips 72 bytes into compressed data; parsed PNG length changed 127938 -> 1214.
    - `ter_leviathan leviathanDXT5`: [x] PASS - multi-mip DXT5 decodes from corrected base offset.
    - Material DIFF `(none)` slot: [x] PASS - Viewport and Inspector no longer fuzzy-match empty texture names to the first texture.

1.0 HOD Manual Retest:

1. Opened `ter_fenris_1.0_original.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
    - Animations loading: [x] PASS
2. Opened `ter_centaur_1.0_original.hod` in editor:
    - DXT1 textures loaded correctly: [x] PASS
    - DXT5 transparent material loaded correctly: [x] PASS
    - Material `(none)` slot remains untextured: [x] PASS
3. Opened HOD 1.0 `ter_leviathan.hod` from uncompressed_bigs in editor:
    - DXT5 `leviathan DIFF` loaded correctly: [x] PASS
    - Textures orientation: [x] PASS

---

SHA: `289380c`
Timestamp: `01/06/2026 21:41`
Test hod: `ter_centaur`, `ter_fenris`, DAE import

**Goal**: Verify singleton COL node behavior: only one COL may exist, it must display/save as `Root`, users cannot rename it, and deleting it persists through save/reopen.

Automated checks:

1. Parser/build verification:
    - `cargo check --lib`: [x] PASS - 37 pre-existing warnings only.
    - `cargo run --bin verify_lossless`: [x] PASS - structural re-parse counts match; expected size differences remain from recompression.
    - `npm run build`: [x] PASS - existing Vite large chunk warning only.

Manual COL Retest:

1. Open HOD 2.0 `ter_centaur_2.0_original.hod` in editor:
    - Exactly one COL node appears: [ ] PENDING
    - COL node displays as `Root`: [ ] PENDING
    - Rename is not available for COL: [ ] PENDING
    - Delete removes the COL node: [ ] PENDING
    - Save/reopen after delete does not synthesize a new COL: [ ] PENDING
2. Open HOD 1.0 `ter_fenris_1.0_original.hod` in editor:
    - If a collision is parsed, exactly one COL node appears: [ ] PENDING
    - Parsed COL node displays as `Root`: [ ] PENDING
    - Save/reopen preserves singleton behavior: [ ] PENDING
3. Import a DAE with multiple `COL[...]` geometries:
    - Only one COL node is imported: [ ] PENDING
    - Imported COL node displays as `Root`: [ ] PENDING
4. Add Node modal:
    - Collision creation uses fixed `Root` name with no editable name field: [ ] PENDING
    - Adding a second collision is blocked until the existing COL is deleted: [ ] PENDING

---

SHA: `832ff97`
Timestamp: `01/06/2026 22:02`
Test hod: `ter_centaur`

**Goal**: Verify follow-up fix for the singleton COL context menu showing Delete when the COL node is named `Root`.

Automated checks:

1. Frontend verification:
    - `npm run build`: [x] PASS - existing Vite large chunk warning only.

Manual COL Context Menu Retest:

1. Open a HOD with a parsed COL node named `Root`:
    - Right-click COL opens a non-empty context menu: [x] PASS
    - Rename is still hidden for COL: [x] PASS
    - Delete option is visible for COL: [x] PASS
    - Delete removes the COL node: [x] PASS

---

SHA: `(working tree - STAT generic param fix)`
Timestamp: `03/10/2026 14:20`
Test hod: `testing/hgn_hft_hw2.hod`, `uncompressed_bigs` classic HW2 set

**Goal**: Verify `testing/hgn_hft_hw2.hod` contains (or does not contain) a hidden DIFF texture, and fix loading of all textures for classic HW2 / HOD 1.0 STAT materials.

File audit (no code change required):

1. IFF walk of `testing/hgn_hft_hw2.hod` (234988 B) covers the file exactly, no hidden chunks:
    - HVMD holds exactly 2 LMIP + 3 STAT + 1 MULT: [x] PASS
    - POOL texture stream (354944 B) equals exactly the 2 DXT5 mip chains: [x] PASS
    - Each STAT consumes its chunk exactly with `param_count=1`: [x] PASS
2. Texture content check (decoded + independent ImageMagick DDS decode):
    - `fth_exportDXT5`: R=0.00 / G=1.66 / B=201.55 -> glow-map look, bound as `$diffuse`: [x] CONFIRMED
    - `badge_exportDXT5`: R=0 / G=0 / B=181 flat blue: [x] CONFIRMED
    - Conclusion: the file has NO DIFF and no extra textures on `hw2Shader`. `INFO/OWNR` is `HODEditorJS` (both `hgn_hft.hod` and `hgn_hft_hw2.hod`, identical texture pools) -> already an editor export with the missing DIFF baked in.

Parser fix verification (generic STAT param records):

1. Parser/build verification:
    - `cargo check --lib`: [x] PASS - pre-existing warnings only.
    - `npx tsc --noEmit`: [x] PASS (note: `npm run build` fails on a pre-existing `dist/assets` EACCES permission issue, unrelated).
    - `cargo run --bin verify_lossless`: [x] PASS - all structural re-parse counts match. Size diffs vs original identical to stashed baseline (except `asteroid_3` -4 bytes: original `$glow` slot name is now preserved instead of being regenerated as `$specular`).
2. Previously crashing / misparsed files (`parser/src/bin/roundtrip_test.rs`, new diagnostic bin):
    - `FSFCv3/art/fx/bullet_splash/bullet_splash.hod` (nameless STAT): [x] PASS - used to die with `Failed to read param name: failed to fill whole buffer`; now loads `hw2Shader` -> `Bullet_splash3DXT5` and round-trips.
    - `FSFCv3/art/fx/ship_chunk01.hod` (nameless, type 5/5/4/4 mix): [x] PASS - both texture bindings and both 16-byte colour params parse.
    - `HWRM/resource/nebula/m05_dustcloud_nebula/m05_dustcloud_nebula.hod` (named, `Colour2`/`Colour3`): [x] PASS - type 4 colour params survive load -> save -> load byte-sized correctly.
    - `HWRM/resource/asteroid/asteroid4/asteroid4.hod` (11 params, mixed): [x] PASS - all 5 texture maps now load (`$diffuse`, `$glow`, `$spec`, `$progress`, `$normal`) instead of a truncated set.
    - `FSFCv3/ship/ter_loki/ter_loki.hod`, `FSFCv3/ship/shi_demon/shi_demon.hod`, `freespace_remastered/art/fx/debris_meshes/aeolus1.hod`, `freespace_remastered/resource/asteroid/asteroid_3/asteroid_3.hod`: [x] PASS - multi-param materials round-trip with original slot names (`$mask`, `$glow`, `$normal`) preserved.
3. Regression on the reported file:
    - `testing/hgn_hft_hw2.hod` still loads 2 textures / 3 materials / 1 map each: [x] PASS (unchanged, as expected - the file really has no more data).

---

SHA: `(working tree - HOD 1.0 texture name collision fix)`
Timestamp: `03/10/2026 16:40`
Test hod: `testing/hgn_hft.hod` (genuine HW2 classic original)

**Goal**: Analyze the genuine HW2 classic original `testing/hgn_hft.hod` (913,637 B, `OWNR` = "James O'Donnell", no POOL, 5 inline LMIP textures) and fix why the editor showed a GLOW texture as DIFF ("model looks blue").

File audit:

1. Genuine original confirmed: `OWNR` = "James O'Donnell" (Default-framed), no POOL, inline LMIP pixel data, `NAME` = "Homeworld2 Multi Mesh File": [x] PASS
2. Original contents (byte-exact):
    - `hw2Shader` [ship] `param_count=2`: `$diffuse`→idx0, `$glow`→idx1: [x] PASS
    - `BADGE1_MAT`/`BADGE0_MAT` [badge] `param_count=3`: `$mask`→idx2, `$diffuse`→idx3, `$glow`→idx4: [x] PASS
    - LMIP raw names are Photoshop layer exports: `fth_export.psd[1]`/`[2]`, `badge_export.psd[1]`/`[2]`/`[3]`: [x] PASS
3. Root cause identified in `parse_texture` name derivation: `rsplit_once('.')` on `fth_export.psd[1]` discards the trailing `[1]`, so DIFF and GLOW both became `fth_exportDXT5`; saves re-resolve bindings by name and dropped the DIFF (`fth_export.psd[1]`, R138/G110/B94) while keeping the GLOW (`fth_export.psd[2]`, R0/G2/B202) as `$diffuse`: [x] CONFIRMED (matches the reported symptom exactly)

Parser fix verification:

1. Parser/build verification:
    - `cargo check --lib`: [x] PASS - pre-existing warnings only.
    - `cargo run --bin verify_lossless`: [x] PASS - all structural re-parse counts match; size diffs identical to pre-existing baseline.
2. `testing/hgn_hft.hod` after fix (`parser/src/bin/dump_model.rs`, `roundtrip_test.rs`):
    - 5 uniquely named textures (`fth_export[1]DXT5`, `fth_export[2]DXT5`, `badge_export[1..3]DXT5`): [x] PASS
    - `hw2Shader` = `$diffuse`→`fth_export[1]DXT5` + `$glow`→`fth_export[2]DXT5`: [x] PASS
    - Badges = `$mask`→`badge_export[2]DXT5`, `$diffuse`→`badge_export[1]DXT5`, `$glow`→`badge_export[3]DXT5`: [x] PASS
    - Load → save → load keeps all 5 textures and all 8 param records: [x] PASS
    - Texture content now correct: DIFF is warm hull colour (R138/G110/B94), GLOW is blue (R0/G2/B202): [x] PASS
3. Regressions:
    - `shi_demon.hod` / `ter_zephyrus_1.3_original.hod` (`name[1].ext` convention): [x] PASS - texture names byte-identical to before the fix.
    - `testing/hgn_hft_hw2.hod` (HODEditorJS export with baked-in damage): [x] PASS - unchanged, still 2 textures (nothing more is recoverable from that file).

---

SHA: `1454668`
Timestamp: `16/10/2026 20:33`
Test hod: `testing/bst_mothership/bst_mothership.hod` (32,382,858 B)

**Goal**: Fix `IFF boundary read error: failed to fill whole buffer` when loading `testing/bst_mothership/bst_mothership.hod`.

Root cause:

1. The `POOL` size field at `0x3A` is big-endian `0x01E90E00` (~32 MB). BE is provably correct: `FORM ... HVMD` begins exactly at `0x3E + 0x01E90E00 = 0x1E90E3E`, and the BE chunk chain (`POOL` → `HVMD` → `DTRM` → `INFO`) ends exactly at EOF (`0x1EE1F8A`): [x] CONFIRMED
2. The old dynamic-endianness heuristic in `IffChunk::read_chunk` (`size > 0x00FFFFFF && size_le <= 0x00FFFFFF` → use little-endian) misread that size as `0x000EE901` (977,153 B) because the size's low byte is `0x00`. The parser resumed at `0xEE93F`, inside the Xpress-compressed texture pool, read a bogus chunk size (2,166,295,448) and failed the boundary read: [x] CONFIRMED
3. Fix: `IffChunk::resolve_chunk_size` now uses little-endian only when the big-endian size cannot fit in the bytes remaining in the stream while the little-endian size can; valid big-endian sizes can never be flipped: [x] DONE

Parser/build verification:

1. `cargo check --lib`: [x] PASS - pre-existing warnings only.
2. `cargo test --lib`: [x] PASS - 32 passed, including 4 new `iff::tests` (large BE size kept, LE fallback limited to overrun, LE `NRML BMSH` chunk read, 16 MiB `POOL` read).
3. `cargo run --bin verify_lossless`: [x] PASS - 4x `SUCCESS: Re-parsed generated file!`, size diffs `1316/-73438/-759998/-4817608`, all Original/Reparsed counts identical to the established baseline; DAE fallback `Output size: 140254 bytes`.

Previously failing file:

1. `testing/bst_mothership/bst_mothership.hod` (temporary `diag_load` bin, deleted before commit): loads with `meshes=39, joints=193, textures=53, materials=18, navlights=33, markers=45, glows=10, dockpaths=15, collisions=1`: [x] PASS
2. `dump_pool` reads all 6 top-level chunks (`VERS`, `NAME`, `POOL` len 32,050,688, `HVMD` 84 children, `DTRM` 28 children, `INFO`): [x] PASS
3. Regression sweep - real Rust `dump_pool` over all 505 HODs in `uncompressed_bigs` (290 vanilla ships, 4 pebbles, 114 HOD 1.3 ships), `HWRM_FSFC/source/ship` (92), and `testing/bst_mothership` (5): zero `Error reading chunk`: [x] PASS
4. Sibling files `bst_mothership2.hod`, `bst_mothership - current.hod`, `bst_mothership_wip2.hod`, `bst_mothership_old.hod`: load as before (35/35/35/39 meshes): [x] PASS

Editor manual test (load `testing/bst_mothership/bst_mothership.hod` in the app) - user-verified 16/10/2026:

1. Opened `bst_mothership.hod` in editor:
    - No loading errors: [x] PASS
    - Textures orientation: [x] PASS
    - Textures assigned to correct materials: [x] PASS
    - Full meshes shown: [x] PASS
    - Collision mesh loaded: [x] PASS
    - All expected nodes loaded: [x] PASS
2. In-game check of any exported file from this ship: [ ] NOT RUN (read-path-only fix; no output format changed)

---

SHA: `(working tree - coordinates, muzzles, barrels, orientation)`
Timestamp: `04/11/2026 14:23`
Test hod: `hgn_destroyer.hod`, `kus_defender.hod`, `hgn_battlecruiser.hod` (static audit); editor build verification

**Goal**: Implement the shared Local/Global coordinate-space toggle, multi-muzzle weapon assemblies, optional/unverified Barrel handling, and confirm that editor HOD coordinates match the game.

Static orientation audit:

1. `hgn_destroyer.hod` weapon joints point +Z (weapon positions around Z=+192): [x] CONFIRMED
2. `hgn_destroyer.hod` engine nozzle sits at -Z (around Z=-177): [x] CONFIRMED
3. Conclusion: HWRM HODs are Y-up/+Z-forward, the viewport consumes HOD coordinates directly, and no parser/viewport axis remap is needed: [x] CONFIRMED
4. DAE import intentionally discards the top-level export transform (Blender Z_UP→Y_UP wrapper); regression test `dae_top_level_export_transform_is_discarded_in_y_up_space` added: [x] PASS

Weapon corpus audit:

1. `kus_defender.hod` uses `Weapon_Gun0/1/2_Muzzle` under `_Latitude` at +Z ~7.64: [x] CONFIRMED
2. `hgn_battlecruiser.hod` uses one `_Muzzle` per weapon: [x] CONFIRMED
3. No `_Barrel` joints were found in the audited vanilla HWRM ship HODs; Barrel remains optional/unverified: [x] CONFIRMED

Automated verification:

1. `npx tsc --noEmit`: [x] PASS (no output)
2. `npm run build`: [x] PASS (1776 modules transformed, built in 2.22s; existing chunk-size warnings only)
3. `cargo test --manifest-path parser/Cargo.toml`: [x] PASS - 37 passed, 0 failed; includes the new DAE top-level transform regression test
4. `cargo run --manifest-path parser/Cargo.toml --bin verify_lossless`: [x] PASS - exit 0; all four generated files re-parsed with identical structural counts (Pebble 2/1/0/0/0, Elysium 3/30/16/5/8, Fenris 7/51/4/11/4, Asteroid 3 3/4/0/0/0); expected regenerated-pool size deltas +136, -74546, -761130, -5336577 bytes; DAE fallback 140254 bytes

Manual editor/in-game test (pending user):

1. Open a HOD with a nested joint; toggle Local/Global; confirm the viewport gizmo axes and Inspector numbers change together: [ ] NOT RUN
2. Edit position/rotation in Global, toggle back to Local, and confirm the local values and save round-trip: [ ] NOT RUN
3. Create a weapon assembly; add a 2nd/3rd muzzle; rename the assembly; confirm all muzzles follow: [ ] NOT RUN
4. Delete the assembly; confirm full muzzle cleanup: [ ] NOT RUN
5. Save/reload; confirm muzzles persist: [ ] NOT RUN
6. Load an exported ship in game; confirm orientation (Y-up, +Z forward) matches the editor: [ ] NOT RUN
7. If a test asset uses `_Barrel`, record the observed runtime behavior before changing the optional/unverified ruling: [ ] NOT RUN

---

SHA: `(working tree - static weapon audit + orientation probe)`
Timestamp: `04/11/2026 14:33`
Test hod: 290 vanilla HWRM ship HODs; `testing/orientation_probe/orientation_probe.{DAE,hod}`; `kus_defender.hod`

**Goal**: Complete the remaining static plan items: full vanilla muzzle/Barrel corpus sweep, editor-vs-HODOR turret comparison, and an asymmetric orientation test asset for the user's in-game check.

### 1. Full vanilla muzzle/Barrel corpus sweep

Command: `cargo run --manifest-path parser/Cargo.toml --bin sweep_weapon_joints -- "<...>/uncompressed_bigs/HWRM/ship"` (temporary diagnostic; deleted after the audit).

1. Files scanned: 290 HODs; parse failures: 0.
2. Weapon assemblies containing muzzle/Barrel joints: 397.
3. Muzzle count distribution: exactly 1 muzzle in all 397 assemblies.
4. Muzzle suffix distribution: `_Muzzle` = 397; `_MuzzleN` = 0.
5. Non-standard muzzle/Barrel names: 0.
6. `_Barrel` joints: 0 across 0 assemblies.
7. Muzzle parent distribution: `${base}_Position` = 313; `${base}_Latitude` = 83; `Root` = 1.
   - The `Root` exception is `vgr_commandcorvette/vgr_commandcorvette.hod` `Weapon_Gun` (`Weapon_Gun_Muzzle` at `(0,0,40.957)`), so diagnostics now accept direct `Root` parenting.
8. Conclusion: multi-muzzle numbering is an editor/mod extension, not a vanilla HWRM ship convention; Barrel is absent from the vanilla corpus.

### 2. Editor turret template vs vanilla reference

`HODOR.exe`/`RODOH.exe` are Windows PE binaries and no Wine runtime is installed on this host, so a fresh HODOR conversion could not be run. Official vanilla HWRM assets from the HODOR pipeline were used as the reference instead.

Comparison target: `kus_defender.hod` `Weapon_Gun0`.

| Joint | Parent | Vanilla | Editor template |
|---|---|---|---|
| `Position` | hull / none | `(-0.070, 0.000, -0.382)` on `HeavyDefenderArm.0` | `(0,0,0)` at chosen parent |
| `Direction` | `Position` | `(0, 10.000, 0)` | `(0, 5.000, 0)` |
| `Latitude` | `Position` | `(0,0,0)` | `(0,0,0)` |
| `Muzzle` | `Latitude` | `(0,0,7.639)` | `(0,0,7.640)` |
| `Rest` | `Position` | `(0,0,10.117)` | `(0,0,10.000)` |

1. Five-joint chain and parenting match exactly: [x] CONFIRMED
2. Muzzle/Latitude placement matches within 0.001 units: [x] CONFIRMED
3. Direction/Rest offsets vary per ship and are editor defaults, not structural mismatches: [x] CONFIRMED
4. Editor template round-trips through the HOD writer and re-parses as the same chain: [x] PASS

### 3. Asymmetric orientation probe

Prepared `testing/orientation_probe/`:

- `orientation_probe.DAE` — hand-authored Y-up/+Z-forward asset with an asymmetric box hull, axis joints, markers, a dockpath, and a collision hull.
- `orientation_probe.hod` — generated by parsing the DAE and serializing through the editor's HOD 2.0 writer (1,922 bytes).
- `orientation_probe.ship` — starting ship script copied from the Acolyte with weapon/engine-effect lines removed; register it with the usual test-mod pipeline.
- `README.md` — editor and in-game check steps.

Static verification:

1. `parse_dae` and reparse of the generated HOD both report `Nose_PX=(100,0,0)`, `Dorsal_PY=(0,100,0)`, `Forward_PZ=(0,0,100)`: [x] PASS
2. Markers `PX_Nose`, `PY_Dorsal`, `PZ_Forward` survive at the same positions: [x] PASS
3. `probe_dock[0]` survives at `(0,0,120)` with parent `world`: [x] PASS
4. Mesh `probe_hull` LOD 0 and one collision hull survive: [x] PASS
5. `validate_hod testing/orientation_probe/orientation_probe.hod`: [x] PASS - 0 errors (11 warnings/info: unused pool bytes, empty STAT params, normal COLD/KDOP/HIER/INFO findings)
6. `npm run build` after the diagnostics change: [x] PASS - TypeScript + Vite, built in 2.18s; existing chunk-size warnings only
7. `cargo test --manifest-path parser/Cargo.toml` after adding the temporary diagnostics: [x] PASS - 37 passed, 0 failed

### 4. Manual checks for the user

1. Open `testing/orientation_probe/orientation_probe.hod`; confirm the long hull axis points to `PZ_Forward` (+Z), the tall side is `+Y`, and the Inspector shows the axis positions above: [x] PASS (user)
2. Toggle Local/Global on the probe nodes and on a nested ship joint; confirm gizmo axes and Inspector numbers change together: [x] PASS (user)
3. Edit position/rotation in Global, toggle back to Local, save/reload, and confirm values persist: [x] PASS (user)
4. Create a weapon assembly; add a 2nd/3rd muzzle; rename the assembly; confirm all muzzles follow; delete and confirm cleanup: [ ] NOT RUN
5. Spawn/load `orientation_probe` in game and confirm the long axis is forward and `+Y` is up: [x] PASS (user: correct rendering confirmed)
6. If a test asset uses `_Barrel`, record the observed runtime behavior: [ ] NOT RUN

---

SHA: `(working tree - Slave barrel audit + implementation)`
Timestamp: `04/11/2026 15:03`
Test hod: `hgn_assaultcorvette.hod`, `hgn_destroyer.hod`, `kus_missiledestroyer.hod`; `HWCR/weapon/unh_ddmissile/unh_ddmissile.wepn`

**Goal**: Follow up the user's note that vanilla multi-barrel weapons use a `Slave` suffix rather than extra `_MuzzleN` joints, audit the corpus, and add editor support.

### 1. User-confirmed results from the previous snapshot

1. Direction verification: [x] PASS (user)
2. Correct rendering: [x] PASS (user)
3. Local/Global toggle: [x] PASS (user)
4. Saving/reloading: [x] PASS (user)
5. Multi-muzzle rename/delete: [x] PASS (user, covered by "tested everything")
6. Barrel runtime behavior: not reported (still open)

### 2. Slave barrel corpus audit

1. 290 vanilla HWRM ship HODs scanned; 45 slave assemblies across 16 weapon families: [x] CONFIRMED
2. Naming: 24 `Slave`, 11 `Slave1`, 10 `Slave2`: [x] CONFIRMED
3. Joint counts: 37 four-joint fixed chains, 8 five-joint turret chains: [x] CONFIRMED
4. Every scanned slave assembly has its own `Position` and `Muzzle`: [x] CONFIRMED
5. Examples:
    - `hgn_assaultcorvette.hod`: `Weapon_TurretTop` / `Weapon_TurretTopSlave`; main muzzle `+X 1.637`, slave `-X 1.626`.
    - `hgn_destroyer.hod`: `Weapon_Torpedo` / `Weapon_TorpedoSlave`; separate `Position` joints at `+X 9.328` and `-X 8.981`.
    - `kus_missiledestroyer.hod`: `Weapon_GunV0` plus `Slave`, `Slave1`, `Slave2`.
6. `.wepn` evidence: `setMiscValues(NewWeaponType, recoil, slaveDelay)`; vanilla `unh_ddmissile.wepn` comments call the second argument "Delay between inital firing and firing of slave barrels": [x] CONFIRMED
7. `.ship` binds only the main weapon; no `Slave` references were found in the scanned `.ship` files: [x] CONFIRMED
8. Conclusion: vanilla multi-barrel = parallel `${base}SlaveN` assembly; `_MuzzleN` is an editor extension for explicit multiple `StartShipWeaponConfig` bindings: [x] CONFIRMED

### 3. Editor implementation

1. `src/weapon_utils.ts` detects slave bases, selects the next free `SlaveN` name, identifies family joints, and maps family renames: [x] DONE
2. `WeaponGroupInspector.tsx` lists slave assemblies, adds a cloned slave chain (turret chains mirror the primary muzzle on X), removes a slave chain, and links a slave row back to its parent: [x] DONE
3. `HierarchyTree.tsx` labels slave rows, cascades main rename/delete/visibility to slaves, and warns when a slave is missing `Position`/`Muzzle`: [x] DONE
4. Docs updated: `02`, `07`, `08`, `09`, knowledge base, `README.md`, `PROGRESS.md`: [x] DONE
5. `npx tsc --noEmit`: [x] PASS
6. Helper behavior test (`getSlaveBases` returns 3 bases, `nextSlaveBase` returns `Slave3`, `Slave1` renames correctly, non-slave names excluded, clone produces the parallel chain with the muzzle mirrored from `+1.637` to `-1.637`): [x] PASS
7. `npm run build`: [x] PASS (TypeScript + Vite, 2.12s)
8. `cargo test --manifest-path parser/Cargo.toml`: [x] PASS - 37 passed, 0 failed

### 4. Manual checks for the user

1. Open `hgn_assaultcorvette.hod` (or any ship with a `Slave` chain); select `Weapon_TurretTop`; confirm the Slave Barrels section lists `Weapon_TurretTopSlave`: [x] PASS (user)
2. Add a slave to a weapon; confirm a full parallel chain is created; for a turret, confirm the primary muzzle is mirrored on X: [x] PASS (user)
3. Rename the main weapon; confirm all slave chains follow. Delete the main weapon; confirm slave chains are removed. Toggle main visibility; confirm slaves follow: [x] PASS (user)
4. Save/reload and confirm slave chains survive: [x] PASS (user)
5. In game, use a weapon with a non-zero `.wepn` `setMiscValues` slave delay; bind only the main weapon in the `.ship`; confirm both barrels fire: [x] PASS (user)
6. If the game does not fire the slave, record whether the `.ship` must bind the `Slave` joint explicitly: [x] NOT APPLICABLE - user confirmed the tested Slave workflow works with only the main weapon bound

---

SHA: `b5aab8c`
Timestamp: `04/11/2026 15:12`
Test hod: `hgn_assaultcorvette.hod`, `hgn_destroyer.hod`, `kus_missiledestroyer.hod` (Slave workflow); orientation probe (previous snapshot)

**Goal**: Record final user verification of the Slave barrel implementation and the completed orientation/coordinate checks.

### User verification results

1. Slave Barrels section lists the vanilla `Slave` chain: [x] PASS
2. Add slave creates a full parallel chain; turret muzzle mirroring works: [x] PASS
3. Main-weapon rename/delete/visibility cascades to slaves: [x] PASS
4. Save/reload preserves slave chains: [x] PASS
5. In-game firing with the `.wepn` `setMiscValues` slave delay works; only the main weapon is bound in the `.ship`: [x] PASS
6. Direction verification, rendering, Local/Global toggle, and save/reload from the previous snapshot: [x] PASS
7. `Barrel` runtime behavior: [ ] NOT RUN (remains optional/unverified)

**Conclusion**: The Slave barrel workflow is user-verified end-to-end and accepted. No further development is required for the vanilla multi-barrel convention. `Barrel` remains the only unverified weapon-joint behavior.

---

SHA: `(working tree - multi-muzzle audit correction)`
Timestamp: `04/11/2026 15:33`
Test hod: `vgr_heavyfusionmissilelauncherturret.hod`, `vgr_heavyfusionmissilelauncherturretleft.hod`, `kus_defender.hod`; full HWRM root

**Goal**: Check whether `_MuzzleN` has real vanilla usage before removing the multi-muzzle feature.

### Full HWRM root scan

1. Files scanned: 870 HODs (`ship`, `subsystem`, `resource`, and other HWRM roots), parse failures: 0.
2. Files with muzzle joints: 135.
3. Muzzle-bearing assemblies: 158.
4. Files with `_MuzzleN` (N > 0): **2**.
5. Index pattern: `[0, 2, 3]` in both files.
6. Exact users:
    - `subsystem/vgr_heavyfusionmissilelauncherturret/vgr_heavyfusionmissilelauncherturret.hod` — `Weapon_MissileRight_Muzzle`, `_Muzzle2`, `_Muzzle3`, all parented to `_Latitude`.
    - `subsystem/vgr_heavyfusionmissilelauncherturretleft/vgr_heavyfusionmissilelauncherturretleft.hod` — `Weapon_MissileLeft_Muzzle`, `_Muzzle2`, `_Muzzle3`, all parented to `_Latitude`.
7. `kus_defender.hod` contains the string `Weapon_Gun2_Muzzle1`, but it is not present in the HIER joint list; not a real weapon joint.
8. Conclusion: `_MuzzleN` is real but rare; the earlier "zero `_MuzzleN`" claim came from the ship-only sweep. The multi-muzzle feature is retained.

### Code correction

1. `getWarnings` no longer warns about missing primary `_Muzzle` or non-contiguous numbering: [x] DONE
2. Required `Muzzle` check accepts any `_MuzzleN`: [x] DONE
3. Add Muzzle uses `max(existing index) + 1`, so `0,2,3` adds `4`: [x] DONE
4. Non-standard suffix and parenting warnings remain (Root allowed): [x] DONE
5. `npx tsc --noEmit`: [x] PASS
6. Helper test (`muzzleIndex` returns `0,2,3`; `nextMuzzleIndex` returns `4`; `muzzleName` returns `_Muzzle4`): [x] PASS

### Manual checks for the user

1. Open `vgr_heavyfusionmissilelauncherturret.hod`; confirm the weapon inspector lists `Muzzle`, `Muzzle2`, `Muzzle3` and no gap warning: [ ] NOT RUN
2. Add a muzzle to that chain; confirm it creates `_Muzzle4`: [ ] NOT RUN
3. Save/reload; confirm numbering survives: [ ] NOT RUN

---

SHA: `98b6658`
Timestamp: `04/11/2026 16:25`
Test hod: `testing/acolyte/smt_fta_acolyte.hod` (material `page022`, shader `thruster`, five bound slots) or `testing/bst_mothership/bst_mothership.hod` (material `Bst_Mothership_Thruster`); vanilla `missile/tai_missile/tai_missile.hod` (material `Tai_Missile_Engine`) has all six slots for the full alias check

**Goal**: Verify that thruster STAT texture aliases survive a save and that the engine nozzle no longer falls back to white diffuse / black glow or a fake bump from the normal slot.

### Automated pre-verification (agent)

1. `cargo test --lib --manifest-path parser/Cargo.toml`: [x] PASS (43 tests, including canonical-alias, shared-binding, compact-layout, and auto-assign regression tests)
2. `cargo run --bin verify_lossless`: [x] PASS (all four fixtures reparse with identical structural counts; generated pebble_0/asteroid_3 bytes identical to the pre-change baseline; expected size deltas `136/-74546/-761130/-5336577`)
3. Vanilla `tai_missile.hod` load → `auto_assign_and_resize_textures` → save → reparse keeps the `thruster` material as `$diffuseOn,$diffuseOff,$glowOn,$glowOff,$team,$normal` with the matching `_DIFF/_DIFX/_GLOW/_GLOX/_TEAM/_NORM` values: [x] PASS
4. `testing/acolyte/smt_fta_acolyte.hod` load → auto-assign → save → reparse keeps all five aliases `$diffuseOn,$diffuseOff,$glowOn,$glowOff,$team` and preserves the intentionally shared DIFF/DIFX textures in GlowOff/Team instead of dropping them: [x] PASS

### Manual editor checks

1. Open `smt_fta_acolyte.hod`; Inspector → material `page022` shows the five slots the file actually binds (Diffuse On, Diffuse Off, Glow On, Glow Off, Team) with the expected textures; open vanilla `tai_missile.hod` to also see Normal: [x] PASS (user)
2. Save as `*_from_2.0_to_2.0.hod`; reopen the saved file and confirm the bound slots are unchanged and no slot gained another slot's texture: [x] PASS (user)
3. Inspect the saved STAT entries (`cargo run --bin dump_pool -- <saved.hod>`). For `smt_fta_acolyte.hod` the aliases must be `$diffuseOn`, `$diffuseOff`, `$glowOn`, `$glowOff`, `$team`; for vanilla `tai_missile.hod` they must be `$diffuseOn`, `$diffuseOff`, `$glowOn`, `$glowOff`, `$team`, `$normal`. No `$diffuse`, no under-`$glow`/`$normal` shifts, Team not dropped: [x] PASS (user)

### Manual in-game checks

1. Load the saved HOD in game; thruster on-state diffuse matches the authored texture (not `default_white`): [x] PASS (user)
2. Thruster glow on-state uses the authored glow map (not `default_black`): [x] PASS (user)
3. Off-state diffuse/glow (`_DIFX`/`_GLOX`) appear when the engine is inactive: [x] PASS (user)
4. For the six-slot vanilla test HOD, the Normal slot shows the authored normal map, with no fake bump from the glow texture: [x] PASS (user)
5. No crash on load and the ship renders normally: [x] PASS (user)

**User verification**: PASS — user reported the thruster fix works fine.

---

SHA: `(working tree - engine glow save + glow OBJ dialog)`
Timestamp: `05/11/2026 13:22`
Test hod: `kus_destroyer` (6 EngineGlows), `kus_targetdrone` (2 EngineShapes + 2 EngineBurns), `hgn_destroyer.hod` (thruster `main_engine`, 5-param)

**Goal**: Verify that saving no longer deletes Engine Glow containers/mesh streams or Engine Shapes, that the Engine Glow OBJ import picker opens, and that thruster aliases stay canonical.

### Automated pre-verification (agent)

1. `cargo test --lib --manifest-path parser/Cargo.toml`: [x] PASS (43 tests)
2. `npm run build`: [x] PASS (Vite chunk-size warnings only)
3. `cargo run --bin verify_lossless`: [x] PASS (all reparse checks pass; size deltas byte-identical to baseline `136/-74546/-761130/-5336577`, so glow-less fixtures are unaffected)
4. `kus_destroyer.hod` load → `generate_v2_from_model` → reparse keeps 6/6 `engine_glows` with 6 `FORM GLOW` in DTRM (was 0/6 before fix): [x] PASS
5. `kus_targetdrone.hod` load → save → reparse keeps 2/2 `engine_shapes` (`ETSH`) + 2/2 `engine_burns`: [x] PASS
6. `hgn_destroyer.hod` (`main_engine` on-disk `$diffuse/$glow/$normal/$glowOff/$normal`) saves as `$diffuseOn/$diffuseOff/$glowOn/$glowOff/$normal`; 6-slot `kus_targetdrone` keeps `$team`: [x] PASS (issue #5 already fixed by `98b6658`)
7. `validate_hod` on regenerated glow output: [x] PASS (0 errors)
8. PR checks: PR #3 (global face-index offset) rejected — 150-file sweep zero OOB, `kus_destroyer` Part 1 local `[0..]` would spike-ball under the proposal; PR #4 (DOCK names) not merged — unverified semantics: [x] DONE

### Manual editor checks

1. Open `kus_destroyer.hod`; Hierarchy lists 6 Engine Glows; save, reload, confirm all 6 glows and their meshes survive: [ ] NOT RUN (user)
2. Open `kus_targetdrone.hod`; confirm Engine Shapes/Burns survive save/reload: [ ] NOT RUN (user)
3. Engine Glow inspector → Import OBJ; confirm the file picker opens (was `Failed to import Engine Glow OBJ` before the `load_text_file` fix): [ ] NOT RUN (user)
4. Open `hgn_destroyer.hod`; thruster material shows Diffuse On/Off, Glow On/Off, Normal with correct textures; save, reopen, confirm no slot shift: [ ] NOT RUN (user)

### Manual in-game checks

1. Load saved `kus_destroyer` in game; engine glow renders (not missing): [ ] NOT RUN (user)
2. Load saved thruster HOD; nozzle uses on/off diffuse/glow maps (no white/black fallback, no fake bump): [ ] NOT RUN (user)
3. No crash on load: [ ] NOT RUN (user)

---

SHA: `(working tree - latch point names + badge STAT/UV1)`
Timestamp: `14/11/2026`
Test hod: `testing/hgn_destroyer/hgn_destroyer.hod` (vanilla; `.ship` latch lists `SalCap`/`CapCap`/`RepCap`; `badge`/`badge2` materials), `testing/hgn_destroyer/hgn_destroyer-saved.hod` (v1.2.16 save, broken)

**Goal**: Verify that saved HODs keep engine-resolvable latch joint names (`RepairPoint0Heading`, not `RepairPoint0_Heading`) and keep badge materials usable (4 STAT texture params, uv1 data, BMSH v1401).

### Automated pre-verification (agent)

1. `cargo test --manifest-path parser/Cargo.toml`: [x] PASS (48 tests)
2. `npm run build`: [x] PASS (Vite chunk-size warning only)
3. `distrobox enter mesa-dev -- cargo check --manifest-path src-tauri/Cargo.toml`: [x] PASS
4. `cargo run --bin verify_lossless`: [x] PASS (all reparse counts identical; deltas `136/-74546/-761139/-5336579` vs HEAD `136/-74546/-761130/-5336577`, explained by latch name migration on `ter_fenris` (-9) and `asteroid_3` `Latch3*` kept (-2))
5. `hgn_destroyer.hod` load (`parse_with_external` + `auto_assign_and_resize_textures`) → `generate_v2_from_model` → reparse: latch joints `RepairPoint0Heading/Left/Up` unchanged; `badge`/`badge2` STAT `$diffuse/$glow/$team/$normal` (was `$diffuse` only); nested BMSH `0x579` (was `0x578`); 15/15 parts keep mask `0x601B` and identical (pos, uv0, uv1) sets: [x] PASS

### Manual editor checks

1. Open vanilla `hgn_destroyer.hod`; Hierarchy shows `RepairPoint0..3`, `SalvagePoint1..4`, `CapturePoint0..1` as complete point groups (no missing Heading/Left/Up warning): [ ] NOT RUN (user)
2. Add Node → Repair Point; created children are `RepairPointNHeading/Left/Up`: [ ] NOT RUN (user)
3. Badge material inspector shows Diffuse/Glow/Team/Normal assigned: [ ] NOT RUN (user)

### Manual in-game checks

1. Save vanilla `hgn_destroyer.hod` from the editor; load in game; repair ships latch onto the destroyer (RepCap): [x] PASS (user, 14/11/2026: "both confirmed fixed in game")
2. Salvage/capture latching on the saved destroyer works: [ ] NOT RUN (user)
3. Team badge is visible on the destroyer hull at the vanilla location: [x] PASS (user, 14/11/2026)
4. No crash on load; hull textures unchanged: [ ] NOT RUN (user)

---

Timestamp: `14/11/2026` (performance)
Test hod: `testing/hgn_destroyer/hgn_destroyer.hod`, a mothership HOD (both loaded as JSON into a mocked-Tauri production bundle)

**Goal**: Verify viewport/hierarchy visibility toggles, selection and transform commits no longer stall the UI, and that tree/visibility behavior is unchanged.

### Automated pre-verification (agent)

1. `npx tsc --noEmit` and `npm run build`: [x] PASS
2. Headless Chromium long-task measurement (before → after), destroyer: layer/eye toggles ~250–330 ms → 0 ms; transform commit 248 ms → 0 ms; IPC per toggle 114 → 0: [x] PASS
3. Same, mothership: every action ~940–980 ms → 0 ms long tasks; IPC per toggle 217 → 0: [x] PASS
4. Hierarchy tree row text (with depth) diffed against a HEAD build for both models: identical: [x] PASS
5. Collision Hulls layer off/on screenshots: hull hidden, then restored: [x] PASS
6. `renameWeaponFamilyName`/`renameAssemblyMember`: `RepairPoint0Heading` → `RepairPoint7Heading`, `Weapon_Gun0Slave1_Rest` → `Weapon_BigSlave1_Rest`, `RepairPoint01Heading` untouched: [x] PASS

### Manual editor checks

1. Toggle Viewport Layers and hierarchy eye icons on a large ship; viewport updates immediately without textures reloading: [ ] NOT RUN (user)
2. Drag translate/rotate gizmo on a joint; release commits without a multi-second stall; hidden nodes cannot be gizmo-selected: [ ] NOT RUN (user)
3. Rename a Repair Point group from the Inspector; `Heading/Left/Up` children follow the new name: [ ] NOT RUN (user)
4. Animation playback still animates joints/meshes/dock points: [ ] NOT RUN (user)

---

Timestamp: `25/11/2026` (SCAR battle-scar mesh regenerated on save, GitHub issue #8)
Test hod: vanilla `hgn_destroyer.hod` (has a SCAR chunk; `testing/hgn_destroyer` is an older re-save without one)

**Goal**: Verify that saving from the editor keeps the SCAR chunk AND its POOL arrays valid, i.e. the engine still loads the ship and battle scars still work.

### Automated pre-verification (agent)

1. `cargo test --release --test scar_vanilla` (regenerated SCAR vs vanilla `hgn_destroyer`: names, bbox, counts, grid, cell lists, pool tails byte-identical; UI JSON-round-trip save emits SCAR after COLD; multi-SCAR `ter_elysium` keeps all 3): [x] PASS (3 passed)
2. Sweep over all vanilla HODs + FSFC mod ships: 651 SCAR chunks, 645 regenerate identically, 6 are part-subset SCARs (`vgr_carrier`, `kus_carrier`, `hgn_mothership` x2, `shi_rakshasa`, `vgr_lancefighter`): [x] PASS (known exceptions)
3. `cargo run --bin verify_lossless`: all re-parse; diffs Pebble +136, Elysium +18356 (3 SCARs now regenerated), Fenris -761139, Asteroid -5336579, DAE 140254 B: [x] PASS
4. `cargo test --lib` (48) and `npm run build`: [x] PASS

### Manual in-game checks

1. Open vanilla `hgn_destroyer.hod`, save it, load it in game; no crash on load: [ ] NOT RUN (user)
2. Damage the saved destroyer; battle-scar decals still appear on the hull: [ ] NOT RUN (user)
3. Repeat with a ship whose SCAR is not on the largest mesh (`tai_researchstation`, `hgn_mothership`) and a multi-SCAR mod ship (`ter_elysium`): [ ] NOT RUN (user)

---

Timestamp: `26/11/2026` (SCAR follow-up: collision vertices 16 B -> 12 B in the mesh pool)
Test hod: `hgn_assaultfrigate` (resaved by the user: SCAR decals visible but not following the hull, i.e. read from a shifted pool offset)

### Automated pre-verification (agent)

1. `cargo test --release`: lib 48 + `scar_vanilla` 3, including a check that the 12-byte COLD vertices directly precede the SCAR arrays in the saved mesh pool: [x] PASS
2. `verify_lossless`: Pebble +136, Elysium +18356, Fenris -761139, Asteroid -5336580, DAE 140254 B, all re-parse: [x] PASS

### Manual in-game checks

1. Re-save vanilla `hgn_assaultfrigate.hod`, load in game, damage it; battle-scar decals follow the hull correctly: [ ] NOT RUN (user)
2. Collision/repair/latching still behave (collision vertex layout changed): [ ] NOT RUN (user)

---

Timestamp: `26/11/2026` (collision: real COLD mesh from the pool + KDOP from LOD0 bbox)
Test hod: `ter_orion` (original `HWRM_FSFC/source/ship/ter_orion/ter_orion.hod`; do NOT use `ter_orion_resaved.hod`, it was saved by the older build), `hgn_assaultfrigate`

### Automated pre-verification (agent)

1. `cargo test --release` (`collision_pool`: real COLD mesh read from the pool, round-trips, KDOP min/max == vanilla; `scar_vanilla` 3; lib 48): [x] PASS
2. Old-build resave `ter_orion_resaved.hod` is detected (validation warning) and falls back to the KDOP hull instead of loading garbage: [x] PASS
3. `verify_lossless`: unchanged diffs (+136 / +18356 / -761139 / -5336580, DAE 140254 B): [x] PASS

### Manual in-game checks

1. Open the original `ter_orion.hod`, check the Collision Hulls layer now shows the detailed hull (448 vertices), save, load in game: no crash: [ ] NOT RUN (user)
2. Fire weapons at the sides of the resaved orion: shots hit the visible hull: [ ] NOT RUN (user)
3. Battle-scar decals still follow the hull (SCAR after COLD, both from the same pool order): [ ] NOT RUN (user)

## 2026-11-26 - Tight collision generation (verified in game by the user)
- Automated: `cargo test --manifest-path parser/Cargo.toml` (50 lib, 1 collision_pool, 3 scar_vanilla pass), `verify_lossless` deltas unchanged, `npm run build` passes. Comparison against 288 vanilla ships: median collision volume ratio 0.98, bbox ratio 1.00.
- In-game (user, 2026-11-26): all checks passed: regenerated/resaved ter_orion and a large ship (shots hit the visible hull, no crash), frigate scars follow the hull, scar decals on tai_researchstation/ter_elysium.

## 2026-11-26 - Engine glow preview (verified by the user)
- Viewer: glows ignore joint HIER bounds as scale, use the retail-like faint additive shell (30-unit fade), and orient with the nozzle's HIER triple as a second rotation. User confirmed engine glows now look correct (vgr_battlecruiser, no longer oversized or pointing toward the bow).

## 2026-11-26 - HIER bounds as rotation (user feedback)
- `hgn_attackbomber`: wing weapon pods now match the game (verified by the user). `vgr_probe_prox`: correct at rest, but the lower fins stretched during the Open animation (fixed in the follow-up commit; awaiting re-test).


## 2026-11-26 - MAD writer channel set (vgr_probe_prox fins)
- Automated: parser unit test `mad_writer_skips_channels_equal_to_joint_rest_value`; probe on the pristine original `vgr_probe_prox` writes the same channel set as the original MAD.
- In game: load the ORIGINAL `vgr_probe_prox.hod`, save, play Open/Close: lower fins rotate like the original instead of pointing down: [x] PASSED (user, 2026-11-26: "it all seems correct now")

## 2026-11-26 - Engine shape editor and trail simulation
- Automated: `npx tsc --noEmit`, `npm run build`; headless esbuild+node run of `EngineTrailSim` (straight flight ribbon length = speed x linger, half width = diameter x min dimension, weave stays finite).
- In app (user): select an engine shape on a small craft (e.g. `hgn_scout`, whose HOD has `EngineShape1` with four points): outline/markers/circle appear at the nozzle instead of triangles: [ ] NOT RUN (user)
- Edit a point / generate a polygon / scale to min dimension, save and reload: points persist (ETSH count = point count): [ ] NOT RUN (user)
- Enable "Engine Trail Simulation" (Layers panel or shape inspector): ribbons stream behind the nozzles; straight and weave modes; width follows diameter x min dimension: [ ] NOT RUN (user)
- Add Engine Shape on `EngineNozzle2` creates `EngineShape2` with 4 points: [ ] NOT RUN (user)

## 2026-11-26 - Engine shape point dragging and wheel inputs
- Automated: `npx tsc --noEmit`, `npm run build`; headless node check of `refreshShapeGroupGeometry`/`setShapePointHighlight` (outline, circle radius = min dimension, selection marker follow the dragged handle).
- Select an engine shape, click one of its points in the viewport: white ring, gizmo on the point, table row highlighted: [ ] NOT RUN (user)
- Drag the point: outline and circle follow live; release commits (inspector values change, Ctrl+Z undoes it): [ ] NOT RUN (user)
- Mouse wheel over any number box in the engine shape inspector changes the value (Shift x10, Alt x0.1): [ ] NOT RUN (user)
