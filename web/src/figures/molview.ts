/**
 * A ball-and-stick view of the molecular graph FrankenChemistry's SMILES reader returns: its atoms, one Kekulé
 * assignment of its bonds, its rings and the tri-state of every stereo element. The 3D layout is only a drawing
 * (a small distance-geometry relaxation done here, not a conformer FrankenChemistry computed); the graph is the
 * Rust's.
 */
import * as THREE from "three";
import { clamp, rng } from "./lib";
import { colourOf } from "./shared";
import { surround } from "../scenes/kit";

export interface Graph {
  atoms: { el: string; h: number; q: number; iso: number | null; ring: boolean }[];
  bonds: { a: number; b: number; o: number; aromatic: boolean; ring: boolean }[];
  stereo: { kind: string; atoms: number[]; state: "specified" | "unspecified" }[];
}

const COVALENT: Record<string, number> = { H: 0.31, C: 0.76, N: 0.71, O: 0.66, S: 1.05, P: 1.07, F: 0.57, Cl: 1.02, Br: 1.2, I: 1.39, Si: 1.11, B: 0.84 };

interface Atom {
  el: string;
  /** Index of the heavy atom an added hydrogen hangs from, or -1. */
  parent: number;
}

/** Atoms with their hydrogens made explicit, bonds as [a, b, order], and the rings as atom lists. */
function expand(g: Graph, withH: boolean) {
  const atoms: Atom[] = g.atoms.map((a) => ({ el: a.el, parent: -1 }));
  // Order 4 marks a bond drawn aromatic: it keeps its Kekulé order for drawing and a 1.5 length for layout.
  const bonds: [number, number, number][] = g.bonds.map((b) => [b.a, b.b, b.o === 5 ? 1 : b.o]);
  const aromatic = new Set(g.bonds.filter((b) => b.aromatic).map((b) => b.a * 4096 + b.b));
  if (withH)
    g.atoms.forEach((a, i) => {
      for (let k = 0; k < a.h; k++) {
        bonds.push([i, atoms.length, 1]);
        atoms.push({ el: "H", parent: i });
      }
    });
  return { atoms, bonds, aromatic };
}

/** The shortest cycle through each ring bond, deduplicated: enough to keep rings flat and regular. */
function rings(n: number, g: Graph) {
  const adj: number[][] = Array.from({ length: n }, () => []);
  for (const b of g.bonds) {
    adj[b.a]!.push(b.b);
    adj[b.b]!.push(b.a);
  }
  const seen = new Set<string>();
  const out: number[][] = [];
  for (const b of g.bonds) {
    if (!b.ring) continue;
    // Breadth-first from a to b without the bond itself.
    const prev = new Map<number, number>([[b.a, -1]]);
    const queue = [b.a];
    while (queue.length && !prev.has(b.b)) {
      const v = queue.shift()!;
      for (const w of adj[v]!) {
        if (prev.has(w) || (v === b.a && w === b.b)) continue;
        prev.set(w, v);
        queue.push(w);
      }
    }
    if (!prev.has(b.b)) continue;
    const cycle: number[] = [];
    for (let v = b.b; v !== -1; v = prev.get(v)!) cycle.push(v);
    if (cycle.length > 8) continue;
    const key = [...cycle].sort((x, y) => x - y).join(",");
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(cycle);
  }
  return out;
}

