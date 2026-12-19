//! Badge tool core: add a player badge to a ship hull from a placed square footprint.
//!
//! Design: `docs/hod2-reverse-engineering/badge-tool-design-spec.md`. A retail badge is a separate mesh part
//! (shader `badge`, the host ship's four textures, UV0 = hull UV under the patch, UV1 = 0..1 across the patch)
//! that REPLACES the hull surface: the hull has a hole whose edge coincides exactly with the patch edge.
//! `add_badge` reproduces that by clipping the host hull triangles against the footprint prism with
//! deterministic, shared cut points (no cracks), moving the inside pieces into the badge part.

use crate::model_methods::closest_point_on_triangle;
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

/// Placement of the badge footprint, in SHIP space (joint transforms applied).
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BadgeSpec {
    /// Hit point on the hull.
    pub center: [f32; 3],
    /// Surface normal at the hit (footprint plane normal).
    pub normal: [f32; 3],
    /// Emblem "up" (+v of UV1); re-orthogonalised against `normal`.
    pub up: [f32; 3],
    /// Side length of the square footprint, model units.
    pub size: f32,
    /// Index into `model.meshes` of the hit (LOD0) hull mesh.
    pub host_mesh: usize,
    /// Material index of the hit hull part (must use the `ship` shader).
    pub host_material: usize,
    /// Name of the new `badge` material.
    pub material_name: String,
    /// Remove the clipped hull triangles (retail layout). `false` overlays a copy instead.
    #[serde(default = "default_true")]
    pub cut_hole: bool,
    /// Repeat on every other LOD of the same node.
    #[serde(default = "default_true")]
    pub all_lods: bool,
    /// Not implemented yet (design spec section 7).
    #[serde(default)]
    pub mirror_x: bool,
}

fn default_true() -> bool {
    true
}

/// How bright a white player emblem will render on a badge patch (see `HODModel::badge_emblem_brightness`).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct EmblemBrightness {
    /// Mean luminance (0..1) of the host DIFF texture under the patch.
    pub mean_luma: f32,
    /// Mean brightness (0..1) a pure white emblem gets from `sob_ship.frag`; 1 = full colour.
    pub mean_emblem: f32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct BadgeReport {
    /// Emblem brightness over the host-LOD patch; `None` when the host diffuse texture has no pixel data.
    #[serde(default)]
    pub emblem: Option<EmblemBrightness>,
    /// Index of the badge material created for the host LOD.
    pub material_index: usize,
    /// (lod, hull triangles clipped, patch triangles created)
    pub per_lod: Vec<(i32, usize, usize)>,
    pub warnings: Vec<String>,
}

/// Selection limit (cos of the largest angle between a hull triangle and the hit normal that is still taken).
const MAX_SELECT_DEVIATION_COS: f64 = 0.17; // ~80 degrees: only excludes the far side of the hull
/// Triangles steeper than this relative to the hit normal trigger the "wraps a corner" warning.
const WARN_DEVIATION_COS: f64 = 0.7071; // 45 degrees

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: V3) -> Option<V3> {
    let l = dot(a, a).sqrt();
    if l < 1e-12 {
        None
    } else {
        Some([a[0] / l, a[1] / l, a[2] / l])
    }
}
fn pos(v: &HODVertex) -> V3 {
    [v.position.x as f64, v.position.y as f64, v.position.z as f64]
}

/// Footprint frame in one mesh's local space.
struct Frame {
    c: V3,
    right: V3,
    up: V3,
    n: V3,
    h: f64,
    size: f64,
}

impl Frame {
    fn xy(&self, p: V3) -> (f64, f64, f64) {
        let d = sub(p, self.c);
        (dot(d, self.right), dot(d, self.up), dot(d, self.n))
    }
    /// Signed distance to side plane `k` (>= 0 is inside the square).
    fn plane(&self, p: [f32; 3], k: usize) -> f64 {
        let (x, y, _) = self.xy([p[0] as f64, p[1] as f64, p[2] as f64]);
        match k {
            0 => x + self.h,
            1 => self.h - x,
            2 => y + self.h,
            _ => self.h - y,
        }
    }
}

fn mat_mul(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut r = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    r
}

/// Joint chain product (row-vector convention, `global = local * parent_global`). Unknown joint = identity.
fn joint_global(model: &HODModel, name: &str) -> [[f32; 4]; 4] {
    let ident = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let by_name: HashMap<&str, usize> = model.joints.iter().enumerate().map(|(i, j)| (j.name.as_str(), i)).collect();
    let Some(&start) = by_name.get(name) else { return ident };
    let mut m = model.joints[start].local_transform.m;
    let mut cur = start;
    for _ in 0..256 {
        match model.joints[cur].parent_name.as_ref().and_then(|p| by_name.get(p.as_str())) {
            Some(&p) => {
                cur = p;
                m = mat_mul(&m, &model.joints[cur].local_transform.m);
            }
            None => break,
        }
    }
    m
}

fn inv3(r: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let c = |i: usize, j: usize| {
        let (i1, i2) = ((i + 1) % 3, (i + 2) % 3);
        let (j1, j2) = ((j + 1) % 3, (j + 2) % 3);
        r[i1][j1] * r[i2][j2] - r[i1][j2] * r[i2][j1]
    };
    let det = r[0][0] * c(0, 0) + r[0][1] * c(0, 1) + r[0][2] * c(0, 2);
    if det.abs() < 1e-12 {
        return None;
    }
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = c(j, i) / det;
        }
    }
    Some(out)
}

/// Build the footprint frame in the local space of a mesh whose parent joint has matrix `g`.
fn local_frame(spec: &BadgeSpec, g: &[[f32; 4]; 4]) -> Result<Frame, String> {
    let r = [
        [g[0][0] as f64, g[0][1] as f64, g[0][2] as f64],
        [g[1][0] as f64, g[1][1] as f64, g[1][2] as f64],
        [g[2][0] as f64, g[2][1] as f64, g[2][2] as f64],
    ];
    let ri = inv3(r).ok_or("host mesh joint matrix is singular")?;
    let row = |v: V3| -> V3 {
        [
            v[0] * ri[0][0] + v[1] * ri[1][0] + v[2] * ri[2][0],
            v[0] * ri[0][1] + v[1] * ri[1][1] + v[2] * ri[2][1],
            v[0] * ri[0][2] + v[1] * ri[1][2] + v[2] * ri[2][2],
        ]
    };
    let c_w = [spec.center[0] as f64, spec.center[1] as f64, spec.center[2] as f64];
    let t = [g[3][0] as f64, g[3][1] as f64, g[3][2] as f64];
    let c = row(sub(c_w, t));
    let n = norm(row([spec.normal[0] as f64, spec.normal[1] as f64, spec.normal[2] as f64])).ok_or("normal is zero")?;
    let up_raw = row([spec.up[0] as f64, spec.up[1] as f64, spec.up[2] as f64]);
    let up = norm(sub(up_raw, [n[0] * dot(up_raw, n), n[1] * dot(up_raw, n), n[2] * dot(up_raw, n)])).ok_or("up is zero or parallel to the normal")?;
    let right = cross(up, n);
    let size = spec.size as f64;
    if !(size > 0.0) {
        return Err("size must be positive".to_string());
    }
    Ok(Frame { c, right, up, n, h: size / 2.0, size })
}

