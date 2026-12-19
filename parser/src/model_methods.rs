use crate::math::*;
use crate::types::*;

const THRUSTER_SLOT_ALIASES: [&str; 6] = [
    "$diffuseOn",
    "$diffuseOff",
    "$glowOn",
    "$glowOff",
    "$team",
    "$normal",
];

/// Rebuild a thruster material's texture slots from its parsed type-5 aliases.
/// The STAT alias order is authoritative even when two slots intentionally
/// share one texture (e.g. Team reusing the DIFX map). Returns None when the
/// names are stale/invalid or the texture list does not line up, in which case
/// the caller falls back to filename-role matching.
fn canonical_thruster_texture_maps(mat: &HODMaterial) -> Option<Vec<String>> {
    let parameter_names: Vec<&str> = mat
        .params
        .iter()
        .filter(|param| param.param_type == 5)
        .map(|param| param.name.as_str())
        .collect();
    if parameter_names.is_empty() || parameter_names.len() != mat.texture_maps.len() {
        return None;
    }

    let mut mapped = vec![String::new(); THRUSTER_SLOT_ALIASES.len()];
    let mut previous_index: Option<usize> = None;
    for (name, texture_name) in parameter_names
        .iter()
        .zip(mat.texture_maps.iter())
    {
        let index = THRUSTER_SLOT_ALIASES
            .iter()
            .position(|alias| alias == name)?;
        if previous_index.map_or(false, |previous| index <= previous) {
            return None;
        }
        previous_index = Some(index);
        mapped[index] = texture_name.clone();
    }
    Some(mapped)
}

pub fn normalize_collision_meshes(model: &mut HODModel) {
    if model.collision_meshes.is_empty() {
        return;
    }

    model.collision_meshes.truncate(1);
    let collision = &mut model.collision_meshes[0];
    collision.name = "Root".to_string();
    collision.mesh.name = "CollisionMesh".to_string();
    collision.mesh.parent_name = "Root".to_string();
}

impl HODModel {
    pub fn auto_repair_assembly_names(&mut self) {
        let mut renames: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();
        // Weapon/hardpoint assemblies use `_Position`/`_Direction`/`_Rest`.
        // Latch points (CapturePoint/RepairPoint/SalvagePoint, any name passed
        // to loadLatchPointList) are the opposite: the engine resolves
        // `<base>Heading`/`<base>Left`/`<base>Up` with NO underscore, and no
        // vanilla HOD has `_Heading`/`_Left`/`_Up`. Inserting the underscore
        // there made the game ignore every repair/salvage/capture point.
        let suffixes = ["Position", "Direction", "Rest"];
        let latch_suffixes = ["Heading", "Left", "Up"];
        let joint_names: std::collections::HashSet<String> =
            self.joints.iter().map(|j| j.name.to_lowercase()).collect();

        for joint in &self.joints {
            let name = &joint.name;
            // Undo the underscore older editor builds wrote on latch children.
            // Only for joints parented to their own `<base>` joint, so weapon
            // turrets (`Weapon_X_Heading` under `Weapon_X_Position`) and
            // unrelated names are left alone.
            for suffix in &latch_suffixes {
                let underscored = format!("_{}", suffix);
                if !name.ends_with(&underscored) {
                    continue;
                }
                let base = &name[..name.len() - underscored.len()];
                let parent_is_base = joint
                    .parent_name
                    .as_deref()
                    .map_or(false, |parent| parent.eq_ignore_ascii_case(base));
                let fixed = format!("{}{}", base, suffix);
                if !base.is_empty()
                    && parent_is_base
                    && !base.to_lowercase().starts_with("weapon_")
                    && !joint_names.contains(&fixed.to_lowercase())
                {
                    renames.insert(name.clone(), fixed);
                }
            }
            for suffix in &suffixes {
                if name.ends_with(suffix) && !name.ends_with(&format!("_{}", suffix)) {
                    let base = &name[..name.len() - suffix.len()];
                    if !base.is_empty() && !base.ends_with('_') {
                        let new_name = format!("{}_{}", base, suffix);
                        renames.insert(name.clone(), new_name);
                    }
                }
            }
            if let Some(idx) = name.find("Muzzle") {
                if idx > 0 && name.as_bytes()[idx - 1] != b'_' {
                    let base = &name[..idx];
                    let suffix = &name[idx..];
                    if !base.is_empty() && !base.ends_with('_') {
                        let new_name = format!("{}_{}", base, suffix);
                        renames.insert(name.clone(), new_name);
                    }
                }
            }
        }

        if renames.is_empty() {
            return;
        }

        for joint in &mut self.joints {
            if let Some(new_name) = renames.get(&joint.name) {
                joint.name = new_name.clone();
            }
            if let Some(parent_name) = &joint.parent_name {
                if let Some(new_parent) = renames.get(parent_name) {
                    joint.parent_name = Some(new_parent.clone());
                }
            }
        }

        for mesh in &mut self.meshes {
            if let Some(new_name) = renames.get(&mesh.parent_name) {
                mesh.parent_name = new_name.clone();
            }
        }

        for marker in &mut self.markers {
            if let Some(new_parent) = renames.get(&marker.parent_joint) {
                marker.parent_joint = new_parent.clone();
            }
        }

        for dockpath in &mut self.dockpaths {
            if let Some(new_parent) = renames.get(&dockpath.parent_name) {
                dockpath.parent_name = new_parent.clone();
            }
        }

        for anim in &mut self.animations {
            for track in &mut anim.tracks {
                if let Some(new_name) = renames.get(&track.joint_name) {
                    track.joint_name = new_name.clone();
                }
            }
        }
    }

    pub fn convert_weapon_to_turret(&mut self, base_name: &str) -> Result<(), String> {
        let pos_name = format!("{}_Position", base_name);

        let pos_exists = self
            .joints
            .iter()
            .any(|j| j.name.eq_ignore_ascii_case(&pos_name));
        if !pos_exists {
            return Err("Weapon assembly missing _Position joint, cannot convert.".to_string());
        }

        let dir_name = format!("{}_Direction", base_name);
        let head_name = format!("{}_Heading", base_name);

        let mut has_heading = self
            .joints
            .iter()
            .any(|j| j.name.eq_ignore_ascii_case(&head_name));
        if !has_heading {
            // Rename _Direction to _Heading
            if let Some(dir_joint) = self
                .joints
                .iter_mut()
                .find(|j| j.name.eq_ignore_ascii_case(&dir_name))
            {
                dir_joint.name = head_name.clone();
                has_heading = true;
            }
        }

        if !has_heading {
            let new_heading = HODJoint {
                name: head_name.clone(),
                parent_name: Some(pos_name.clone()),
                local_transform: compose_transform_matrix(
                    Vector3 {
                        x: 0.0,
                        y: 0.0,
                        z: 5.0,
                    },
                    Vector3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Vector3 {
                        x: 1.0,
                        y: 1.0,
                        z: 1.0,
                    },
                ),
                position: None,
                rotation: None,
                scale: None,
            };
            self.joints.push(new_heading);
        }

        // Make sure any children that used Direction as parent now use Heading
        for joint in &mut self.joints {
            if let Some(parent) = &joint.parent_name {
                if parent.eq_ignore_ascii_case(&dir_name) {
                    joint.parent_name = Some(head_name.clone());
                }
            }
        }
        for mesh in &mut self.meshes {
            if mesh.parent_name.eq_ignore_ascii_case(&dir_name) {
                mesh.parent_name = head_name.clone();
            }
        }

        let muzzle_name = format!("{}_Muzzle", base_name);
        let has_muzzle = self
            .joints
            .iter()
            .any(|j| j.name.eq_ignore_ascii_case(&muzzle_name));
        if !has_muzzle {
            let new_muzzle = HODJoint {
                name: muzzle_name,
                parent_name: Some(head_name), // Parented to Heading
                local_transform: compose_transform_matrix(
                    Vector3 {
                        x: 0.0,
                        y: 0.0,
                        z: 5.0,
                    },
                    Vector3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Vector3 {
                        x: 1.0,
                        y: 1.0,
                        z: 1.0,
                    },
                ),
                position: None,
                rotation: None,
                scale: None,
            };
            self.joints.push(new_muzzle);
        }

        Ok(())
    }