/** Positions for every atom: distance constraints for bonds, angles and rings, and repulsion for the rest. */
function embed(g: Graph, atoms: Atom[], bonds: [number, number, number][], aromatic: Set<number>) {
  const n = atoms.length;
  const random = rng(n * 31 + bonds.length);
  const adj: [number, number][][] = Array.from({ length: n }, () => []);
  for (const [a, b, o] of bonds) {
    adj[a]!.push([b, o]);
    adj[b]!.push([a, o]);
  }
  const length = (a: number, b: number, o: number) => {
    const ra = COVALENT[atoms[a]!.el] ?? 0.8;
    const rb = COVALENT[atoms[b]!.el] ?? 0.8;
    const ring = aromatic.has(a * 4096 + b) || aromatic.has(b * 4096 + a);
    return (ra + rb) * (ring ? 0.91 : o === 2 ? 0.87 : o >= 3 ? 0.78 : 1) * 1.05;
  };
  const target = new Map<number, number>();
  const key = (a: number, b: number) => (a < b ? a * 4096 + b : b * 4096 + a);
  const want = (a: number, b: number, d: number) => {
    const k = key(a, b);
    if (!target.has(k)) target.set(k, d);
  };
  // Bonds first, so they win over angle and ring distances for the same pair.
  for (const [a, b, o] of bonds) want(a, b, length(a, b, o));
  // Rings: regular polygons.
  for (const cycle of rings(g.atoms.length, g)) {
    const m = cycle.length;
    const side = 1.45;
    for (let i = 0; i < m; i++)
      for (let j = i + 1; j < m; j++) {
        const k = Math.min(j - i, m - (j - i));
        want(cycle[i]!, cycle[j]!, (side * Math.sin((Math.PI * k) / m)) / Math.sin(Math.PI / m));
      }
  }
  // Angles: linear, trigonal or tetrahedral from the bond orders at each atom.
  for (let c = 0; c < n; c++) {
    const nb = adj[c]!;
    if (nb.length < 2) continue;
    const doubles = nb.filter(([, o]) => o === 2).length;
    const triple = nb.some(([, o]) => o >= 3);
    const angle = triple || doubles >= 2 ? Math.PI : doubles === 1 || (g.atoms[c]?.ring && g.bonds.some((b) => b.aromatic && (b.a === c || b.b === c))) ? (2 * Math.PI) / 3 : 1.911;
    for (let i = 0; i < nb.length; i++)
      for (let j = i + 1; j < nb.length; j++) {
        const [a, oa] = nb[i]!;
        const [b, ob] = nb[j]!;
        const la = length(c, a, oa);
        const lb = length(c, b, ob);
        want(a, b, Math.sqrt(la * la + lb * lb - 2 * la * lb * Math.cos(angle)));
      }
  }
  const pairs = [...target].map(([k, d]) => [Math.floor(k / 4096), k % 4096, d] as const);
  const pos = new Float64Array(n * 3);
  const spread = Math.cbrt(n) * 1.6;
  for (let i = 0; i < n; i++) {
    const p = atoms[i]!.parent;
    for (let k = 0; k < 3; k++) pos[i * 3 + k] = p >= 0 ? pos[p * 3 + k]! + (random() - 0.5) : (random() - 0.5) * spread * 2;
  }
  const near = (a: number, b: number) => (atoms[a]!.el === "H" ? 1 : 0) + (atoms[b]!.el === "H" ? 1 : 0);
  const steps = 700;
  for (let s = 0; s < steps; s++) {
    const heat = 1 - s / steps;
    for (const [a, b, d] of pairs) {
      const dx = pos[b * 3]! - pos[a * 3]!;
      const dy = pos[b * 3 + 1]! - pos[a * 3 + 1]!;
      const dz = pos[b * 3 + 2]! - pos[a * 3 + 2]!;
      const r = Math.hypot(dx, dy, dz) || 1e-6;
      const f = ((r - d) / r) * 0.5 * 0.9;
      pos[a * 3] = pos[a * 3]! + dx * f;
      pos[a * 3 + 1] = pos[a * 3 + 1]! + dy * f;
      pos[a * 3 + 2] = pos[a * 3 + 2]! + dz * f;
      pos[b * 3] = pos[b * 3]! - dx * f;
      pos[b * 3 + 1] = pos[b * 3 + 1]! - dy * f;
      pos[b * 3 + 2] = pos[b * 3 + 2]! - dz * f;
    }
    for (let a = 0; a < n; a++)
      for (let b = a + 1; b < n; b++) {
        if (target.has(key(a, b))) continue;
        const min = [3.1, 2.5, 2.1][near(a, b)]! * (0.85 + 0.35 * heat);
        const dx = pos[b * 3]! - pos[a * 3]!;
        const dy = pos[b * 3 + 1]! - pos[a * 3 + 1]!;
        const dz = pos[b * 3 + 2]! - pos[a * 3 + 2]!;
        const r = Math.hypot(dx, dy, dz) || 1e-6;
        if (r >= min) continue;
        const f = ((r - min) / r) * 0.5 * 0.25;
        pos[a * 3] = pos[a * 3]! + dx * f;
        pos[a * 3 + 1] = pos[a * 3 + 1]! + dy * f;
        pos[a * 3 + 2] = pos[a * 3 + 2]! + dz * f;
        pos[b * 3] = pos[b * 3]! - dx * f;
        pos[b * 3 + 1] = pos[b * 3 + 1]! - dy * f;
        pos[b * 3 + 2] = pos[b * 3 + 2]! - dz * f;
      }
    // Early on, a little noise shakes atoms out of tangles.
    if (heat > 0.6) for (let i = 0; i < n * 3; i++) pos[i] = pos[i]! + (random() - 0.5) * 0.05 * heat;
  }
  // Centre it, then turn it so its longest direction runs across and its flattest faces the camera.
  const c = [0, 0, 0];
  for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) c[k] = c[k]! + pos[i * 3 + k]! / n;
  const cov = [0, 0, 0, 0, 0, 0, 0, 0, 0];
  for (let i = 0; i < n; i++) {
    for (let k = 0; k < 3; k++) pos[i * 3 + k] = pos[i * 3 + k]! - c[k]!;
    for (let a = 0; a < 3; a++) for (let b = 0; b < 3; b++) cov[a * 3 + b] = cov[a * 3 + b]! + pos[i * 3 + a]! * pos[i * 3 + b]!;
  }
  const dot = (u: number[], v: number[]) => u[0]! * v[0]! + u[1]! * v[1]! + u[2]! * v[2]!;
  const axis = (not: number[][]) => {
    let v = [0.81, 0.47, 0.35];
    for (let it = 0; it < 60; it++) {
      v = [0, 1, 2].map((a) => cov[a * 3]! * v[0]! + cov[a * 3 + 1]! * v[1]! + cov[a * 3 + 2]! * v[2]!);
      for (const u of not) {
        const d = dot(u, v);
        v = v.map((x, k) => x - d * u[k]!);
      }
      const len = Math.hypot(v[0]!, v[1]!, v[2]!) || 1;
      v = v.map((x) => x / len);
    }
    return v;
  };
  const e1 = axis([]);
  const e2 = axis([e1]);
  const e3 = [e1[1]! * e2[2]! - e1[2]! * e2[1]!, e1[2]! * e2[0]! - e1[0]! * e2[2]!, e1[0]! * e2[1]! - e1[1]! * e2[0]!];
  const extent = [0.5, 0.5, 0.5];
  for (let i = 0; i < n; i++) {
    const v = [pos[i * 3]!, pos[i * 3 + 1]!, pos[i * 3 + 2]!];
    const r = [dot(v, e1), dot(v, e2), dot(v, e3)];
    for (let k = 0; k < 3; k++) {
      pos[i * 3 + k] = r[k]!;
      extent[k] = Math.max(extent[k]!, Math.abs(r[k]!));
    }
  }
  return { pos, extent };
}