fn pos_key(p: [f32; 3]) -> (u32, u32, u32) {
    (p[0].to_bits(), p[1].to_bits(), p[2].to_bits())
}

fn lerp_vertex(a: &HODVertex, b: &HODVertex, t: f32) -> HODVertex {
    let l = |x: f32, y: f32| x + (y - x) * t;
    let normal = match (&a.normal, &b.normal) {
        (Some(na), Some(nb)) => {
            let v = [l(na.x, nb.x) as f64, l(na.y, nb.y) as f64, l(na.z, nb.z) as f64];
            norm(v).map(|n| Vector3 { x: n[0] as f32, y: n[1] as f32, z: n[2] as f32 }).or_else(|| Some(na.clone()))
        }
        _ => a.normal.clone().or_else(|| b.normal.clone()),
    };
    let uv = |ua: &Option<Vector2>, ub: &Option<Vector2>| match (ua, ub) {
        (Some(x), Some(y)) => Some(Vector2 { u: l(x.u, y.u), v: l(x.v, y.v) }),
        _ => ua.clone().or_else(|| ub.clone()),
    };
    HODVertex {
        position: Vector3 { x: 0.0, y: 0.0, z: 0.0 }, // filled by the caller (deterministic f64 formula)
        normal,
        color: a.color,
        uv: uv(&a.uv, &b.uv),
        uv1: uv(&a.uv1, &b.uv1),
        uv2: uv(&a.uv2, &b.uv2),
        tangent: None,
        binormal: None,
        skinning_data: if t < 0.5 { a.skinning_data.clone() } else { b.skinning_data.clone() },
    }
}

/// Cut point of edge (a, b) with `da`/`db` the signed plane distances. Computed from the edge
/// endpoints in canonical (position-ordered) direction so both triangles sharing the edge get
/// bit-identical positions.
fn cut(a: &HODVertex, b: &HODVertex, da: f64, db: f64) -> HODVertex {
    let ka = pos_key([a.position.x, a.position.y, a.position.z]);
    let kb = pos_key([b.position.x, b.position.y, b.position.z]);
    let (a, b, da, db) = if ka <= kb { (a, b, da, db) } else { (b, a, db, da) };
    let t = if da == db { 0.5 } else { (da / (da - db)).clamp(0.0, 1.0) };
    let pa = pos(a);
    let pb = pos(b);
    let mut v = lerp_vertex(a, b, t as f32);
    v.position = Vector3 {
        x: (pa[0] + t * (pb[0] - pa[0])) as f32,
        y: (pa[1] + t * (pb[1] - pa[1])) as f32,
        z: (pa[2] + t * (pb[2] - pa[2])) as f32,
    };
    v
}

/// Polygon vertex with the set of ORIGINAL triangle edges it lies on (bit e = edge tri[e]..tri[e+1]).
/// Corner i lies on edges i and (i+2)%3; a cut point on one edge; an interior chord point on none.
#[derive(Clone)]
struct PV {
    v: HODVertex,
    mask: u8,
}

fn same_pos(a: &HODVertex, b: &HODVertex) -> bool {
    pos_key([a.position.x, a.position.y, a.position.z]) == pos_key([b.position.x, b.position.y, b.position.z])
}

fn dedupe_ring(poly: Vec<PV>) -> Vec<PV> {
    let mut out: Vec<PV> = Vec::with_capacity(poly.len());
    for v in poly {
        if !out.last().map_or(false, |l| same_pos(&l.v, &v.v)) {
            out.push(v);
        }
    }
    while out.len() > 1 && same_pos(&out[0].v, &out[out.len() - 1].v) {
        out.pop();
    }
    out
}

fn poly_area(poly: &[PV]) -> f64 {
    let mut a = [0.0f64; 3];
    for i in 1..poly.len().saturating_sub(1) {
        let c = cross(sub(pos(&poly[i].v), pos(&poly[0].v)), sub(pos(&poly[i + 1].v), pos(&poly[0].v)));
        a = [a[0] + c[0], a[1] + c[1], a[2] + c[2]];
    }
    dot(a, a).sqrt() / 2.0
}

fn plane_of(v: &HODVertex, fr: &Frame, k: usize) -> f64 {
    fr.plane([v.position.x, v.position.y, v.position.z], k)
}

/// Split a convex polygon by plane `k`: (inside part, outside part). Cuts along an original triangle
/// edge are always recomputed from that edge's original endpoints, never from sub-edge endpoints, so
/// a neighbouring triangle sharing the edge gets the same bits.
fn split(poly: &[PV], tri: &[&HODVertex; 3], fr: &Frame, k: usize) -> (Vec<PV>, Vec<PV>) {
    let d: Vec<f64> = poly.iter().map(|p| plane_of(&p.v, fr, k)).collect();
    let (mut inside, mut outside) = (Vec::new(), Vec::new());
    for i in 0..poly.len() {
        let j = (i + 1) % poly.len();
        let (a, b, da, db) = (&poly[i], &poly[j], d[i], d[j]);
        if da >= 0.0 {
            inside.push(a.clone());
        } else {
            outside.push(a.clone());
        }
        if (da >= 0.0) != (db >= 0.0) {
            let common = a.mask & b.mask;
            let c = if common != 0 {
                let e = common.trailing_zeros() as usize;
                let (ea, eb) = (tri[e], tri[(e + 1) % 3]);
                let (dea, deb) = (plane_of(ea, fr, k), plane_of(eb, fr, k));
                PV { v: cut(ea, eb, dea, deb), mask: 1 << e }
            } else {
                PV { v: cut(&a.v, &b.v, da, db), mask: 0 }
            };
            inside.push(c.clone());
            outside.push(c);
        }
    }
    (dedupe_ring(inside), dedupe_ring(outside))
}

const MIN_AREA: f64 = 1e-9;

type EdgeKey = [(u32, u32, u32); 2];

fn edge_key(a: &HODVertex, b: &HODVertex) -> EdgeKey {
    let ka = pos_key([a.position.x, a.position.y, a.position.z]);
    let kb = pos_key([b.position.x, b.position.y, b.position.z]);
    if ka <= kb {
        [ka, kb]
    } else {
        [kb, ka]
    }
}

struct Clipped {
    inside: Vec<HODVertex>,
    outsides: Vec<Vec<HODVertex>>,
    /// Cut points created on original triangle edges (for conforming unselected neighbours).
    edge_cuts: Vec<(EdgeKey, HODVertex)>,
}

