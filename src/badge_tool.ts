// Helpers for the badge tool (docs/hod2-reverse-engineering/badge-tool-design-spec.md).
// Frame convention shared with the Rust core (`parser/src/badge.rs`): `right = up x normal`,
// UV1 = (x / size + 0.5, y / size + 0.5) with x along `right` and y along `up`.
import * as THREE from "three";

/** Footprint placed in ship space; the field names match the Rust `BadgeSpec`. */
export interface BadgePlacement {
  center: [number, number, number];
  normal: [number, number, number];
  up: [number, number, number];
  size: number;
  host_mesh: number;
  host_material: number;
  /** Display only: "<mesh> / <material>". */
  host_label: string;
}

export const BADGE_ROTATE_STEP_DEG = 5;
export const BADGE_ROTATE_FINE_STEP_DEG = 1;
export const BADGE_SCALE_STEP = 1.08;

/**
 * "Up" of the emblem for a surface normal and a user rotation. At angle 0 it is the ship's +Y
 * projected onto the surface (or -Z on near-horizontal surfaces), then turned about the normal.
 */
export function badgeUp(normal: THREE.Vector3, angleRad: number): THREE.Vector3 {
  const n = normal.clone().normalize();
  const ref = Math.abs(n.y) < 0.95 ? new THREE.Vector3(0, 1, 0) : new THREE.Vector3(0, 0, -1);
  const up = ref.sub(n.clone().multiplyScalar(ref.dot(n))).normalize();
  return up.applyAxisAngle(n, angleRad);
}

/** Orientation for `DecalGeometry`: projector x = right, y = up, z = normal (projection axis). */
export function badgeEuler(normal: THREE.Vector3, up: THREE.Vector3): THREE.Euler {
  const right = new THREE.Vector3().crossVectors(up, normal).normalize();
  const m = new THREE.Matrix4().makeBasis(right, up, normal);
  return new THREE.Euler().setFromRotationMatrix(m);
}

/** Outline + "up" arrow. White on transparent so the material colour tints it (cyan valid, red invalid). */
export function makeFootprintTexture(): THREE.CanvasTexture {
  const c = document.createElement("canvas");
  c.width = c.height = 256;
  const g = c.getContext("2d")!;
  g.fillStyle = "rgba(255,255,255,0.22)";
  g.fillRect(0, 0, 256, 256);
  g.strokeStyle = "rgba(255,255,255,1)";
  g.lineWidth = 8;
  g.strokeRect(4, 4, 248, 248);
  // Arrow toward +v (canvas top = v 1 because CanvasTexture.flipY is true).
  g.fillStyle = "rgba(255,255,255,0.95)";
  g.beginPath();
  g.moveTo(128, 22);
  g.lineTo(176, 92);
  g.lineTo(144, 92);
  g.lineTo(144, 150);
  g.lineTo(112, 150);
  g.lineTo(112, 92);
  g.lineTo(80, 92);
  g.closePath();
  g.fill();
  // Small corner tick at the bottom-left (u = 0, v = 0) so a mirrored emblem is also visible.
  g.fillRect(14, 206, 36, 8);
  g.fillRect(14, 206, 8, 36);
  const tex = new THREE.CanvasTexture(c);
  tex.colorSpace = THREE.SRGBColorSpace;
  return tex;
}

export function nextBadgeMaterialName(existing: string[]): string {
  const taken = new Set(existing.map((n) => n.toLowerCase()));
  for (let i = 1; i < 1000; i++) {
    const n = `Badge${i}_MAT`;
    if (!taken.has(n.toLowerCase())) return n;
  }
  return "Badge_MAT";
}

/** Same limits as `parser/src/badge.rs` (MAX_SELECT_DEVIATION_COS): triangles turned further than ~80 degrees away from the hit normal are not cut. */
export const BADGE_MAX_SELECT_DEVIATION_COS = 0.17;

/** World-space positions of a mesh geometry (one entry per vertex), for repeated footprint queries. */
export function worldPositions(mesh: THREE.Mesh): Float32Array {
  const pos = mesh.geometry.getAttribute("position") as THREE.BufferAttribute;
  const out = new Float32Array(pos.count * 3);
  const v = new THREE.Vector3();
  for (let i = 0; i < pos.count; i++) {
    v.fromBufferAttribute(pos, i).applyMatrix4(mesh.matrixWorld);
    out[i * 3] = v.x;
    out[i * 3 + 1] = v.y;
    out[i * 3 + 2] = v.z;
  }
  return out;
}