export function molview(canvas: HTMLCanvasElement) {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true });
  renderer.setClearColor(0x000000, 0);
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.25;
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(32, 1, 0.1, 200);
  surround(renderer, scene, "#fff4e4", "#7db7ff", "#4a4f86");
  scene.add(new THREE.HemisphereLight(0xcfe3ff, 0x24163a, 0.7));
  const key = new THREE.DirectionalLight(0xfff4e4, 2.5);
  key.position.set(4, 6, 8);
  const rim = new THREE.DirectionalLight(0x5cc8ff, 1.6);
  rim.position.set(-6, -2, -6);
  const fill = new THREE.DirectionalLight(0xb69cff, 0.9);
  fill.position.set(-6, 4, 4);
  scene.add(key, rim, fill);
  const group = new THREE.Group();
  scene.add(group);

  const sphere = new THREE.SphereGeometry(1, 48, 32);
  const stick = new THREE.CylinderGeometry(1, 1, 1, 24, 1);
  const halo = new THREE.TorusGeometry(1, 0.06, 10, 64);
  const mats = new Map<string, THREE.Material>();
  const mat = (colour: string) => {
    let m = mats.get(colour);
    if (!m) {
      m = new THREE.MeshPhysicalMaterial({ color: new THREE.Color(colour), roughness: 0.3, metalness: 0, clearcoat: 0.9, clearcoatRoughness: 0.12 });
      mats.set(colour, m);
    }
    return m;
  };
  const haloMat = {
    specified: new THREE.MeshBasicMaterial({ color: new THREE.Color("#6ee7b7"), transparent: true, opacity: 0.9, depthWrite: false }),
    unspecified: new THREE.MeshBasicMaterial({ color: new THREE.Color("#fbbf24"), transparent: true, opacity: 0.9, depthWrite: false }),
  };

  let extent = [4, 2, 1];
  let born = 0;
  let pieces: { mesh: THREE.Object3D; order: number; scale: THREE.Vector3 }[] = [];
  let halos: THREE.Mesh[] = [];
  let yaw = 0;
  let pitch = 0;
  let rock = 0;
  let dragging = false;
  let time = 0;

  function size(w: number, h: number, ratio: number) {
    renderer.setPixelRatio(ratio);
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    frameIt();
  }
  function frameIt() {
    const t = Math.tan((camera.fov * Math.PI) / 360);
    // Room for the rocking, which swings some depth into view, and for the key along the bottom.
    const across = Math.hypot(extent[0]!, extent[2]! * 0.6) + 1.1;
    const up = Math.hypot(extent[1]!, extent[2]! * 0.3) + 1.5;
    const d = Math.max(up / t, across / (t * camera.aspect), 6);
    camera.position.set(0, -0.35, d);
    camera.lookAt(0, -0.35, 0);
  }

  /** Replace the molecule. Hydrogens are drawn up to a size where they would only clutter it. */
  function show(g: Graph) {
    for (const p of pieces) group.remove(p.mesh);
    for (const h of halos) group.remove(h);
    pieces = [];
    halos = [];
    const heavy = g.atoms.length;
    const hydrogens = g.atoms.reduce((s, a) => s + a.h, 0);
    const { atoms, bonds, aromatic } = expand(g, heavy + hydrogens <= 90);
    const placed = embed(g, atoms, bonds, aromatic);
    const pos = placed.pos;
    extent = placed.extent;
    const at = (i: number) => new THREE.Vector3(pos[i * 3]!, pos[i * 3 + 1]!, pos[i * 3 + 2]!);
    atoms.forEach((a, i) => {
      const s = a.el === "H" ? 0.25 : clamp((COVALENT[a.el] ?? 0.8) * 0.56, 0.36, 0.64);
      const m = new THREE.Mesh(sphere, mat(colourOf(a.el)));
      m.position.copy(at(i));
      const scale = new THREE.Vector3(s, s, s);
      m.scale.setScalar(0.0001);
      group.add(m);
      pieces.push({ mesh: m, order: a.parent >= 0 ? a.parent + 0.5 : i, scale });
    });
    const up = new THREE.Vector3(0, 1, 0);
    for (const [a, b, o] of bonds) {
      const pa = at(a);
      const pb = at(b);
      const dir = pb.clone().sub(pa);
      const len = dir.length();
      dir.normalize();
      // Offsets for double and triple bonds, in the plane of a neighbouring bond where there is one.
      const other = bonds.find(([x, y]) => (x === a || y === a) && x !== b && y !== b);
      const ref = other ? at(other[0] === a ? other[1] : other[0]).sub(pa) : new THREE.Vector3(0, 0, 1);
      const side = new THREE.Vector3().crossVectors(dir, ref).cross(dir).normalize();
      if (!Number.isFinite(side.x) || side.lengthSq() < 0.1) side.set(1, 0, 0).cross(dir).normalize();
      const offsets = o === 2 ? [-0.14, 0.14] : o >= 3 ? [-0.19, 0, 0.19] : [0];
      const thick = o === 1 ? 0.11 : 0.072;
      for (const off of offsets)
        for (const half of [0, 1]) {
          const m = new THREE.Mesh(stick, mat(colourOf(atoms[half ? b : a]!.el)));
          const start = pa.clone().addScaledVector(dir, half ? len / 2 : 0).addScaledVector(side, off);
          m.position.copy(start).addScaledVector(dir, len / 4);
          m.quaternion.setFromUnitVectors(up, dir);
          const scale = new THREE.Vector3(thick, len / 2, thick);
          m.scale.set(0.0001, 0.0001, 0.0001);
          group.add(m);
          pieces.push({ mesh: m, order: Math.max(a, b) + 0.7, scale });
        }
    }
    for (const s of g.stereo) {
      const i = s.atoms[0]!;
      if (i >= atoms.length) continue;
      const m = new THREE.Mesh(halo, haloMat[s.state]);
      // A centre's halo sits on its atom; a double bond's on the middle of the bond.
      m.position.copy(at(i));
      if (s.kind === "double-bond" && s.atoms[1] !== undefined) m.position.lerp(at(s.atoms[1]), 0.5);
      m.userData.base = 0.72;
      group.add(m);
      halos.push(m);
    }
    const last = Math.max(1, ...pieces.map((p) => p.order));
    for (const p of pieces) p.order /= last;
    born = time;
    yaw = 0;
    pitch = 0;
    rock = 0;
    frameIt();
  }

  function frame(dt: number, motion: boolean) {
    time += dt;
    if (motion && !dragging) rock += dt;
    group.rotation.set(pitch + Math.sin(rock * 0.31) * 0.2, yaw + Math.sin(rock * 0.45) * 0.62, 0);
    const age = motion ? (time - born) / 0.9 : 2;
    for (const p of pieces) {
      const k = clamp((age - p.order * 0.6) / 0.4, 0, 1);
      const e = 1 - Math.pow(1 - k, 3);
      p.mesh.scale.set(p.scale.x * e || 0.0001, p.scale.y * e || 0.0001, p.scale.z * e || 0.0001);
    }
    for (const h of halos) {
      h.quaternion.copy(camera.quaternion).premultiply(group.quaternion.clone().invert());
      const pulse = motion ? 1 + Math.sin(time * 3) * 0.08 : 1;
      h.scale.setScalar((h.userData.base as number) * pulse * clamp(age, 0, 1));
    }
    renderer.render(scene, camera);
  }

  return {
    size,
    show,
    frame,
    /** Turn it by a drag. */
    drag(dx: number, dy: number) {
      yaw += dx * 0.01;
      pitch = clamp(pitch + dy * 0.01, -1.3, 1.3);
    },
    hold(on: boolean) {
      dragging = on;
    },
    busy(motion: boolean) {
      return motion && time - born < 1.4;
    },
  };
}