/// Clip a triangle to the footprint square.
fn clip_triangle(tri: [&HODVertex; 3], fr: &Frame) -> Clipped {
    let mut inside: Vec<PV> = (0..3).map(|i| PV { v: tri[i].clone(), mask: (1 << i) | (1 << ((i + 2) % 3)) }).collect();
    let mut outsides: Vec<Vec<PV>> = Vec::new();
    for k in 0..4 {
        if inside.len() < 3 {
            break;
        }
        let (i, o) = split(&inside, &tri, fr, k);
        if o.len() >= 3 && poly_area(&o) > MIN_AREA {
            outsides.push(o);
        }
        inside = i;
    }
    if inside.len() < 3 || poly_area(&inside) <= MIN_AREA {
        inside.clear();
    }
    let mut edge_cuts: Vec<(EdgeKey, HODVertex)> = Vec::new();
    for ring in outsides.iter().chain(std::iter::once(&inside)) {
        for p in ring {
            if p.mask.count_ones() == 1 {
                let e = p.mask.trailing_zeros() as usize;
                let key = edge_key(tri[e], tri[(e + 1) % 3]);
                if !edge_cuts.iter().any(|(k, v)| *k == key && same_pos(v, &p.v)) {
                    edge_cuts.push((key, p.v.clone()));
                }
            }
        }
    }
    // rings[0] = inside (possibly empty), then the outside pieces.
    let mut rings: Vec<Vec<HODVertex>> = std::iter::once(inside).chain(outsides).map(|r| r.into_iter().map(|p| p.v).collect()).collect();
    insert_shared_vertices(&mut rings);
    let inside = rings.remove(0);
    Clipped { inside, outsides: rings, edge_cuts }
}


/// Insert into every ring the vertices of the OTHER rings that lie on its edges (a chord cut by an
/// early plane is later split by the following planes; without this the big piece keeps one long
/// edge next to its subdivided neighbours = T-junction).
fn insert_shared_vertices(rings: &mut Vec<Vec<HODVertex>>) {
    let all: Vec<(usize, HODVertex)> = rings.iter().enumerate().flat_map(|(i, r)| r.iter().map(move |v| (i, v.clone()))).collect();
    for (ri, ring) in rings.iter_mut().enumerate() {
        let mut out: Vec<HODVertex> = Vec::with_capacity(ring.len());
        for i in 0..ring.len() {
            let (a, b) = (&ring[i], &ring[(i + 1) % ring.len()]);
            out.push(a.clone());
            let (pa, pb) = (pos(a), pos(b));
            let ab = sub(pb, pa);
            let len2 = dot(ab, ab);
            if len2 <= 0.0 {
                continue;
            }
            let len = len2.sqrt();
            let tol = 2e-5 * len.max(1.0);
            let mut on: Vec<(f64, HODVertex)> = Vec::new();
            for (oi, r) in &all {
                if *oi == ri || same_pos(r, a) || same_pos(r, b) {
                    continue;
                }
                let ap = sub(pos(r), pa);
                let t = dot(ap, ab) / len2;
                if t <= 1e-9 || t >= 1.0 - 1e-9 {
                    continue;
                }
                let perp = sub(ap, [ab[0] * t, ab[1] * t, ab[2] * t]);
                if dot(perp, perp).sqrt() <= tol && !on.iter().any(|(_, v)| same_pos(v, r)) {
                    on.push((t, r.clone()));
                }
            }
            on.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
            out.extend(on.into_iter().map(|x| x.1));
        }
        *ring = out;
    }
}

fn ring_area(ring: &[HODVertex]) -> f64 {
    let mut a = [0.0f64; 3];
    for i in 1..ring.len().saturating_sub(1) {
        let c = cross(sub(pos(&ring[i]), pos(&ring[0])), sub(pos(&ring[i + 1]), pos(&ring[0])));
        a = [a[0] + c[0], a[1] + c[1], a[2] + c[2]];
    }
    dot(a, a).sqrt() / 2.0
}

/// Ear-clip a convex ring that may contain collinear vertices. Unlike a fan, every vertex ends up in
/// a triangle (so no vertex is left as a T-junction): an ear is only taken when the rest of the ring
/// still has area, which forces collinear vertices to be used.
fn triangulate(ring: &[HODVertex]) -> Vec<[HODVertex; 3]> {
    let mut r: Vec<HODVertex> = ring.to_vec();
    let mut out = Vec::new();
    while r.len() > 3 {
        let n = r.len();
        let pick = (0..n).find(|&i| {
            let (p, c, nx) = (&r[(i + n - 1) % n], &r[i], &r[(i + 1) % n]);
            if ring_area(&[p.clone(), c.clone(), nx.clone()]) <= MIN_AREA {
                return false;
            }
            let rest: Vec<HODVertex> = (0..n).filter(|&j| j != i).map(|j| r[j].clone()).collect();
            ring_area(&rest) > MIN_AREA
        });
        let i = match pick {
            Some(i) => i,
            None => {
                // Degenerate remainder: fan what is left.
                for k in 1..r.len() - 1 {
                    out.push([r[0].clone(), r[k].clone(), r[k + 1].clone()]);
                }
                return out.into_iter().filter(|t| ring_area(t) > MIN_AREA).collect();
            }
        };
        out.push([r[(i + n - 1) % n].clone(), r[i].clone(), r[(i + 1) % n].clone()]);
        r.remove(i);
    }
    if r.len() == 3 && ring_area(&r) > MIN_AREA {
        out.push([r[0].clone(), r[1].clone(), r[2].clone()]);
    }
    out
}

/// Split an unselected triangle at the cut points registered on its edges so no T-junction is left
/// next to the hole. Attributes come from this triangle's own endpoints.
fn conform_triangle(tri: [HODVertex; 3], reg: &HashMap<EdgeKey, Vec<HODVertex>>) -> Vec<[HODVertex; 3]> {
    let mut out = Vec::new();
    let mut stack = vec![tri];
    'next: while let Some(t) = stack.pop() {
        for e in 0..3 {
            let (a, b) = (&t[e], &t[(e + 1) % 3]);
            if let Some(points) = reg.get(&edge_key(a, b)) {
                let (pa, pb) = (pos(a), pos(b));
                let ab = sub(pb, pa);
                let len2 = dot(ab, ab);
                if len2 <= 0.0 {
                    continue;
                }
                let mut chain: Vec<(f64, HODVertex)> = points
                    .iter()
                    .filter(|p| !same_pos(p, a) && !same_pos(p, b))
                    .map(|p| {
                        let tt = (dot(sub(pos(p), pa), ab) / len2).clamp(0.0, 1.0);
                        let mut v = lerp_vertex(a, b, tt as f32);
                        v.position = p.position.clone();
                        (tt, v)
                    })
                    .collect();
                if chain.is_empty() {
                    continue;
                }
                chain.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
                let o = t[(e + 2) % 3].clone();
                let mut pts: Vec<HODVertex> = vec![a.clone()];
                pts.extend(chain.into_iter().map(|c| c.1));
                pts.push(b.clone());
                for w in pts.windows(2) {
                    stack.push([w[0].clone(), w[1].clone(), o.clone()]);
                }
                continue 'next;
            }
        }
        out.push(t);
    }
    out
}

struct HostTri {
    part: usize,
    idx: [usize; 3],
}

fn face_normal(v: [&HODVertex; 3]) -> Option<V3> {
    norm(cross(sub(pos(v[1]), pos(v[0])), sub(pos(v[2]), pos(v[0]))))
}

struct MeshResult {
    clipped: usize,
    patch_tris: usize,
    warnings: Vec<String>,
}