/**
 * Triangles of `mesh` the badge cut would consider around a footprint: close to the footprint plane and not turned
 * away from the hit normal (the same filter the Rust core uses), so the decal preview shows what will actually be
 * cut instead of every surface inside the projector box. Also keeps the decal projection cheap on big hulls.
 * Like the Rust core only the triangles connected (shared positions) to the hit triangle `seedFace` are kept, so a
 * second hull layer lying below the surface is not previewed. Returns an index subset sharing the mesh's vertex
 * attributes, or null when nothing qualifies.
 */
export function footprintSubset(
  mesh: THREE.Mesh,
  world: Float32Array,
  point: THREE.Vector3,
  normal: THREE.Vector3,
  size: number,
  seedFace: number
): THREE.BufferGeometry | null {
  const index = mesh.geometry.getIndex();
  if (!index) return null;
  const reach2 = size * size * 2.25; // a triangle needs a vertex within 1.5 * size of the hit point
  const keep: number[] = [];
  const a = new THREE.Vector3(), b = new THREE.Vector3(), c = new THREE.Vector3();
  const ab = new THREE.Vector3(), ac = new THREE.Vector3();
  for (let t = 0; t + 2 < index.count; t += 3) {
    const i0 = index.getX(t), i1 = index.getX(t + 1), i2 = index.getX(t + 2);
    a.set(world[i0 * 3], world[i0 * 3 + 1], world[i0 * 3 + 2]);
    b.set(world[i1 * 3], world[i1 * 3 + 1], world[i1 * 3 + 2]);
    c.set(world[i2 * 3], world[i2 * 3 + 1], world[i2 * 3 + 2]);
    if (a.distanceToSquared(point) > reach2 && b.distanceToSquared(point) > reach2 && c.distanceToSquared(point) > reach2) continue;
    ab.subVectors(b, a);
    ac.subVectors(c, a);
    const fn = ab.cross(ac);
    const len = fn.length();
    if (len < 1e-12 || fn.dot(normal) / len < BADGE_MAX_SELECT_DEVIATION_COS) continue;
    const near = Math.min(Math.abs(a.sub(point).dot(normal)), Math.abs(b.sub(point).dot(normal)), Math.abs(c.sub(point).dot(normal)));
    if (near > size) continue;
    keep.push(i0, i1, i2);
  }
  if (keep.length === 0) return null;

  // Connected component of the seed triangle (positions quantised to 1/1000 like the Rust selection).
  const triCount = keep.length / 3;
  const q = (vi: number) => `${Math.round(world[vi * 3] * 1000)},${Math.round(world[vi * 3 + 1] * 1000)},${Math.round(world[vi * 3 + 2] * 1000)}`;
  const byPos = new Map<string, number[]>();
  for (let t = 0; t < triCount; t++) {
    for (let k = 0; k < 3; k++) {
      const key = q(keep[t * 3 + k]);
      const list = byPos.get(key);
      if (list) list.push(t);
      else byPos.set(key, [t]);
    }
  }
  const seedStart = seedFace * 3;
  let seed = -1;
  for (let t = 0; t < triCount; t++) {
    if (index.getX(seedStart) === keep[t * 3] && index.getX(seedStart + 1) === keep[t * 3 + 1] && index.getX(seedStart + 2) === keep[t * 3 + 2]) {
      seed = t;
      break;
    }
  }
  let chosen = keep;
  if (seed >= 0) {
    const seen = new Uint8Array(triCount);
    const queue = [seed];
    seen[seed] = 1;
    const comp: number[] = [];
    while (queue.length) {
      const t = queue.pop()!;
      comp.push(keep[t * 3], keep[t * 3 + 1], keep[t * 3 + 2]);
      for (let k = 0; k < 3; k++) {
        for (const nb of byPos.get(q(keep[t * 3 + k]))!) {
          if (!seen[nb]) {
            seen[nb] = 1;
            queue.push(nb);
          }
        }
      }
    }
    chosen = comp;
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", mesh.geometry.getAttribute("position"));
  g.setIndex(new THREE.BufferAttribute(new Uint32Array(chosen), 1));
  return g;
}