    pub fn upgrade_v1_to_v2(&mut self) {
        if self.is_v2 {
            return;
        }

        // HOD 1.0 (VERS 1000) and HOD 2.0 (VERS 1001) both use meters.
        // We do NOT need to scale positions!
        // The only incompatibility is that HOD 2.0 uses joint scale vectors as gimbal limits.
        // HW2 Classic exported (1.0, 1.0, 1.0) for scale, which HWRM interprets as a 1.0 radian gimbal limit,
        // causing severe coordinate space distortion and rotation.

        for joint in &mut self.joints {
            // In HOD 2.0, the scale field acts as gimbal limits, not geometry scale.
            // Using (1,1,1) in HOD 2.0 causes the engine to rotate the ship sideways.
            joint.scale = Some(Vector3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            });

            // Recompose matrix with the zeroed scale
            if let (Some(ref pos), Some(ref rot), Some(ref scale)) =
                (&joint.position, &joint.rotation, &joint.scale)
            {
                joint.local_transform =
                    compose_transform_matrix(pos.clone(), rot.clone(), scale.clone());
            }
        }

        self.orient_classic_engine_nozzles();
        self.convert_classic_badges();
        self.is_v2 = true;
    }

    /// HW2 Classic engine glow shells extend along the nozzle's local +z with a plain
    /// nozzle matrix, while HWRM expects the shell (+z) to leave through the stern and
    /// stores a (pi, 0, pi) HIER bounds triple on those nozzles (hgn_battlecruiser:
    /// classic EngineNozzle1 rot 0 / bounds 0, retail HWRM bounds (pi, 0, pi), identical
    /// LOD1/LOD2 glow meshes). Converted unchanged the glows point into the hull. So for
    /// every nozzle whose glow shells point toward the bow in ship space (+z; the stern
    /// is -z), add the (pi, 0, pi) bounds. Decided per nozzle from the data, because
    /// retail small craft keep zero bounds.
    pub fn orient_classic_engine_nozzles(&mut self) {
        use std::collections::HashMap;
        if self.engine_glows.is_empty() {
            return;
        }
        let by_name: HashMap<String, usize> = self
            .joints
            .iter()
            .enumerate()
            .map(|(i, j)| (j.name.clone(), i))
            .collect();

        // Row-vector convention: global = local * parent_global.
        let mul = |a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]| {
            let mut r = [[0.0f32; 4]; 4];
            for i in 0..4 {
                for j in 0..4 {
                    r[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
                }
            }
            r
        };
        let global = |start: usize| -> [[f32; 4]; 4] {
            let mut m = self.joints[start].local_transform.m;
            let mut cur = start;
            let mut guard = 0;
            while let Some(parent) = self.joints[cur].parent_name.as_ref().and_then(|p| by_name.get(p)) {
                cur = *parent;
                m = mul(&m, &self.joints[cur].local_transform.m);
                guard += 1;
                if guard > 256 {
                    break;
                }
            }
            m
        };

        // Mean shell direction per parent joint (LOD0..2 glows of one nozzle share it).
        let mut dirs: HashMap<usize, f32> = HashMap::new();
        for glow in &self.engine_glows {
            let Some(&ji) = by_name.get(&glow.parent_name) else { continue };
            let (mut c, mut n) = ([0.0f32; 3], 0.0f32);
            for part in &glow.mesh.parts {
                for v in &part.vertices {
                    c[0] += v.position.x;
                    c[1] += v.position.y;
                    c[2] += v.position.z;
                    n += 1.0;
                }
            }
            if n == 0.0 {
                continue;
            }
            let c = [c[0] / n, c[1] / n, c[2] / n];
            let g = global(ji);
            // World-space z of the local centroid direction (rotation part only).
            let world_z = c[0] * g[0][2] + c[1] * g[1][2] + c[2] * g[2][2];
            *dirs.entry(ji).or_insert(0.0) += world_z;
        }

        for (ji, world_z) in dirs {
            if world_z <= 0.0 {
                continue;
            }
            let joint = &mut self.joints[ji];
            let pos = joint.position.clone().unwrap_or(Vector3 { x: 0.0, y: 0.0, z: 0.0 });
            let rot = joint.rotation.clone().unwrap_or(Vector3 { x: 0.0, y: 0.0, z: 0.0 });
            let bounds = Vector3 { x: std::f32::consts::PI, y: 0.0, z: std::f32::consts::PI };
            joint.local_transform = compose_joint_matrix(pos, rot, bounds.clone());
            joint.scale = Some(bounds);
        }
    }

    /// HW2 Classic badge quads carry their own mask/diffuse/glow textures and UV0 in
    /// `u in [1, 2)` over that badge image. HWRM badges are different: the `badge`
    /// material reuses the host ship's textures (KB section 7), UV0 addresses the hull
    /// texture under the badge and UV1 (vertex mask 0x10) is the decal UV. Retail check on
    /// hgn_battlecruiser: identical quad positions, retail UV1 = classic UV0 normalised
    /// to 0..1. Converted unchanged, the quad drew the classic badge textures in the HWRM
    /// DIFF/GLOW/TEAM slots (a yellow square in the team preview).
    ///
    /// For each classic badge part: UV1 = classic UV0 normalised over the part, UV0 =
    /// hull UV at the closest point on the host ship material's triangles in the same
    /// mesh, and the badge material takes over the host material's texture bindings.
    pub fn convert_classic_badges(&mut self) {
        let badge_mats: Vec<usize> = self
            .materials
            .iter()
            .enumerate()
            .filter(|(_, m)| m.shader_name.eq_ignore_ascii_case("badge"))
            .map(|(i, _)| i)
            .collect();
        if badge_mats.is_empty() {
            return;
        }

        let mut host_of: Vec<(usize, usize)> = Vec::new(); // (badge material, host material)
        for mi in 0..self.meshes.len() {
            // Host = the ship-shader material with the most vertices in this mesh.
            let mut counts: Vec<(usize, usize)> = Vec::new();
            for part in &self.meshes[mi].parts {
                if self.materials.get(part.material_index).map_or(false, |m| m.shader_name.eq_ignore_ascii_case("ship")) {
                    match counts.iter_mut().find(|(m, _)| *m == part.material_index) {
                        Some(c) => c.1 += part.vertices.len(),
                        None => counts.push((part.material_index, part.vertices.len())),
                    }
                }
            }
            let Some(&(host, _)) = counts.iter().max_by_key(|(_, n)| *n) else { continue };

            // Hull triangles (position, uv) of the host material.
            let mut tris: Vec<([[f32; 3]; 3], [[f32; 2]; 3])> = Vec::new();
            for part in &self.meshes[mi].parts {
                if part.material_index != host {
                    continue;
                }
                for t in part.indices.chunks(3) {
                    if t.len() < 3 {
                        continue;
                    }
                    let vs: Vec<&HODVertex> = t.iter().filter_map(|&i| part.vertices.get(i as usize)).collect();
                    if vs.len() < 3 || vs.iter().any(|v| v.uv.is_none()) {
                        continue;
                    }
                    let pos = |v: &HODVertex| [v.position.x, v.position.y, v.position.z];
                    let uv = |v: &HODVertex| {
                        let u = v.uv.as_ref().unwrap();
                        [u.u, u.v]
                    };
                    tris.push(([pos(vs[0]), pos(vs[1]), pos(vs[2])], [uv(vs[0]), uv(vs[1]), uv(vs[2])]));
                }
            }
            if tris.is_empty() {
                continue;
            }

            for pi in 0..self.meshes[mi].parts.len() {
                let part = &mut self.meshes[mi].parts[pi];
                if !badge_mats.contains(&part.material_index) || part.vertices.iter().any(|v| v.uv1.is_some()) {
                    continue;
                }
                // Classic badge UVs live outside the hull's 0..1 range (u in [1, 2)).
                if !part.vertices.iter().all(|v| v.uv.as_ref().map_or(false, |u| u.u >= 0.9)) {
                    continue;
                }
                let (mut u0, mut u1, mut v0, mut v1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
                for v in &part.vertices {
                    let u = v.uv.as_ref().unwrap();
                    u0 = u0.min(u.u);
                    u1 = u1.max(u.u);
                    v0 = v0.min(u.v);
                    v1 = v1.max(u.v);
                }
                let (du, dv) = ((u1 - u0).max(1e-6), (v1 - v0).max(1e-6));
                for v in &mut part.vertices {
                    let old = v.uv.clone().unwrap();
                    v.uv1 = Some(Vector2 { u: (old.u - u0) / du, v: (old.v - v0) / dv });
                    let p = [v.position.x, v.position.y, v.position.z];
                    let mut best = (f32::MAX, [0.0f32; 2]);
                    for (tp, tuv) in &tris {
                        let (d2, bary) = closest_point_on_triangle(p, tp);
                        if d2 < best.0 {
                            best = (
                                d2,
                                [
                                    bary[0] * tuv[0][0] + bary[1] * tuv[1][0] + bary[2] * tuv[2][0],
                                    bary[0] * tuv[0][1] + bary[1] * tuv[1][1] + bary[2] * tuv[2][1],
                                ],
                            );
                        }
                    }
                    v.uv = Some(Vector2 { u: best.1[0], v: best.1[1] });
                }
                part.vertex_mask |= 0x10;
                let badge_mat = part.material_index;
                if !host_of.contains(&(badge_mat, host)) {
                    host_of.push((badge_mat, host));
                }
            }
        }

        let mut dropped: Vec<String> = Vec::new();
        for (badge, host) in host_of {
            let host_maps = self.materials[host].texture_maps.clone();
            let host_params = self.materials[host].params.clone();
            dropped.extend(self.materials[badge].texture_maps.iter().filter(|t| !t.is_empty()).cloned());
            self.materials[badge].texture_maps = host_maps;
            self.materials[badge].params = host_params;
        }
        // Classic badge images that nothing references any more.
        let still_used: Vec<String> = self
            .materials
            .iter()
            .flat_map(|m| m.texture_maps.iter().map(|t| t.to_lowercase()))
            .collect();
        self.textures.retain(|t| {
            !dropped.iter().any(|d| d.eq_ignore_ascii_case(&t.name)) || still_used.contains(&t.name.to_lowercase())
        });
    }

    pub fn clean_hierarchy(&mut self) {
        // Special prefixes that shouldn't have arbitrary children
        let special_prefixes = ["NAVL[", "BURN[", "MARK[", "MULT[", "COL[", "SHAP[", "GLOW["];

        // Loop multiple times in case of deep invalid nesting
        let mut changed = true;
        while changed {
            changed = false;
            let mut updates = Vec::new(); // (child_idx, new_parent_name, new_transform)

            for (i, joint) in self.joints.iter().enumerate() {
                if let Some(parent_name) = &joint.parent_name {
                    // Check if parent name indicates a special node
                    let is_invalid_parent = special_prefixes
                        .iter()
                        .any(|&p| parent_name.starts_with(p) || parent_name == &p[..p.len() - 1]);

                    // Flame joints are allowed under BURN
                    let is_allowed_flame =
                        parent_name.starts_with("BURN[") && joint.name.starts_with("Flame[");

                    if is_invalid_parent && !is_allowed_flame {
                        // Find the parent joint to extract its transform and its parent
                        if let Some(parent_joint) =
                            self.joints.iter().find(|j| j.name == *parent_name)
                        {
                            let new_parent_name = parent_joint.parent_name.clone();
                            // Multiply parent's local transform by child's local transform
                            // In Homeworld matrices, transform = parent * child
                            let p_mat = &parent_joint.local_transform.m;
                            let c_mat = &joint.local_transform.m;

                            let mut new_transform = Matrix4 { m: [[0.0; 4]; 4] };
                            for r in 0..4 {
                                for c in 0..4 {
                                    new_transform.m[r][c] = p_mat[r][0] * c_mat[0][c]
                                        + p_mat[r][1] * c_mat[1][c]
                                        + p_mat[r][2] * c_mat[2][c]
                                        + p_mat[r][3] * c_mat[3][c];
                                }
                            }

                            updates.push((i, new_parent_name, new_transform));
                            changed = true;
                        }
                    }
                }
            }

            // Apply updates
            for (idx, new_parent, new_transform) in updates {
                self.joints[idx].parent_name = new_parent;
                self.joints[idx].local_transform = new_transform.clone();
                // Update stored position/rotation/scale to match the cleaned transform
                let (pos, rot, scale) = decompose_matrix(new_transform);
                self.joints[idx].position = Some(pos);
                self.joints[idx].rotation = Some(rot);
                self.joints[idx].scale = Some(scale);
            }

            // --- FUNCTIONAL NODES CLEANUP ---
            // If any functional node has its parent_name pointing to a special endpoint, we un-nest it.
            // Functional nodes do not carry a full hierarchical local_transform matrix to adapt in the same way,
            // they simply inherit their parent's absolute space.

            let mut check_and_update = |parent_name_ref: &mut String| {
                if special_prefixes.iter().any(|&p| {
                    parent_name_ref.starts_with(p) || parent_name_ref == &p[..p.len() - 1]
                }) {
                    if let Some(parent_joint) =
                        self.joints.iter().find(|j| &j.name == parent_name_ref)
                    {
                        if let Some(new_p) = &parent_joint.parent_name {
                            *parent_name_ref = new_p.clone();
                            changed = true;
                        }
                    }
                }
            };

            for burn in &mut self.engine_burns {
                check_and_update(&mut burn.parent_name);
            }
            for glow in &mut self.engine_glows {
                check_and_update(&mut glow.parent_name);
            }
            for shape in &mut self.engine_shapes {
                check_and_update(&mut shape.parent_name);
            }
            for path in &mut self.dockpaths {
                check_and_update(&mut path.parent_name);
            }
            for mesh in &mut self.meshes {
                check_and_update(&mut mesh.parent_name);
            }
            for marker in &mut self.markers {
                check_and_update(&mut marker.parent_joint);
            }
        }

        // Remove self-parented identity joints that duplicate a real joint name.
        // These are NavLight endpoint artifacts in some HOD 2.0 files (e.g., EngineNozzle1-4).
        let mut names_with_real_joint = std::collections::HashSet::new();
        for joint in &self.joints {
            let is_self_parented = joint.parent_name.as_deref() == Some(&joint.name);
            if !is_self_parented {
                names_with_real_joint.insert(joint.name.clone());
            }
        }
        self.joints.retain(|j| {
            let is_self_parented = j.parent_name.as_deref() == Some(&j.name);
            if is_self_parented && names_with_real_joint.contains(&j.name) {
                println!(
                    "[RUST] clean_hierarchy: Removing duplicate self-parented joint '{}'",
                    j.name
                );
                return false;
            }
            true
        });
    }

    pub fn deduplicate_names(&mut self) {
        use std::collections::HashMap;

        let mut joint_names = HashMap::new();
        let mut renames = HashMap::new(); // Old Name -> New Name

        // First pass: Rename duplicate joints
        for joint in &mut self.joints {
            let count = joint_names.entry(joint.name.clone()).or_insert(0);
            *count += 1;
            if *count > 1 {
                let new_name = format!("{}_{}", joint.name, count);
                renames.insert(joint.name.clone(), new_name.clone());
                println!(
                    "[RUST] WARNING: Duplicate joint name '{}' found. Renamed to '{}'.",
                    joint.name, new_name
                );
                joint.name = new_name;
            }
        }

        let mut mesh_names = HashMap::new();
        for mesh in &mut self.meshes {
            // Use (name, lod) as key — LOD variants with the same name
            // are not duplicates, they're separate LODs of the same mesh.
            let key = format!("{}_{}", mesh.name, mesh.lod);
            let count = mesh_names.entry(key).or_insert(0);
            *count += 1;
            if *count > 1 {
                let new_name = format!("{}_{}", mesh.name, count);
                println!(
                    "[RUST] WARNING: Duplicate mesh name '{}' lod {} found. Renamed to '{}'.",
                    mesh.name, mesh.lod, new_name
                );
                mesh.name = new_name;
            }
        }
    }

    pub fn auto_assign_and_resize_textures(&mut self) {
        use base64::{engine::general_purpose, Engine as _};
        use image::imageops::FilterType;
        use image::io::Reader as ImageReader;
        use std::collections::HashMap;
        use std::io::Cursor;

        let mut textures_by_name = HashMap::new();
        for t in &self.textures {
            let lower = t
                .name
                .to_lowercase()
                .replace(".tga", "")
                .replace(".png", "")
                .replace(".dds", "");
            textures_by_name.insert(lower, t.clone());
        }

        let mut updated_textures = Vec::new();
        let mut texture_names_used = Vec::new();

        for mat in &mut self.materials {
            let shader = mat.shader_name.to_lowercase();
            let mut expected_slots = vec![
                "Diffuse Map (DIFF)",
                "Glow Map (GLOW)",
                "Team Paint Map (TEAM)",
                "Normal Map (NORM)",
            ];

            // `badge` is the ship shader plus a decal pass: the badge image
            // comes from the player's team colour at runtime, never from the
            // HOD; its colour is also scaled by the hull diffuse luminance under
            // the patch (see badge.rs `badge_emblem_brightness`). It
            // needs the full ship slot set; trimming it to $diffuse made every
            // saved badge invisible in game. Keep these aligned with
            // `shader_slot_table` (serialize.rs) and `SHADER_SLOTS`
            // (src/texture_utils.ts). Vanilla sweep: 97 `badge` STATs use
            // $diffuse/$glow/$team/$normal; the one `badgeglow`
            // (kus_mothership) uses $diffuse/$spec/$glow/$team/$normal.
            if shader.contains("badgeglow") {
                expected_slots = vec![
                    "Diffuse Map (DIFF)",
                    "Specular Map (SPEC)",
                    "Glow Map (GLOW)",
                    "Team Paint Map (TEAM)",
                    "Normal Map (NORM)",
                ];
            } else if shader.contains("badge") {
                expected_slots = vec![
                    "Diffuse Map (DIFF)",
                    "Glow Map (GLOW)",
                    "Team Paint Map (TEAM)",
                    "Normal Map (NORM)",
                ];
            } else if shader.contains("thruster") {
                // Canonical STAT slot order: on-state diffuse, off-state
                // diffuse, on-state glow, off-state glow, team, normal.
                // Keep this aligned with `SHADER_SLOTS.thruster` in
                // `src/texture_utils.ts`; the Inspector indexes texture_maps
                // by this order and the exporter names by the same index.
                expected_slots = vec![
                    "Diffuse On (DIFF)",
                    "Diffuse Off (DIFX)",
                    "Glow On (GLOW)",
                    "Glow Off (GLOX)",
                    "Team Paint Map (TEAM)",
                    "Normal Map (NORM)",
                ];
            } else if shader.contains("ship") {
                expected_slots = vec![
                    "Diffuse Map (DIFF)",
                    "Glow Map (GLOW)",
                    "Team Paint Map (TEAM)",
                    "Normal Map (NORM)",
                    "Specular Map (SPEC)",
                ];
            } else if shader.contains("asteroid") {
                expected_slots = vec![
                    "Diffuse Map (DIFF)",
                    "Normal Map (NORM)",
                    "Specular Map (SPEC)",
                ];
            } else if shader.contains("cloud") || shader.contains("background") {
                expected_slots = vec!["Diffuse Map (DIFF)"];
            } else if shader.contains("resource") {
                expected_slots = vec![
                    "Diffuse Map (DIFF)",
                    "Glow Map (GLOW)",
                    "Normal Map (NORM)",
                    "Specular Map (SPEC)",
                ];
            }

            let canonical_thruster_maps = if shader.contains("thruster") {
                canonical_thruster_texture_maps(mat)
            } else {
                None
            };

            let mut mapped = Vec::new();
            let mut base_width = 0;
            let mut base_height = 0;

            for (idx, slot) in expected_slots.iter().enumerate() {
                let mut best_match = canonical_thruster_maps
                    .as_ref()
                    .and_then(|canonical| canonical.get(idx))
                    .cloned()
                    .unwrap_or_default();

                let is_match = |t_name: &str, s_name: &str| -> bool {
                    let mut tn = t_name.to_lowercase();
                    if tn.ends_with(".tga") {
                        tn.truncate(tn.len() - 4);
                    }
                    if tn.ends_with(".png") {
                        tn.truncate(tn.len() - 4);
                    }
                    if tn.ends_with(".dds") {
                        tn.truncate(tn.len() - 4);
                    }

                    // Off-state thruster roles must be matched before the
                    // generic DIFF/GLOW roles, otherwise `_DIFX`/`_GLOX`
                    // textures are never selected and the on-state texture
                    // is assigned twice.
                    if s_name.contains("DIFX")
                        && (tn.contains("_difx")
                            || tn.contains("difx")
                            || tn.contains("diff_off")
                            || tn.contains("diffoff"))
                    {
                        return true;
                    }
                    if s_name.contains("GLOX")
                        && (tn.contains("_glox")
                            || tn.contains("glox")
                            || tn.contains("glow_off")
                            || tn.contains("glowoff")
                            || tn.contains("glowx"))
                    {
                        return true;
                    }
                    if s_name.contains("GLOW")
                        && !tn.contains("glox")
                        && !tn.contains("glow_off")
                        && !tn.contains("glowoff")
                        && !tn.contains("glowx")
                        && (tn.contains("_glow") || tn.contains("glow"))
                    {
                        return true;
                    }
                    if s_name.contains("TEAM") && (tn.contains("_team") || tn.contains("team")) {
                        return true;
                    }
                    if s_name.contains("NORM") && (tn.contains("_norm") || tn.contains("norm")) {
                        return true;
                    }
                    if s_name.contains("SPEC") && (tn.contains("_spec") || tn.contains("spec")) {
                        return true;
                    }
                    if s_name.contains("DIFF")
                        && !tn.contains("difx")
                        && !tn.contains("diff_off")
                        && !tn.contains("diffoff")
                        && !tn.contains("glow")
                        && !tn.contains("team")
                        && !tn.contains("norm")
                        && !tn.contains("spec")
                    {
                        return true;
                    }
                    false
                };

                if canonical_thruster_maps.is_none() {
                    for t_name in &mat.texture_maps {
                        if is_match(t_name, slot) {
                            best_match = t_name.clone();
                            break;
                        }
                    }
                }

                if canonical_thruster_maps.is_none() && best_match.is_empty() {
                    let mut expected_suffix = "";
                    if slot.contains("DIFX") {
                        expected_suffix = "_difx";
                    }
                    if slot.contains("GLOX") {
                        expected_suffix = "_glox";
                    }
                    if slot.contains("GLOW") {
                        expected_suffix = "_glow";
                    }
                    if slot.contains("TEAM") {
                        expected_suffix = "_team";
                    }
                    if slot.contains("NORM") {
                        expected_suffix = "_norm";
                    }
                    if slot.contains("SPEC") {
                        expected_suffix = "_spec";
                    }
                    if slot.contains("DIFF") {
                        expected_suffix = "_diff";
                    }

                    if !expected_suffix.is_empty() {
                        let potential_name = format!("{}{}", mat.name, expected_suffix);
                        if textures_by_name.contains_key(&potential_name.to_lowercase()) {
                            best_match = textures_by_name[&potential_name.to_lowercase()]
                                .name
                                .clone();
                        }
                    }
                }

                // The STAT binding (`mat.texture_maps` is in STAT slot order) is
                // ground truth. Name matching only understands role suffixes, so
                // textures named after a PSD layer ("J5_EXPORT[6]DXT5") match no
                // slot but DIFF; without this fallback the GLOW binding of such a
                // file was silently dropped on load (and then on save). Do NOT
                // replace this with a bare name-based remap.
                if canonical_thruster_maps.is_none() && best_match.is_empty() {
                    if let Some(original) = mat.texture_maps.get(idx) {
                        if !original.is_empty() && !mapped.contains(original) {
                            best_match = original.clone();
                        }
                    }
                }

                mapped.push(best_match.clone());

                if !best_match.is_empty() {
                    let tn_lower = best_match
                        .to_lowercase()
                        .replace(".tga", "")
                        .replace(".png", "");
                    if let Some(tex) = textures_by_name.get(&tn_lower) {
                        if idx == 0 || (base_width == 0 && base_height == 0) {
                            base_width = tex.width;
                            base_height = tex.height;
                        }

                        let mut new_tex = tex.clone();
                        if (new_tex.width != base_width || new_tex.height != base_height)
                            && base_width > 0
                            && base_height > 0
                        {
                            println!(
                                "[RUST] Autofixing texture '{}' dimensions from {}x{} to {}x{}",
                                new_tex.name,
                                new_tex.width,
                                new_tex.height,
                                base_width,
                                base_height
                            );
                            if let Some(png_data) = &new_tex.png_data {
                                if let Ok(decoded) = general_purpose::STANDARD.decode(png_data) {
                                    if let Ok(img) = ImageReader::new(Cursor::new(decoded))
                                        .with_guessed_format()
                                        .unwrap()
                                        .decode()
                                    {
                                        let resized = img.resize_exact(
                                            base_width,
                                            base_height,
                                            FilterType::Lanczos3,
                                        );
                                        let mut out_bytes = Vec::new();
                                        if resized
                                            .write_to(
                                                &mut Cursor::new(&mut out_bytes),
                                                image::ImageFormat::Png,
                                            )
                                            .is_ok()
                                        {
                                            new_tex.png_data =
                                                Some(general_purpose::STANDARD.encode(&out_bytes));

                                            let prev_resized = img.resize_exact(
                                                128.min(base_width),
                                                128.min(base_height),
                                                FilterType::Lanczos3,
                                            );
                                            let mut prev_bytes = Vec::new();
                                            if prev_resized
                                                .write_to(
                                                    &mut Cursor::new(&mut prev_bytes),
                                                    image::ImageFormat::Png,
                                                )
                                                .is_ok()
                                            {
                                                new_tex.png_preview = Some(
                                                    general_purpose::STANDARD.encode(&prev_bytes),
                                                );
                                            }

                                            new_tex.width = base_width;
                                            new_tex.height = base_height;
                                        }
                                    }
                                }
                            }
                        }

                        if !texture_names_used.contains(&new_tex.name) {
                            texture_names_used.push(new_tex.name.clone());
                            updated_textures.push(new_tex);
                        }
                    }
                }
            }

            mat.texture_maps = mapped;
        }

        for t in &self.textures {
            if !texture_names_used.contains(&t.name) {
                updated_textures.push(t.clone());
            }
        }

        self.textures = updated_textures;
    }
}