impl HODModel {
    /// Add a badge at `spec` (design spec: `badge-tool-design-spec.md`). All-or-nothing: the model is
    /// only modified when the host LOD succeeds.
    pub fn add_badge(&mut self, spec: &BadgeSpec) -> Result<BadgeReport, String> {
        if spec.mirror_x {
            return Err("mirror_x is not implemented yet".to_string());
        }
        let host_mesh = self.meshes.get(spec.host_mesh).ok_or("host mesh index out of range")?;
        let host_mat = self.materials.get(spec.host_material).ok_or("host material index out of range")?;
        if !host_mat.shader_name.eq_ignore_ascii_case("ship") {
            return Err(format!("host material '{}' uses shader '{}', only 'ship' hulls are supported", host_mat.name, host_mat.shader_name));
        }
        let (name, parent, host_lod) = (host_mesh.name.clone(), host_mesh.parent_name.clone(), host_mesh.lod);

        let mut work = self.clone();
        let mut report = BadgeReport::default();
        let mut made: HashMap<usize, usize> = HashMap::new(); // host material -> badge material

        // Host LOD first (must succeed), then the other LODs of the same node.
        let mut order = vec![spec.host_mesh];
        if spec.all_lods {
            for (i, m) in work.meshes.iter().enumerate() {
                if i != spec.host_mesh && m.name == name && m.parent_name == parent && m.lod != host_lod {
                    order.push(i);
                }
            }
        }
        for (n, &mi) in order.iter().enumerate() {
            let host_material = if n == 0 {
                spec.host_material
            } else {
                let uses_host = work.meshes[mi].parts.iter().any(|p| p.material_index == spec.host_material);
                match if uses_host { Some(spec.host_material) } else { dominant_ship_material(&work, mi) } {
                    Some(m) => m,
                    None => {
                        report.warnings.push(format!("LOD {}: no ship-shader hull part, skipped", work.meshes[mi].lod));
                        continue;
                    }
                }
            };
            let badge_mat = match made.get(&host_material) {
                Some(&b) => b,
                None => {
                    let base = if n == 0 { spec.material_name.clone() } else { format!("{}_LOD{}", spec.material_name, work.meshes[mi].lod) };
                    let mut mat = work.materials[host_material].clone();
                    mat.name = unique_material_name(&work, &base);
                    mat.shader_name = "badge".to_string();
                    work.materials.push(mat);
                    let idx = work.materials.len() - 1;
                    made.insert(host_material, idx);
                    idx
                }
            };
            let lod = work.meshes[mi].lod;
            match work.badge_on_mesh(spec, mi, host_material, badge_mat) {
                Ok(r) => {
                    if n == 0 {
                        report.material_index = badge_mat;
                        let last = work.meshes[mi].parts.len() - 1;
                        report.emblem = work.badge_emblem_brightness(mi, last);
                        if let Some(e) = report.emblem {
                            if e.mean_emblem < EMBLEM_WARN_BELOW {
                                report.warnings.push(format!(
                                    "the host diffuse texture is dark under the badge (mean luminance {:.2}): a white player emblem will render at about {:.0}% brightness in game. The emblem is lit by the hull texture; retail badges sit on a light plate (luminance >= 0.5). Paint a light area there or move the badge.",
                                    e.mean_luma,
                                    e.mean_emblem * 100.0
                                ));
                            }
                        }
                    }
                    report.per_lod.push((lod, r.clipped, r.patch_tris));
                    report.warnings.extend(r.warnings.into_iter().map(|w| if n == 0 { w } else { format!("LOD {}: {}", lod, w) }));
                }
                Err(e) if n == 0 => return Err(e),
                Err(e) => report.warnings.push(format!("LOD {}: {} (skipped)", lod, e)),
            }
        }
        // Drop badge materials that ended up unused (a LOD that failed after its material was made).
        let used: HashSet<usize> = work.meshes.iter().flat_map(|m| m.parts.iter().map(|p| p.material_index)).collect();
        if !used.contains(&report.material_index) {
            return Err("internal error: badge material unused".to_string());
        }
        *self = work;
        Ok(report)
    }

