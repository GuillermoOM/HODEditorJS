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
  /** Display only: estimated brightness (0..1) of a white emblem here, from the host diffuse; undefined when unknown. */
  emblem?: number;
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

// ── Emblem brightness estimate (mirrors `HODModel::badge_emblem_brightness` in parser/src/badge.rs) ──
// sob_ship.frag (SOB_BADGE) scales the player emblem by the luminance L of the host diffuse under the patch:
//   emblem = mix(clamp(3L - 0.5, 0, 1) * badge, 1, clamp(2L - 1, 0, 1))   (default paint style: scale 3, offset 0.5)
// so a badge over dark texture renders dark/black. See docs/hod2-reverse-engineering/badge-authoring-guide.md (req. 7).

/** Same limit as the Rust warning (`EMBLEM_WARN_BELOW`): below this a white emblem is drawn at under 60% brightness. */
export const BADGE_EMBLEM_WARN_BELOW = 0.6;

export function emblemFactor(lum: number): number {
  const lo = Math.min(1, Math.max(0, lum * 3 - 0.5));
  const hi = Math.min(1, Math.max(0, lum * 2 - 1));
  return lo * (1 - hi) + hi;
}

/** Downscaled luminance image of a diffuse texture (row 0 = top, as decoded). */
export interface LumaImage {
  w: number;
  h: number;
  data: Uint8Array;
  /** `legacy_storage_y_flipped` of the texture: rows are stored bottom-first. */
  yFlipped: boolean;
}

export interface HitTriangleUV {
  pa: THREE.Vector3;
  pb: THREE.Vector3;
  pc: THREE.Vector3;
  ua: [number, number];
  ub: [number, number];
  uc: [number, number];
}

/**
 * Mean luminance and emblem brightness over the footprint square, mapping footprint points to UV0 with the affine map of
 * the HIT triangle (exact on a flat panel, an approximation across folds; the Rust core measures the real patch).
 */
export function estimateEmblem(
  tri: HitTriangleUV,
  center: THREE.Vector3,
  normal: THREE.Vector3,
  up: THREE.Vector3,
  size: number,
  img: LumaImage
): { meanLuma: number; meanEmblem: number } | null {
  const right = new THREE.Vector3().crossVectors(up, normal).normalize();
  const e1 = tri.pb.clone().sub(tri.pa);
  const e2 = tri.pc.clone().sub(tri.pa);
  const a = e1.dot(e1), b = e1.dot(e2), c = e2.dot(e2);
  const det = a * c - b * b;
  if (Math.abs(det) < 1e-18) return null;
  const N = 9;
  let l = 0, e = 0;
  const p = new THREE.Vector3(), d = new THREE.Vector3();
  for (let iy = 0; iy < N; iy++) {
    for (let ix = 0; ix < N; ix++) {
      const x = ((ix + 0.5) / N - 0.5) * size;
      const y = ((iy + 0.5) / N - 0.5) * size;
      p.copy(center).addScaledVector(right, x).addScaledVector(up, y);
      d.subVectors(p, tri.pa);
      const r1 = d.dot(e1), r2 = d.dot(e2);
      const s = (r1 * c - r2 * b) / det;
      const t = (r2 * a - r1 * b) / det;
      let u = tri.ua[0] + s * (tri.ub[0] - tri.ua[0]) + t * (tri.uc[0] - tri.ua[0]);
      let v = tri.ua[1] + s * (tri.ub[1] - tri.ua[1]) + t * (tri.uc[1] - tri.ua[1]);
      u -= Math.floor(u);
      v -= Math.floor(v);
      const px = Math.min(img.w - 1, Math.floor(u * img.w));
      const py = Math.min(img.h - 1, Math.floor((img.yFlipped ? v : 1 - v) * img.h));
      const lum = img.data[py * img.w + px] / 255;
      l += lum;
      e += emblemFactor(lum);
    }
  }
  return { meanLuma: l / (N * N), meanEmblem: e / (N * N) };
}

/** Finds a model texture by exact (case-insensitive) name. */
function findTexture<T extends { name: string }>(textures: T[] | undefined, name: string | undefined): T | undefined {
  if (!name) return undefined;
  const key = name.toLowerCase();
  return textures?.find((t) => t.name.toLowerCase() === key);
}

/**
 * Lazily decodes the diffuse (slot 0) texture of a material into a small luminance image. `get` returns the image, "pending"
 * while it decodes (then calls `onReady`), or null when the texture has no pixel data.
 */
export class DiffuseLumaCache {
  private cache = new Map<string, LumaImage | "pending" | null>();

  get(
    model: { materials: { texture_maps: string[] }[]; textures?: { name: string; png_data?: string | null; png_preview?: string | null; legacy_storage_y_flipped?: boolean }[] },
    materialIndex: number,
    onReady: () => void
  ): LumaImage | "pending" | null {
    const tex = findTexture(model.textures, model.materials[materialIndex]?.texture_maps?.[0]);
    const src = tex?.png_data || tex?.png_preview;
    if (!tex || !src) return null;
    const key = `${tex.name}|${tex.legacy_storage_y_flipped ? 1 : 0}|${src.length}`;
    const hit = this.cache.get(key);
    if (hit !== undefined) return hit;
    this.cache.set(key, "pending");
    const img = new Image();
    img.onload = () => {
      const scale = Math.min(1, 512 / Math.max(img.width, img.height));
      const w = Math.max(1, Math.round(img.width * scale));
      const h = Math.max(1, Math.round(img.height * scale));
      const canvas = document.createElement("canvas");
      canvas.width = w;
      canvas.height = h;
      const g = canvas.getContext("2d", { willReadFrequently: true })!;
      g.drawImage(img, 0, 0, w, h);
      const px = g.getImageData(0, 0, w, h).data;
      const lum = new Uint8Array(w * h);
      for (let i = 0; i < w * h; i++) lum[i] = Math.round(0.299 * px[i * 4] + 0.587 * px[i * 4 + 1] + 0.114 * px[i * 4 + 2]);
      this.cache.set(key, { w, h, data: lum, yFlipped: !!tex.legacy_storage_y_flipped });
      onReady();
    };
    img.onerror = () => {
      this.cache.set(key, null);
      onReady();
    };
    img.src = src.startsWith("data:") ? src : `data:image/png;base64,${src}`;
    return "pending";
  }
}