/// Closest point on triangle `t` to `p` (Ericson, Real-Time Collision Detection 5.1.5).
/// Returns (squared distance, barycentric weights of the closest point).
pub(crate) fn closest_point_on_triangle(p: [f32; 3], t: &[[f32; 3]; 3]) -> (f32, [f32; 3]) {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (a, b, c) = (t[0], t[1], t[2]);
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    let bary = if d1 <= 0.0 && d2 <= 0.0 {
        [1.0, 0.0, 0.0]
    } else {
        let bp = sub(p, b);
        let (d3, d4) = (dot(ab, bp), dot(ac, bp));
        if d3 >= 0.0 && d4 <= d3 {
            [0.0, 1.0, 0.0]
        } else {
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
                let v = d1 / (d1 - d3);
                [1.0 - v, v, 0.0]
            } else {
                let cp = sub(p, c);
                let (d5, d6) = (dot(ab, cp), dot(ac, cp));
                if d6 >= 0.0 && d5 <= d6 {
                    [0.0, 0.0, 1.0]
                } else {
                    let vb = d5 * d2 - d1 * d6;
                    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
                        let w = d2 / (d2 - d6);
                        [1.0 - w, 0.0, w]
                    } else {
                        let va = d3 * d6 - d5 * d4;
                        if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
                            let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
                            [0.0, 1.0 - w, w]
                        } else {
                            let denom = 1.0 / (va + vb + vc);
                            let (v, w) = (vb * denom, vc * denom);
                            [1.0 - v - w, v, w]
                        }
                    }
                }
            }
        }
    };
    let q = [
        bary[0] * a[0] + bary[1] * b[0] + bary[2] * c[0],
        bary[0] * a[1] + bary[1] * b[1] + bary[2] * c[1],
        bary[0] * a[2] + bary[1] * b[2] + bary[2] * c[2],
    ];
    let d = sub(p, q);
    (dot(d, d), bary)
}