    fn badge_on_mesh(&mut self, spec: &BadgeSpec, mi: usize, host_material: usize, badge_mat: usize) -> Result<MeshResult, String> {
        let g = joint_global(self, &self.meshes[mi].parent_name);
        let fr = local_frame(spec, &g)?;
        let mesh = &self.meshes[mi];

        // Refuse to overlap an existing badge part.
        for part in &mesh.parts {
            if self.materials.get(part.material_index).map_or(false, |m| m.shader_name.eq_ignore_ascii_case("badge")) {
                for v in &part.vertices {
                    let (x, y, d) = fr.xy(pos(v));
                    if x.abs() < fr.h && y.abs() < fr.h && d.abs() < fr.size {
                        return Err("the footprint overlaps an existing badge".to_string());
                    }
                }
            }
        }

        // Candidate triangles of the host material that intersect the footprint prism.
        let mut tris: Vec<HostTri> = Vec::new();
        for (pi, part) in mesh.parts.iter().enumerate() {
            if part.material_index != host_material {
                continue;
            }
            for t in part.indices.chunks(3) {
                if t.len() == 3 && t.iter().all(|&i| (i as usize) < part.vertices.len()) {
                    tris.push(HostTri { part: pi, idx: [t[0] as usize, t[1] as usize, t[2] as usize] });
                }
            }
        }
        let vert = |t: &HostTri, k: usize| &mesh.parts[t.part].vertices[t.idx[k]];
        let mut candidate: Vec<bool> = vec![false; tris.len()];
        let mut seed: Option<(f32, usize)> = None;
        for (ti, t) in tris.iter().enumerate() {
            let vs = [vert(t, 0), vert(t, 1), vert(t, 2)];
            let Some(fnorm) = face_normal(vs) else { continue };
            if dot(fnorm, fr.n) < MAX_SELECT_DEVIATION_COS {
                continue;
            }
            if vs.iter().map(|v| fr.xy(pos(v)).2.abs()).fold(f64::MAX, f64::min) > fr.size {
                continue;
            }
            if clip_triangle(vs, &fr).inside.is_empty() {
                continue;
            }
            candidate[ti] = true;
            let p = [fr.c[0] as f32, fr.c[1] as f32, fr.c[2] as f32];
            let tp = [
                [vs[0].position.x, vs[0].position.y, vs[0].position.z],
                [vs[1].position.x, vs[1].position.y, vs[1].position.z],
                [vs[2].position.x, vs[2].position.y, vs[2].position.z],
            ];
            let (d2, _) = closest_point_on_triangle(p, &tp);
            if seed.map_or(true, |(best, _)| d2 < best) {
                seed = Some((d2, ti));
            }
        }
        let Some((_, seed)) = seed else {
            return Err("no hull triangle of the host material lies under the footprint".to_string());
        };

        // Connected selection (shared positions) so the far side of a thin hull is never taken.
        let key = |t: &HostTri, k: usize| {
            let p = vert(t, k).position.clone();
            ((p.x * 1000.0).round() as i64, (p.y * 1000.0).round() as i64, (p.z * 1000.0).round() as i64)
        };
        let mut by_pos: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
        for (ti, t) in tris.iter().enumerate() {
            if candidate[ti] {
                for k in 0..3 {
                    by_pos.entry(key(t, k)).or_default().push(ti);
                }
            }
        }
        let mut selected = vec![false; tris.len()];
        let mut queue = VecDeque::from([seed]);
        selected[seed] = true;
        while let Some(ti) = queue.pop_front() {
            for k in 0..3 {
                if let Some(list) = by_pos.get(&key(&tris[ti], k)) {
                    for &nb in list {
                        if !selected[nb] {
                            selected[nb] = true;
                            queue.push_back(nb);
                        }
                    }
                }
            }
        }

        // Clip.
        let mut warnings = Vec::new();
        let mut wrap_warned = false;
        let mut patch_tris_v: Vec<[HODVertex; 3]> = Vec::new();
        let mut hull_new: HashMap<usize, Vec<[HODVertex; 3]>> = HashMap::new(); // part -> new triangles
        let mut removed: HashSet<(usize, usize)> = HashSet::new(); // (part, triangle start index in indices)
        let mut clipped = 0usize;
        let mut reg: HashMap<EdgeKey, Vec<HODVertex>> = HashMap::new();
        // Map host triangle back to its index-buffer offset.
        let mut offsets: Vec<(usize, usize)> = Vec::with_capacity(tris.len());
        for (pi, part) in mesh.parts.iter().enumerate() {
            if part.material_index != host_material {
                continue;
            }
            for (ci, t) in part.indices.chunks(3).enumerate() {
                if t.len() == 3 && t.iter().all(|&i| (i as usize) < part.vertices.len()) {
                    offsets.push((pi, ci * 3));
                }
            }
        }
        for (ti, t) in tris.iter().enumerate() {
            if !selected[ti] {
                continue;
            }
            let vs = [vert(t, 0), vert(t, 1), vert(t, 2)];
            if !wrap_warned && face_normal(vs).map_or(false, |n| dot(n, fr.n) < WARN_DEVIATION_COS) {
                warnings.push("the footprint wraps a corner (hull surface turns more than 45 degrees); UV1 will be distorted there".to_string());
                wrap_warned = true;
            }
            let Clipped { inside, outsides, edge_cuts } = clip_triangle(vs, &fr);
            clipped += 1;
            removed.insert(offsets[ti]);
            if inside.len() >= 3 {
                patch_tris_v.extend(triangulate(&inside));
            }
            if spec.cut_hole {
                for poly in outsides {
                    hull_new.entry(t.part).or_default().extend(triangulate(&poly));
                }
                for (k, v) in edge_cuts {
                    let list = reg.entry(k).or_default();
                    if !list.iter().any(|p| same_pos(p, &v)) {
                        list.push(v);
                    }
                }
            }
        }
        // Conform unselected host triangles that share a cut edge (avoids T-junction cracks).
        if spec.cut_hole && !reg.is_empty() {
            for (ti, t) in tris.iter().enumerate() {
                if selected[ti] {
                    continue;
                }
                let vs = [vert(t, 0).clone(), vert(t, 1).clone(), vert(t, 2).clone()];
                if (0..3).any(|e| reg.contains_key(&edge_key(&vs[e], &vs[(e + 1) % 3]))) {
                    removed.insert(offsets[ti]);
                    hull_new.entry(t.part).or_default().extend(conform_triangle(vs, &reg));
                }
            }
        }
        if patch_tris_v.is_empty() {
            return Err("the footprint produced no badge triangles".to_string());
        }

        // Warn when other (non-host, non-badge) geometry also lies under the footprint.
        'other: for part in &mesh.parts {
            if part.material_index == host_material || part.material_index == badge_mat {
                continue;
            }
            for t in part.indices.chunks(3) {
                if t.len() == 3 && t.iter().all(|&i| (i as usize) < part.vertices.len()) {
                    let vs = [&part.vertices[t[0] as usize], &part.vertices[t[1] as usize], &part.vertices[t[2] as usize]];
                    if face_normal(vs).map_or(false, |n| dot(n, fr.n) > MAX_SELECT_DEVIATION_COS)
                        && vs.iter().map(|v| fr.xy(pos(v)).2.abs()).fold(f64::MAX, f64::min) <= fr.size * 0.05
                        && !clip_triangle(vs, &fr).inside.is_empty()
                    {
                        warnings.push("another material also lies under the footprint; only the host hull material was cut".to_string());
                        break 'other;
                    }
                }
            }
        }

        // Build the badge part (indexed, UV1 from the footprint coordinates).
        let host_mask = mesh.parts.iter().find(|p| p.material_index == host_material).map(|p| p.vertex_mask).unwrap_or(0x1b);
        let mut patch = HODMeshPart { material_index: badge_mat, vertex_mask: host_mask | 0x10, vertices: Vec::new(), indices: Vec::new() };
        let mut seen: HashMap<[u32; 5], u16> = HashMap::new();
        for tri in &patch_tris_v {
            for v in tri {
                let uv = v.uv.clone().unwrap_or(Vector2 { u: 0.0, v: 0.0 });
                let k = [v.position.x.to_bits(), v.position.y.to_bits(), v.position.z.to_bits(), uv.u.to_bits(), uv.v.to_bits()];
                let idx = match seen.get(&k) {
                    Some(&i) => i,
                    None => {
                        let (x, y, _) = fr.xy(pos(v));
                        let mut nv = v.clone();
                        nv.uv1 = Some(Vector2 {
                            u: ((x / fr.size + 0.5).clamp(0.0, 1.0)) as f32,
                            v: ((y / fr.size + 0.5).clamp(0.0, 1.0)) as f32,
                        });
                        nv.uv2 = None;
                        if patch.vertices.len() >= u16::MAX as usize {
                            return Err("badge patch exceeds the 16-bit index range".to_string());
                        }
                        patch.vertices.push(nv);
                        let i = (patch.vertices.len() - 1) as u16;
                        seen.insert(k, i);
                        i
                    }
                };
                patch.indices.push(idx);
            }
        }
        let patch_tri_count = patch.indices.len() / 3;

        // Rebuild the hull parts (mutation starts here).
        let mesh = &mut self.meshes[mi];
        if spec.cut_hole {
            for pi in 0..mesh.parts.len() {
                let touched = removed.iter().any(|(p, _)| *p == pi);
                if !touched {
                    continue;
                }
                let part = &mut mesh.parts[pi];
                let mut keep_idx: Vec<u16> = Vec::new();
                for (ci, t) in part.indices.chunks(3).enumerate() {
                    if !removed.contains(&(pi, ci * 3)) {
                        keep_idx.extend_from_slice(t);
                    }
                }
                if let Some(new_tris) = hull_new.get(&pi) {
                    for tri in new_tris {
                        for v in tri {
                            if part.vertices.len() >= u16::MAX as usize {
                                return Err("hull part exceeds the 16-bit index range after clipping".to_string());
                            }
                            part.vertices.push(v.clone());
                            keep_idx.push((part.vertices.len() - 1) as u16);
                        }
                    }
                }
                // Compact unreferenced vertices.
                let mut remap: Vec<Option<u16>> = vec![None; part.vertices.len()];
                let mut new_vertices = Vec::new();
                for idx in keep_idx.iter_mut() {
                    let old = *idx as usize;
                    *idx = match remap[old] {
                        Some(n) => n,
                        None => {
                            new_vertices.push(part.vertices[old].clone());
                            let n = (new_vertices.len() - 1) as u16;
                            remap[old] = Some(n);
                            n
                        }
                    };
                }
                part.vertices = new_vertices;
                part.indices = keep_idx;
            }
        }
        mesh.parts.push(patch);
        Ok(MeshResult { clipped, patch_tris: patch_tri_count, warnings })
    }
}

/// Emblem brightness below which `add_badge` warns (a white emblem is drawn at less than this share of full colour).
/// Retail badge plates measure about 0.45 luminance / 0.75-0.95 emblem brightness (hgn_* ships), so 0.6 only flags clearly dark spots.
const EMBLEM_WARN_BELOW: f32 = 0.6;

impl HODModel {
    /// Estimate the colour a pure white player emblem gets on a badge part, by sampling the DIFF texture
    /// (`texture_maps[0]`) of the part's material at its UV0, exactly as the retail `sob_ship.frag` does:
    /// `emblem = mix(clamp(L*3 - 0.5, 0, 1) * badge, 1, clamp(L*2 - 1, 0, 1))` with `L` the diffuse luminance
    /// (default paint style: scale 3, offset 0.5). A light plate under the patch gives a full white emblem; a dark
    /// texture area turns it dark/black. Returns `None` without pixel data or UV0.
    pub fn badge_emblem_brightness(&self, mesh: usize, part: usize) -> Option<EmblemBrightness> {
        self.badge_emblem_brightness_with(mesh, part, false)
    }

    pub(crate) fn badge_emblem_brightness_with(&self, mesh: usize, part: usize, flip_v: bool) -> Option<EmblemBrightness> {
        use crate::texture_codec::{decode_texture_png_rgba, texture_name_key};
        let p = self.meshes.get(mesh)?.parts.get(part)?;
        let mat = self.materials.get(p.material_index)?;
        let key = texture_name_key(mat.texture_maps.first()?);
        let tex = self.textures.iter().find(|t| texture_name_key(&t.name) == key)?;
        let (px, w, h) = decode_texture_png_rgba(tex).ok()??;
        if w == 0 || h == 0 {
            return None;
        }
        let sample = |u: f32, v: f32| -> f64 {
            let (u, v) = (u - u.floor(), v - v.floor());
            let x = ((u * w as f32) as u32).min(w - 1);
            // Row 0 of the decoded image is the top; v = 1 is the top row (three.js flipY = true), so v is inverted.
            let vv = if flip_v { v } else { 1.0 - v };
            let y = ((vv * h as f32) as u32).min(h - 1);
            let i = ((y * w + x) * 4) as usize;
            (0.299 * px[i] as f64 + 0.587 * px[i + 1] as f64 + 0.114 * px[i + 2] as f64) / 255.0
        };
        const N: usize = 12;
        let (mut luma_sum, mut emblem_sum, mut weight_sum) = (0.0f64, 0.0f64, 0.0f64);
        for t in p.indices.chunks(3) {
            if t.len() < 3 {
                continue;
            }
            let uv = |i: u16| p.vertices.get(i as usize).and_then(|v| v.uv.as_ref()).map(|u| (u.u as f64, u.v as f64));
            let (Some(a), Some(b), Some(c)) = (uv(t[0]), uv(t[1]), uv(t[2])) else { return None };
            let area = ((b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)).abs() / 2.0;
            if area <= 0.0 {
                continue;
            }
            let (mut l, mut e, mut n) = (0.0, 0.0, 0.0);
            for i in 0..=N {
                for j in 0..=(N - i) {
                    let (s, r) = ((i as f64 + 0.33) / (N as f64 + 1.0), (j as f64 + 0.33) / (N as f64 + 1.0));
                    let (s, r) = if s + r > 1.0 { (1.0 - s, 1.0 - r) } else { (s, r) };
                    let (u, v) = (a.0 + s * (b.0 - a.0) + r * (c.0 - a.0), a.1 + s * (b.1 - a.1) + r * (c.1 - a.1));
                    let lum = sample(u as f32, v as f32);
                    let lo = (lum * 3.0 - 0.5).clamp(0.0, 1.0);
                    let hi = (lum * 2.0 - 1.0).clamp(0.0, 1.0);
                    l += lum;
                    e += lo * (1.0 - hi) + hi;
                    n += 1.0;
                }
            }
            luma_sum += area * l / n;
            emblem_sum += area * e / n;
            weight_sum += area;
        }
        if weight_sum <= 0.0 {
            return None;
        }
        Some(EmblemBrightness { mean_luma: (luma_sum / weight_sum) as f32, mean_emblem: (emblem_sum / weight_sum) as f32 })
    }
}

/// The `ship`-shader material with the most vertices in mesh `mi`.
fn dominant_ship_material(model: &HODModel, mi: usize) -> Option<usize> {
    let mut counts: Vec<(usize, usize)> = Vec::new();
    for part in &model.meshes[mi].parts {
        if model.materials.get(part.material_index).map_or(false, |m| m.shader_name.eq_ignore_ascii_case("ship")) {
            match counts.iter_mut().find(|(m, _)| *m == part.material_index) {
                Some(c) => c.1 += part.vertices.len(),
                None => counts.push((part.material_index, part.vertices.len())),
            }
        }
    }
    counts.into_iter().max_by_key(|(_, n)| *n).map(|(m, _)| m)
}