/// Group stem for a generated team texture: the diffuse texture's name without
/// its compression suffix, `[n]` layer selector or role suffix.
fn team_texture_base_name(diffuse_name: &str, format: &str, fallback: &str) -> String {
    let mut stem = diffuse_name.trim();
    for ext in [".tga", ".png", ".dds"] {
        if stem.to_lowercase().ends_with(ext) {
            stem = &stem[..stem.len() - ext.len()];
        }
    }
    let upper = stem.to_uppercase();
    for fmt in [format, "DXT1", "DXT3", "DXT5"] {
        if upper.ends_with(fmt) {
            stem = &stem[..stem.len() - fmt.len()];
            break;
        }
    }
    if stem.ends_with(']') {
        if let Some(i) = stem.rfind('[') {
            stem = &stem[..i];
        }
    }
    let upper = stem.to_uppercase();
    for role in ["_DIFF", "_DIFX", "_GLOW", "_GLOX", "_SPEC", "_NORM", "_TEAM"] {
        if upper.ends_with(role) {
            stem = &stem[..stem.len() - role.len()];
            break;
        }
    }
    if stem.is_empty() {
        fallback.to_string()
    } else {
        stem.to_string()
    }
}

/// Result of [`HODModel::generate_team_textures_from_alpha`].
#[derive(Debug, Default, Clone)]
pub struct TeamTextureReport {
    /// Names of the generated `_TEAM` textures.
    pub generated: Vec<String>,
    /// `(material name, reason)` for every material that was left untouched.
    pub skipped: Vec<(String, String)>,
}