fn unique_material_name(model: &HODModel, base: &str) -> String {
    let taken = |n: &str| model.materials.iter().any(|m| m.name.eq_ignore_ascii_case(n));
    if !taken(base) {
        return base.to_string();
    }
    let mut i = 2;
    loop {
        let n = format!("{}_{}", base, i);
        if !taken(&n) {
            return n;
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vtx(x: f32, y: f32, z: f32, normal: Option<[f32; 3]>) -> HODVertex {
        HODVertex {
            position: Vector3 { x, y, z },
            normal: normal.map(|n| Vector3 { x: n[0], y: n[1], z: n[2] }),
            color: None,
            uv: Some(Vector2 { u: x / 20.0, v: y / 20.0 }),
            uv1: None,
            uv2: None,
            tangent: None,
            binormal: None,
            skinning_data: None,
        }
    }

    /// `n` x `n` grid of unit cells, z = f(x), two triangles per cell with alternating diagonals.
    fn grid(n: usize, f: impl Fn(f32) -> f32, normal: Option<[f32; 3]>, flip: bool) -> HODMeshPart {
        let mut vertices = Vec::new();
        for y in 0..=n {
            for x in 0..=n {
                vertices.push(vtx(x as f32, y as f32, f(x as f32), normal));
            }
        }
        let at = |x: usize, y: usize| (y * (n + 1) + x) as u16;
        let mut indices = Vec::new();
        for y in 0..n {
            for x in 0..n {
                let (a, b, c, d) = (at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1));
                let quad: [[u16; 3]; 2] = if (x + y) % 2 == 0 { [[a, b, c], [b, d, c]] } else { [[a, b, d], [a, d, c]] };
                for t in quad {
                    if flip {
                        indices.extend_from_slice(&[t[0], t[2], t[1]]);
                    } else {
                        indices.extend_from_slice(&t);
                    }
                }
            }
        }
        HODMeshPart { material_index: 0, vertex_mask: 0x0b, vertices, indices }
    }

    fn model_with(parts: Vec<HODMeshPart>) -> HODModel {
        let mut model = HODModel::new();
        model.materials = vec![HODMaterial {
            name: "Hull".to_string(),
            shader_name: "ship".to_string(),
            texture_maps: vec!["D".to_string(), "G".to_string(), "T".to_string(), "N".to_string()],
            parameters: Vec::new(),
            params: Vec::new(),
        }];
        model.meshes = vec![HODMesh { name: "Root_mesh".to_string(), parent_name: "Root".to_string(), lod: 0, has_mult_tags: false, parts }];
        model
    }

    fn spec(center: [f32; 3], up: [f32; 3], size: f32) -> BadgeSpec {
        BadgeSpec {
            center,
            normal: [0.0, 0.0, 1.0],
            up,
            size,
            host_mesh: 0,
            host_material: 0,
            material_name: "Badge_MAT".to_string(),
            cut_hole: true,
            all_lods: true,
            mirror_x: false,
        }
    }

    fn area(part: &HODMeshPart) -> f64 {
        part.indices
            .chunks(3)
            .map(|t| {
                let p = |i: u16| pos(&part.vertices[i as usize]);
                dot(cross(sub(p(t[1]), p(t[0])), sub(p(t[2]), p(t[0]))), [0.0, 0.0, 1.0]).abs() / 2.0
            })
            .sum()
    }

    /// Every undirected edge must be used by exactly two triangles, except edges on the grid border.
    fn assert_watertight(model: &HODModel, n: f32) {
        let mut edges: HashMap<[(u32, u32, u32); 2], usize> = HashMap::new();
        for part in &model.meshes[0].parts {
            for t in part.indices.chunks(3) {
                for k in 0..3 {
                    let a = pos_key([part.vertices[t[k] as usize].position.x, part.vertices[t[k] as usize].position.y, part.vertices[t[k] as usize].position.z]);
                    let b = pos_key([part.vertices[t[(k + 1) % 3] as usize].position.x, part.vertices[t[(k + 1) % 3] as usize].position.y, part.vertices[t[(k + 1) % 3] as usize].position.z]);
                    let key = if a <= b { [a, b] } else { [b, a] };
                    *edges.entry(key).or_default() += 1;
                }
            }
        }
        let on_border = |k: (u32, u32, u32)| {
            let (x, y) = (f32::from_bits(k.0), f32::from_bits(k.1));
            x == 0.0 || x == n || y == 0.0 || y == n
        };
        for (e, count) in &edges {
            let border = on_border(e[0]) && on_border(e[1]) && {
                let (a, b) = ((f32::from_bits(e[0].0), f32::from_bits(e[0].1)), (f32::from_bits(e[1].0), f32::from_bits(e[1].1)));
                (a.0 == b.0 && (a.0 == 0.0 || a.0 == n)) || (a.1 == b.1 && (a.1 == 0.0 || a.1 == n))
            };
            assert_eq!(*count, if border { 1 } else { 2 }, "edge {:?} used {} times (crack or overlap)", e, count);
        }
    }

    #[test]
    fn axis_aligned_footprint_splits_without_losing_area() {
        let mut model = model_with(vec![grid(20, |_| 0.0, Some([0.0, 0.0, 1.0]), false)]);
        let rep = model.add_badge(&spec([10.3, 9.7, 0.0], [0.0, 1.0, 0.0], 5.0)).unwrap();
        let parts = &model.meshes[0].parts;
        assert_eq!(parts.len(), 2);
        assert!((area(&parts[1]) - 25.0).abs() < 1e-3, "patch area {}", area(&parts[1]));
        assert!((area(&parts[0]) + area(&parts[1]) - 400.0).abs() < 1e-3);
        assert_eq!(rep.per_lod.len(), 1);
        assert_watertight(&model, 20.0);
    }

    #[test]
    fn rotated_footprint_is_watertight() {
        let mut model = model_with(vec![grid(20, |_| 0.0, Some([0.0, 0.0, 1.0]), false)]);
        model.add_badge(&spec([9.4, 10.2, 0.0], [1.0, 1.0, 0.0], 6.0)).unwrap();
        let parts = &model.meshes[0].parts;
        assert!((area(&parts[1]) - 36.0).abs() < 1e-3, "patch area {}", area(&parts[1]));
        assert!((area(&parts[0]) + area(&parts[1]) - 400.0).abs() < 1e-3);
        assert_watertight(&model, 20.0);
    }

    #[test]
    fn uv1_spans_zero_to_one_and_uv0_follows_the_hull() {
        let mut model = model_with(vec![grid(20, |_| 0.0, Some([0.0, 0.0, 1.0]), false)]);
        model.add_badge(&spec([10.0, 10.0, 0.0], [0.0, 1.0, 0.0], 4.0)).unwrap();
        let patch = &model.meshes[0].parts[1];
        let find = |x: f32, y: f32| patch.vertices.iter().find(|v| v.position.x == x && v.position.y == y).expect("corner vertex");
        // right = up x normal = +x, so u grows with x and v with y.
        let c = find(8.0, 8.0);
        assert_eq!((c.uv1.as_ref().unwrap().u, c.uv1.as_ref().unwrap().v), (0.0, 0.0));
        assert!((c.uv.as_ref().unwrap().u - 0.4).abs() < 1e-6);
        let c = find(12.0, 12.0);
        assert_eq!((c.uv1.as_ref().unwrap().u, c.uv1.as_ref().unwrap().v), (1.0, 1.0));
        let c = find(12.0, 8.0);
        assert_eq!((c.uv1.as_ref().unwrap().u, c.uv1.as_ref().unwrap().v), (1.0, 0.0));
        assert!(patch.vertices.iter().all(|v| {
            let u = v.uv1.as_ref().unwrap();
            (0.0..=1.0).contains(&u.u) && (0.0..=1.0).contains(&u.v)
        }));
        // Rotating "up" by 90 degrees rotates the emblem: v now runs along -x.
        let mut model = model_with(vec![grid(20, |_| 0.0, Some([0.0, 0.0, 1.0]), false)]);
        model.add_badge(&spec([10.0, 10.0, 0.0], [-1.0, 0.0, 0.0], 4.0)).unwrap();
        let patch = &model.meshes[0].parts[1];
        let c = patch.vertices.iter().find(|v| v.position.x == 8.0 && v.position.y == 8.0).unwrap();
        // right = up x n = (-1,0,0)x(0,0,1) = (0,1,0): u grows with y; v grows toward -x.
        assert_eq!((c.uv1.as_ref().unwrap().u, c.uv1.as_ref().unwrap().v), (0.0, 1.0));
    }

    #[test]
    fn material_mask_and_compile_keep_uv1() {
        let mut model = model_with(vec![grid(20, |_| 0.0, Some([0.0, 0.0, 1.0]), false)]);
        let rep = model.add_badge(&spec([10.0, 10.0, 0.0], [0.0, 1.0, 0.0], 4.0)).unwrap();
        let mat = &model.materials[rep.material_index];
        assert_eq!(mat.shader_name, "badge");
        assert_eq!(mat.name, "Badge_MAT");
        assert_eq!(mat.texture_maps, model.materials[0].texture_maps);
        let patch = &model.meshes[0].parts[1];
        assert_eq!(patch.material_index, rep.material_index);
        assert_eq!(patch.vertex_mask & 0x10, 0x10);
        assert_eq!(model.meshes[0].parts[0].vertex_mask & 0x10, 0);
        let compiled = crate::compiler::compile_model_meshes(&mut model);
        let cp = &compiled[0].new_parts[1];
        assert_eq!(cp.vertex_mask & 0x10, 0x10, "compiler dropped the UV1 bit");
        assert!(cp.vertices.iter().all(|v| v.uv1.is_some()));
    }

    #[test]
    fn corner_wrap_warns_but_far_side_is_ignored() {
        // Roof: flat for x <= 10, then rising at 60 degrees.
        let roof = |x: f32| if x > 10.0 { (x - 10.0) * 3.0f32.sqrt() } else { 0.0 };
        let mut model = model_with(vec![grid(20, roof, None, false)]);
        let rep = model.add_badge(&spec([10.0, 10.0, 0.0], [0.0, 1.0, 0.0], 4.0)).unwrap();
        assert!(rep.warnings.iter().any(|w| w.contains("wraps a corner")), "{:?}", rep.warnings);

        // A back sheet facing away (reversed winding) right behind the front one must not be cut.
        let mut back = grid(20, |_| -0.5, None, true);
        back.material_index = 0;
        let mut model = model_with(vec![grid(20, |_| 0.0, None, false), back]);
        let before = area(&model.meshes[0].parts[1]);
        model.add_badge(&spec([10.0, 10.0, 0.0], [0.0, 1.0, 0.0], 4.0)).unwrap();
        assert_eq!(area(&model.meshes[0].parts[1]), before);
    }

    #[test]
    fn errors_leave_the_model_untouched() {
        let mut model = model_with(vec![grid(20, |_| 0.0, None, false)]);
        let snapshot = serde_json::to_string(&model).unwrap();
        // Off the hull.
        assert!(model.add_badge(&spec([100.0, 100.0, 0.0], [0.0, 1.0, 0.0], 4.0)).is_err());
        // Up parallel to the normal.
        assert!(model.add_badge(&spec([10.0, 10.0, 0.0], [0.0, 0.0, 1.0], 4.0)).is_err());
        // Non-ship host.
        model.materials[0].shader_name = "thruster".to_string();
        assert!(model.add_badge(&spec([10.0, 10.0, 0.0], [0.0, 1.0, 0.0], 4.0)).is_err());
        model.materials[0].shader_name = "ship".to_string();
        assert_eq!(serde_json::to_string(&model).unwrap(), snapshot);
        // A second badge on the first is refused.
        model.add_badge(&spec([10.0, 10.0, 0.0], [0.0, 1.0, 0.0], 4.0)).unwrap();
        assert!(model.add_badge(&spec([11.0, 10.0, 0.0], [0.0, 1.0, 0.0], 4.0)).unwrap_err().contains("overlaps"));
    }

    #[test]
    fn badge_repeats_on_other_lods() {
        let mut model = model_with(vec![grid(20, |_| 0.0, None, false)]);
        let mut lod1 = model.meshes[0].clone();
        lod1.lod = 1;
        lod1.parts = vec![grid(10, |_| 0.0, None, false)];
        for v in &mut lod1.parts[0].vertices {
            v.position.x *= 2.0;
            v.position.y *= 2.0;
        }
        model.meshes.push(lod1);
        let rep = model.add_badge(&spec([10.0, 10.0, 0.0], [0.0, 1.0, 0.0], 4.0)).unwrap();
        assert_eq!(rep.per_lod.len(), 2);
        assert_eq!(model.meshes[1].parts.len(), 2);
        let patch_area = area(&model.meshes[1].parts[1]);
        assert!((patch_area - 16.0).abs() < 1e-3, "{}", patch_area);
        assert_eq!(model.materials.iter().filter(|m| m.shader_name == "badge").count(), 1);
    }

    fn solid_texture(name: &str, rows: &[[u8; 3]]) -> HODTexture {
        // 4 pixels wide, one row per entry (top first), as the decoded PNG.
        let mut px = Vec::new();
        for row in rows {
            for _ in 0..4 {
                px.extend_from_slice(&[row[0], row[1], row[2], 255]);
            }
        }
        let b64 = crate::texture_codec::encode_b64_png_thumbnail(&px, 4, rows.len() as u32, 8192).unwrap();
        HODTexture { name: name.to_string(), width: 4, height: rows.len() as u32, format: "DXT1".to_string(), png_preview: None, png_data: Some(b64), source_path: None }
    }

    #[test]
    fn dark_hull_texture_under_the_badge_warns_and_light_does_not() {
        for (grey, expect_warning) in [(20u8, true), (240u8, false)] {
            let mut model = model_with(vec![grid(20, |_| 0.0, None, false)]);
            model.textures = vec![solid_texture("D", &[[grey, grey, grey]; 4])];
            let rep = model.add_badge(&spec([10.0, 10.0, 0.0], [0.0, 1.0, 0.0], 4.0)).unwrap();
            let e = rep.emblem.expect("brightness is measured when the diffuse has pixels");
            assert_eq!(rep.warnings.iter().any(|w| w.contains("dark under the badge")), expect_warning, "{:?}", rep);
            if expect_warning {
                assert!(e.mean_emblem < 0.1, "{:?}", e);
            } else {
                assert!(e.mean_emblem > 0.99, "{:?}", e);
            }
        }
    }

    #[test]
    fn emblem_sampling_uses_v_up_like_the_viewport() {
        // Texture: top half white, bottom half black. v = 1 is the TOP row (three.js flipY).
        let rows = [[255u8, 255, 255], [255, 255, 255], [0, 0, 0], [0, 0, 0]];
        // Hull uv.v = y / 20: a patch at y ~ 16 samples v ~ 0.8 (top = white), at y ~ 4 samples v ~ 0.2 (bottom = black).
        for (y, bright) in [(16.0f32, true), (4.0f32, false)] {
            let mut model = model_with(vec![grid(20, |_| 0.0, None, false)]);
            model.textures = vec![solid_texture("D", &rows)];
            let rep = model.add_badge(&spec([10.0, y, 0.0], [0.0, 1.0, 0.0], 2.0)).unwrap();
            let e = rep.emblem.unwrap();
            assert_eq!(e.mean_emblem > 0.9, bright, "y = {} -> {:?}", y, e);
        }
    }
}