impl HODModel {
    /// HW2 Classic ships carry the team-colour masks in the alpha channel of
    /// `$diffuse` (base colour) and `$glow` (stripe colour); alpha 0 = team
    /// colour, 255 = plain hull (see HW2C `shaders/fp_arb/ship.fp`). HWRM keeps
    /// them in a separate `$team` texture instead (R = base mask, G = stripe
    /// mask, same polarity; B = paint/gloss flag). This builds that texture:
    ///
    /// `team.R = diffuse.A`, `team.G = glow.A` (nearest-resampled to the
    /// diffuse size), `team.B = 0`, `team.A = 255 - min(R, G)` (paint amount,
    /// so the texture is transparent on plain hull).
    ///
    /// B cannot be recovered from classic data; 0 means "gloss counts as paint
    /// only where R or G says team colour". The source textures are left
    /// untouched. Only the `ship` shader is handled: the other shaders' classic
    /// fragment programs were not verified to use the same alpha convention.
    pub fn generate_team_textures_from_alpha(&mut self) -> TeamTextureReport {
        use crate::texture_codec::{decode_texture_png_rgba, encode_b64_png_thumbnail, texture_name_key};

        let mut report = TeamTextureReport::default();
        // (diffuse key, glow key) -> index of the already generated texture, so
        // materials that share both sources share one team texture.
        let mut by_sources: Vec<((String, String), String)> = Vec::new();
        let mut new_textures: Vec<HODTexture> = Vec::new();

        for mat_index in 0..self.materials.len() {
            let mat = &self.materials[mat_index];
            let mat_name = mat.name.clone();
            if !mat.shader_name.eq_ignore_ascii_case("ship") {
                continue;
            }
            if mat.texture_maps.get(2).map_or(false, |t| !t.is_empty()) {
                report.skipped.push((mat_name, "already has a $team texture".to_string()));
                continue;
            }
            let diffuse_name = mat.texture_maps.first().cloned().unwrap_or_default();
            let glow_name = mat.texture_maps.get(1).cloned().unwrap_or_default();
            if diffuse_name.is_empty() {
                report.skipped.push((mat_name, "no $diffuse texture".to_string()));
                continue;
            }
            let key = (texture_name_key(&diffuse_name), texture_name_key(&glow_name));

            let team_name = if let Some((_, existing)) = by_sources.iter().find(|(k, _)| *k == key) {
                existing.clone()
            } else {
                let find = |name: &str| {
                    let k = texture_name_key(name);
                    self.textures.iter().find(|t| texture_name_key(&t.name) == k)
                };
                let decode = |name: &str| -> Result<Option<(Vec<u8>, u32, u32)>, String> {
                    match find(name) {
                        Some(t) => decode_texture_png_rgba(t),
                        None => Ok(None),
                    }
                };
                let diffuse = match decode(&diffuse_name) {
                    Ok(Some(d)) => d,
                    Ok(None) => {
                        report.skipped.push((mat_name, "diffuse texture has no decoded pixels".to_string()));
                        continue;
                    }
                    Err(e) => {
                        report.skipped.push((mat_name, e));
                        continue;
                    }
                };
                let glow = if glow_name.is_empty() { None } else { decode(&glow_name).ok().flatten() };

                let (dw, dh) = (diffuse.1 as usize, diffuse.2 as usize);
                let mut team = vec![0u8; dw * dh * 4];
                let mut any_paint = false;
                for y in 0..dh {
                    for x in 0..dw {
                        let i = (y * dw + x) * 4;
                        let r = diffuse.0[i + 3];
                        let g = match &glow {
                            Some((gp, gw, gh)) => {
                                let gx = x * *gw as usize / dw;
                                let gy = y * *gh as usize / dh;
                                gp[(gy * *gw as usize + gx) * 4 + 3]
                            }
                            None => 255,
                        };
                        any_paint |= r < 255 || g < 255;
                        team[i] = r;
                        team[i + 1] = g;
                        team[i + 2] = 0;
                        // Alpha = paint amount: transparent on plain hull, opaque on
                        // team-colour areas. The engine and viewport only read R/G.
                        team[i + 3] = 255 - r.min(g);
                    }
                }
                if !any_paint {
                    report.skipped.push((mat_name, "diffuse and glow alpha are fully opaque (no paint areas)".to_string()));
                    continue;
                }

                // Name it after the diffuse texture so the UI groups it with
                // its DIFF/GLOW siblings (`Foo_EXPORT_DIFFDXT5` -> `Foo_EXPORT_TEAMDXT5`).
                let base = team_texture_base_name(&diffuse_name, "DXT5", &mat_name);
                let mut name = format!("{}_TEAMDXT5", base);
                let mut n = 2;
                while self
                    .textures
                    .iter()
                    .chain(new_textures.iter())
                    .any(|t| texture_name_key(&t.name) == texture_name_key(&name))
                {
                    name = format!("{}_TEAM{}DXT5", base, n);
                    n += 1;
                }
                new_textures.push(HODTexture {
                    name: name.clone(),
                    width: dw as u32,
                    height: dh as u32,
                    format: "DXT5".to_string(),
                    png_preview: encode_b64_png_thumbnail(&team, dw as u32, dh as u32, 128),
                    png_data: encode_b64_png_thumbnail(&team, dw as u32, dh as u32, 8192),
                    source_path: None,
                });
                by_sources.push((key, name.clone()));
                report.generated.push(name.clone());
                name
            };

            // Bind to slot 2 ($team); slot 1 ($glow) may be empty, keep it so
            // the writer's slot-addressed naming stays correct.
            let mat = &mut self.materials[mat_index];
            while mat.texture_maps.len() < 3 {
                mat.texture_maps.push(String::new());
            }
            mat.texture_maps[2] = team_name;
        }

        // Retail badge materials bind the same textures as their host ship material
        // (see `convert_classic_badges`), so they get the team texture as well.
        for bi in 0..self.materials.len() {
            let b = &self.materials[bi];
            if !b.shader_name.eq_ignore_ascii_case("badge")
                || b.texture_maps.get(2).map_or(false, |t| !t.is_empty())
                || b.texture_maps.first().map_or(true, |t| t.is_empty())
            {
                continue;
            }
            let team = self
                .materials
                .iter()
                .find(|m| {
                    m.shader_name.eq_ignore_ascii_case("ship")
                        && m.texture_maps.first() == b.texture_maps.first()
                        && m.texture_maps.get(2).map_or(false, |t| !t.is_empty())
                })
                .map(|m| m.texture_maps[2].clone());
            if let Some(team) = team {
                let b = &mut self.materials[bi];
                while b.texture_maps.len() < 3 {
                    b.texture_maps.push(String::new());
                }
                b.texture_maps[2] = team;
            }
        }

        self.textures.extend(new_textures);
        self.textures_modified = true;
        report
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn classic_badge_quad_is_rebuilt_in_hwrm_form() {
        let vtx = |x: f32, y: f32, uv: (f32, f32)| HODVertex {
            position: Vector3 { x, y, z: 0.0 },
            normal: None,
            color: None,
            uv: Some(Vector2 { u: uv.0, v: uv.1 }),
            uv1: None,
            uv2: None,
            tangent: None,
            binormal: None,
            skinning_data: None,
        };
        let mat = |name: &str, shader: &str, maps: &[&str]| HODMaterial {
            name: name.to_string(),
            shader_name: shader.to_string(),
            texture_maps: maps.iter().map(|s| s.to_string()).collect(),
            parameters: Vec::new(),
            params: Vec::new(),
        };
        let tex = |n: &str| HODTexture {
            name: n.to_string(),
            width: 4,
            height: 4,
            format: "DXT5".to_string(),
            png_preview: None,
            png_data: None,
            source_path: None,
        };
        let mut model = HODModel::new();
        model.textures = vec![tex("D"), tex("G"), tex("B1"), tex("B2")];
        model.materials = vec![
            mat("Main", "ship", &["D", "G"]),
            mat("Badge0_MAT", "badge", &["B1", "B2", "B1"]),
        ];
        // Hull: unit square on z=0 with uv = (x*0.5, y*0.5); two triangles.
        let hull = HODMeshPart {
            material_index: 0,
            vertex_mask: 0x1b,
            vertices: vec![vtx(0.0, 0.0, (0.0, 0.0)), vtx(10.0, 0.0, (5.0, 0.0)), vtx(0.0, 10.0, (0.0, 5.0)), vtx(10.0, 10.0, (5.0, 5.0))],
            indices: vec![0, 1, 2, 1, 3, 2],
        };
        // Badge quad lying on the hull at x,y in [2,4], classic uv in [1,2) x [0,1].
        let badge = HODMeshPart {
            material_index: 1,
            vertex_mask: 0x1b,
            vertices: vec![vtx(2.0, 2.0, (1.0, 0.0)), vtx(4.0, 2.0, (2.0, 0.0)), vtx(2.0, 4.0, (1.0, 1.0)), vtx(4.0, 4.0, (2.0, 1.0))],
            indices: vec![0, 1, 2, 1, 3, 2],
        };
        model.meshes = vec![HODMesh {
            name: "Root_mesh".to_string(),
            parent_name: "Root".to_string(),
            lod: 0,
            has_mult_tags: false,
            parts: vec![hull, badge],
        }];
        model.convert_classic_badges();
        let b = &model.meshes[0].parts[1];
        assert_eq!(b.vertex_mask & 0x10, 0x10);
        let uv0 = |i: usize| { let u = b.vertices[i].uv.as_ref().unwrap(); (u.u, u.v) };
        let uv1 = |i: usize| { let u = b.vertices[i].uv1.as_ref().unwrap(); (u.u, u.v) };
        // Hull uv at (2,2) = (1,1), at (4,4) = (2,2).
        assert!((uv0(0).0 - 1.0).abs() < 1e-4 && (uv0(0).1 - 1.0).abs() < 1e-4);
        assert!((uv0(3).0 - 2.0).abs() < 1e-4 && (uv0(3).1 - 2.0).abs() < 1e-4);
        // Decal uv normalised to 0..1.
        assert_eq!(uv1(0), (0.0, 0.0));
        assert_eq!(uv1(3), (1.0, 1.0));
        // Badge material now uses the host's textures; classic badge images dropped.
        assert_eq!(model.materials[1].texture_maps, vec!["D", "G"]);
        assert!(model.textures.iter().all(|t| t.name != "B1" && t.name != "B2"));
        // Hull part untouched.
        assert!(model.meshes[0].parts[0].vertices.iter().all(|v| v.uv1.is_none()));
    }

    fn glow_at(parent: &str, z: f32) -> HODEngineGlow {
        let v = |z: f32| HODVertex {
            position: Vector3 { x: 0.0, y: 0.0, z },
            normal: None,
            color: None,
            uv: None,
            uv1: None,
            uv2: None,
            tangent: None,
            binormal: None,
            skinning_data: None,
        };
        HODEngineGlow {
            name: "EngineGlow1".to_string(),
            parent_name: parent.to_string(),
            lod: 0,
            mesh: HODMesh {
                name: "EngineGlow1".to_string(),
                parent_name: parent.to_string(),
                lod: 0,
                has_mult_tags: false,
                parts: vec![HODMeshPart {
                    material_index: 0,
                    vertex_mask: 0,
                    vertices: vec![v(z), v(z * 2.0)],
                    indices: vec![0, 1, 0],
                }],
            },
        }
    }

    fn nozzle(name: &str) -> HODJoint {
        let zero = Vector3 { x: 0.0, y: 0.0, z: 0.0 };
        HODJoint {
            name: name.to_string(),
            parent_name: None,
            local_transform: identity_matrix(),
            position: Some(zero.clone()),
            rotation: Some(zero.clone()),
            scale: Some(zero),
        }
    }

    #[test]
    fn classic_nozzle_gets_pi_bounds_only_when_glow_points_to_the_bow() {
        let mut model = HODModel::new();
        model.joints = vec![nozzle("EngineNozzle1"), nozzle("EngineNozzle2")];
        model.engine_glows = vec![glow_at("EngineNozzle1", 10.0), glow_at("EngineNozzle2", -10.0)];
        model.upgrade_v1_to_v2();
        let pi = std::f32::consts::PI;
        let b1 = model.joints[0].scale.clone().unwrap();
        assert_eq!((b1.x, b1.y, b1.z), (pi, 0.0, pi));
        // Ry(pi): the joint's local +z now points to world -z (out of the stern).
        assert!((model.joints[0].local_transform.m[2][2] + 1.0).abs() < 1e-4);
        let b2 = model.joints[1].scale.clone().unwrap();
        assert_eq!((b2.x, b2.y, b2.z), (0.0, 0.0, 0.0));
    }

    fn rgba_png_b64(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> String {
        let mut px = Vec::new();
        for y in 0..h {
            for x in 0..w {
                px.extend_from_slice(&f(x, y));
            }
        }
        crate::texture_codec::encode_b64_png_thumbnail(&px, w, h, 8192).unwrap()
    }

    #[test]
    fn team_texture_from_classic_alpha_masks() {
        let tex = |name: &str, w: u32, h: u32, data: String| HODTexture {
            name: name.to_string(),
            width: w,
            height: h,
            format: "DXT5".to_string(),
            png_preview: None,
            png_data: Some(data),
            source_path: None,
        };
        let mut model = HODModel::new();
        // diffuse 4x4: left half base-paint (alpha 0); glow 2x2: top row stripe (alpha 0).
        model.textures = vec![
            tex("D", 4, 4, rgba_png_b64(4, 4, |x, _| [200, 10, 10, if x < 2 { 0 } else { 255 }])),
            tex("G", 2, 2, rgba_png_b64(2, 2, |_, y| [1, 2, 3, if y == 0 { 0 } else { 255 }])),
        ];
        let mk = |name: &str, shader: &str, maps: Vec<&str>| HODMaterial {
            name: name.to_string(),
            shader_name: shader.to_string(),
            texture_maps: maps.into_iter().map(String::from).collect(),
            parameters: Vec::new(),
            params: Vec::new(),
        };
        model.materials = vec![
            mk("Skin", "ship", vec!["D", "G"]),
            mk("SkinLod", "ship", vec!["D", "G"]),
            mk("Badge", "badge", vec!["D", "G"]),
        ];
        let report = model.generate_team_textures_from_alpha();
        assert_eq!(report.generated, vec!["D_TEAMDXT5".to_string()]);
        assert_eq!(model.materials[0].texture_maps, vec!["D", "G", "D_TEAMDXT5"]);
        // Same sources -> shared texture.
        assert_eq!(model.materials[1].texture_maps[2], "D_TEAMDXT5");
        // A badge sharing the ship's diffuse follows it (retail badges bind all four slots).
        assert_eq!(model.materials[2].texture_maps, vec!["D", "G", "D_TEAMDXT5"]);
        let team = model.textures.iter().find(|t| t.name == "D_TEAMDXT5").unwrap();
        assert_eq!((team.width, team.height), (4, 4));
        let (px, w, _) = crate::texture_codec::decode_texture_png_rgba(team).unwrap().unwrap();
        assert_eq!(w, 4);
        let at = |x: usize, y: usize| &px[(y * 4 + x) * 4..(y * 4 + x) * 4 + 4];
        assert_eq!(at(0, 0), &[0, 0, 0, 255]); // base + stripe paint
        assert_eq!(at(3, 0), &[255, 0, 0, 255]); // stripe only
        assert_eq!(at(0, 3), &[0, 255, 0, 255]); // base only
        assert_eq!(at(3, 3), &[255, 255, 0, 0]); // plain hull: transparent
        // Second run leaves it alone.
        let again = model.generate_team_textures_from_alpha();
        assert!(again.generated.is_empty());
    }
    use super::*;

    fn identity_matrix() -> Matrix4 {
        Matrix4 {
            m: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    #[test]
    fn auto_assign_keeps_stat_binding_for_unsuffixed_textures() {
        // vgr_j5.hod: `ship` material binds $diffuse -> J5_EXPORT[5], $glow ->
        // J5_EXPORT[6]; neither name carries a role suffix.
        let tex = |name: &str| HODTexture {
            name: name.to_string(),
            width: 4,
            height: 4,
            format: "DXT5".to_string(),
            png_preview: None,
            png_data: None,
            source_path: None,
        };
        let mut model = HODModel::new();
        model.textures = vec![tex("J5_EXPORT[5]DXT5"), tex("J5_EXPORT[6]DXT5")];
        model.materials = vec![HODMaterial {
            name: "hw2Shader".to_string(),
            shader_name: "ship".to_string(),
            texture_maps: vec!["J5_EXPORT[5]DXT5".to_string(), "J5_EXPORT[6]DXT5".to_string()],
            parameters: Vec::new(),
            params: Vec::new(),
        }];
        model.auto_assign_and_resize_textures();
        assert_eq!(
            model.materials[0].texture_maps,
            vec![
                "J5_EXPORT[5]DXT5".to_string(),
                "J5_EXPORT[6]DXT5".to_string(),
                String::new(),
                String::new(),
                String::new()
            ]
        );
        assert_eq!(model.textures.len(), 2);
    }

    #[test]
    fn model_methods_deduplicate_names_makes_unique() {
        let mut model = HODModel::new();
        model.joints = vec![
            HODJoint {
                name: "A".to_string(),
                parent_name: None,
                local_transform: identity_matrix(),
                position: None,
                rotation: None,
                scale: None,
            },
            HODJoint {
                name: "A".to_string(),
                parent_name: None,
                local_transform: identity_matrix(),
                position: None,
                rotation: None,
                scale: None,
            },
        ];

        model.deduplicate_names();

        assert_eq!(model.joints[0].name, "A");
        assert_eq!(model.joints[1].name, "A_2");
    }

    #[test]
    fn model_methods_clean_hierarchy_unnests_special_prefixes() {
        let mut model = HODModel::new();
        model.joints = vec![
            HODJoint {
                name: "Root".to_string(),
                parent_name: None,
                local_transform: identity_matrix(),
                position: None,
                rotation: None,
                scale: None,
            },
            HODJoint {
                name: "COL[0]".to_string(),
                parent_name: Some("Root".to_string()),
                local_transform: identity_matrix(),
                position: None,
                rotation: None,
                scale: None,
            },
            HODJoint {
                name: "NAVL[0]".to_string(),
                parent_name: Some("COL[0]".to_string()),
                local_transform: identity_matrix(),
                position: None,
                rotation: None,
                scale: None,
            },
        ];

        model.clean_hierarchy();

        assert_eq!(model.joints[2].parent_name.as_deref(), Some("Root"));
    }

    #[test]
    fn auto_assign_preserves_canonical_thruster_slot_order() {
        // The loader runs auto_assign on every HOD open. Thruster materials
        // must come back in STAT order (DIFF, DIFX, GLOW, GLOX, TEAM, NORM);
        // the old table duplicated DIFF/GLOW and dropped the off-state maps,
        // which then made the exporter pair values with the wrong aliases.
        let names = [
            "Engine_DIFF",
            "Engine_DIFX",
            "Engine_GLOW",
            "Engine_GLOX",
            "Engine_TEAM",
            "Engine_NORM",
        ];
        let mut model = HODModel::new();
        model.textures = names
            .iter()
            .map(|name| HODTexture {
                name: name.to_string(),
                width: 1,
                height: 1,
                format: "DXT1".to_string(),
                png_preview: None,
                png_data: None,
                source_path: None,
            })
            .collect();
        model.materials = vec![HODMaterial {
            name: "Engine".to_string(),
            shader_name: "thruster".to_string(),
            // Deliberately scrambled input: role matching, not input order,
            // must produce the canonical layout.
            texture_maps: vec![
                "Engine_NORM".to_string(),
                "Engine_DIFF".to_string(),
                "Engine_GLOX".to_string(),
                "Engine_TEAM".to_string(),
                "Engine_DIFX".to_string(),
                "Engine_GLOW".to_string(),
            ],
            parameters: Vec::new(),
            params: Vec::new(),
        }];

        model.auto_assign_and_resize_textures();

        assert_eq!(
            model.materials[0].texture_maps,
            names.iter().map(|name| name.to_string()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn auto_assign_preserves_shared_thruster_bindings() {
        // Some thruster materials intentionally point Team at the DIFX map
        // and GlowOff at the DIFF map. The canonical alias order still tells
        // us which slot each texture belongs to, so auto_assign must not
        // drop the duplicate bindings nor reorder them by filename role.
        let texture_names = ["Engine_DIFF", "Engine_DIFX", "Engine_GLOW"];
        let slot_names = [
            "$diffuseOn",
            "$diffuseOff",
            "$glowOn",
            "$glowOff",
            "$team",
        ];
        let slot_values = [0u32, 1, 2, 0, 1];
        let mut model = HODModel::new();
        model.textures = texture_names
            .iter()
            .map(|name| HODTexture {
                name: name.to_string(),
                width: 1,
                height: 1,
                format: "DXT1".to_string(),
                png_preview: None,
                png_data: None,
                source_path: None,
            })
            .collect();
        model.materials = vec![HODMaterial {
            name: "Engine".to_string(),
            shader_name: "thruster".to_string(),
            texture_maps: vec![
                "Engine_DIFF".to_string(),
                "Engine_DIFX".to_string(),
                "Engine_GLOW".to_string(),
                "Engine_DIFF".to_string(),
                "Engine_DIFX".to_string(),
            ],
            parameters: Vec::new(),
            params: slot_names
                .iter()
                .zip(slot_values.iter())
                .map(|(name, value)| HODMaterialParam {
                    param_type: 5,
                    value: value.to_le_bytes().to_vec(),
                    name: name.to_string(),
                })
                .collect(),
        }];

        model.auto_assign_and_resize_textures();

        assert_eq!(
            model.materials[0].texture_maps,
            vec![
                "Engine_DIFF".to_string(),
                "Engine_DIFX".to_string(),
                "Engine_GLOW".to_string(),
                "Engine_DIFF".to_string(),
                "Engine_DIFX".to_string(),
                String::new(),
            ]
        );
    }

    fn joint(name: &str, parent: Option<&str>) -> HODJoint {
        HODJoint {
            name: name.to_string(),
            parent_name: parent.map(|p| p.to_string()),
            local_transform: identity_matrix(),
            position: None,
            rotation: None,
            scale: None,
        }
    }

    #[test]
    fn auto_repair_keeps_engine_latch_point_names() {
        // loadLatchPointList resolves `<base>Heading/Left/Up` without an
        // underscore; vanilla hgn_destroyer uses exactly these names.
        let mut model = HODModel::new();
        model.joints = vec![
            joint("Root", None),
            joint("RepairPoint0", Some("Root")),
            joint("RepairPoint0Heading", Some("RepairPoint0")),
            joint("RepairPoint0Left", Some("RepairPoint0")),
            joint("RepairPoint0Up", Some("RepairPoint0")),
            joint("Weapon_GunPosition", Some("Root")),
        ];

        model.auto_repair_assembly_names();

        let names: Vec<&str> = model.joints.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "Root",
                "RepairPoint0",
                "RepairPoint0Heading",
                "RepairPoint0Left",
                "RepairPoint0Up",
                "Weapon_Gun_Position",
            ]
        );
    }

    #[test]
    fn auto_repair_restores_underscored_latch_point_names() {
        // Files saved by older builds carry `<base>_Heading`; migrate them
        // back, but leave weapon turret joints alone.
        let mut model = HODModel::new();
        model.joints = vec![
            joint("Root", None),
            joint("SalvagePoint1", Some("Root")),
            joint("SalvagePoint1_Heading", Some("SalvagePoint1")),
            joint("SalvagePoint1_Left", Some("SalvagePoint1")),
            joint("SalvagePoint1_Up", Some("SalvagePoint1")),
            joint("Weapon_Gun_Position", Some("Root")),
            joint("Weapon_Gun_Heading", Some("Weapon_Gun_Position")),
        ];
        model.markers = vec![HODMarker {
            name: "Marker".to_string(),
            parent_joint: "SalvagePoint1_Up".to_string(),
            position: Vector3 { x: 0.0, y: 0.0, z: 0.0 },
            rotation: identity_matrix(),
            rotation_euler: None,
        }];

        model.auto_repair_assembly_names();

        let names: Vec<&str> = model.joints.iter().map(|j| j.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "Root",
                "SalvagePoint1",
                "SalvagePoint1Heading",
                "SalvagePoint1Left",
                "SalvagePoint1Up",
                "Weapon_Gun_Position",
                "Weapon_Gun_Heading",
            ]
        );
        assert_eq!(model.markers[0].parent_joint, "SalvagePoint1Up");
    }

    #[test]
    fn auto_assign_keeps_full_badge_slot_set() {
        // A `badge` material is the ship shader plus a decal pass; it needs
        // $diffuse/$glow/$team/$normal (97 vanilla STATs), not $diffuse only.
        let names = [
            "Hull_DIFF",
            "Hull_GLOW",
            "Hull_TEAM",
            "Hull_NORM",
        ];
        let mut model = HODModel::new();
        model.textures = names
            .iter()
            .map(|name| HODTexture {
                name: name.to_string(),
                width: 1,
                height: 1,
                format: "DXT1".to_string(),
                png_preview: None,
                png_data: None,
                source_path: None,
            })
            .collect();
        model.materials = vec![HODMaterial {
            name: "badge".to_string(),
            shader_name: "badge".to_string(),
            texture_maps: names.iter().map(|name| name.to_string()).collect(),
            parameters: Vec::new(),
            params: Vec::new(),
        }];

        model.auto_assign_and_resize_textures();

        assert_eq!(
            model.materials[0].texture_maps,
            names.iter().map(|name| name.to_string()).collect::<Vec<_>>()
        );
    }
}

#[cfg(test)]
mod team_name_tests {
    use super::team_texture_base_name;

    #[test]
    fn team_name_groups_with_diffuse() {
        assert_eq!(team_texture_base_name("Hgn_BC_Main_EXPORT_DIFFDXT5", "DXT5", "M"), "Hgn_BC_Main_EXPORT");
        assert_eq!(team_texture_base_name("Hgn_Scout_EXPORT[1]DXT5", "DXT5", "M"), "Hgn_Scout_EXPORT");
        assert_eq!(team_texture_base_name("Foo_DIFF.tga", "DXT5", "M"), "Foo");
        assert_eq!(team_texture_base_name("DIFF", "DXT5", "M"), "DIFF");
        assert_eq!(team_texture_base_name("[1]", "DXT5", "Mat"), "Mat");
    }
}
