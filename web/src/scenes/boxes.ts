/**
 * Two simulated boxes of nitrogen that molecules can enter and leave. Every few seconds each box draws a new count of
 * molecules from the odds the archived simulation recorded, so over time it is liquid as often as the record says. How
 * quickly it switches and where the molecules sit are only drawn: they push and pull just enough to look like a gas or a
 * liquid.
 */
import * as THREE from "three";
import { clamp, rng, smooth } from "../figures/lib";
import { along, bench, bokeh, frameTo, glass, mirrored, orbit, put, studio, turning } from "./kit";

export interface Box {
  /** Side in ångströms. */
  side: number;
  /** Molecule counts above this one are liquid. */
  split: number;
  /** Activity (Å⁻³) at which the odds were recorded, and the odds of each count. */
  at: number;
  odds: number[];
}

/** The odds of each count at another activity: each molecule brings one factor of the ratio. */
export function reweighted(box: Box, activity: number): number[] {
  const w = box.odds.map((p, n) => p * (activity / box.at) ** n);
  const sum = w.reduce((a, b) => a + b, 0);
  return w.map((v) => v / sum);
}
export const liquidShare = (box: Box, odds: number[]) => odds.reduce((a, p, n) => (n > box.split ? a + p : a), 0);

/** A count drawn by its odds. */
export function draw(random: () => number, odds: number[]) {
  let left = random();
  for (let n = 0; n < odds.length; n++) if ((left -= odds[n]!) < 0) return n;
  return odds.length - 1;
}
/** Seconds a box keeps a count, and how fast molecules come and go on the way to the next one. */
const KEEP = [3, 6] as const;
const RATE = 110;
/** The count a box holds as time passes. The odds have a deep valley between gas and liquid, which single steps would
 *  take hours to cross, so each new count is drawn from all of them at once. */
export function visits(random: () => number, start: number) {
  let goal = start;
  let at = start;
  let left = KEEP[0] + random() * 2;
  return {
    get n() {
      return Math.round(at);
    },
    step(odds: number[], dt: number) {
      left -= dt;
      if (left <= 0) {
        goal = draw(random, odds);
        left = KEEP[0] + (KEEP[1] - KEEP[0]) * random() + Math.abs(goal - at) / RATE;
      }
      at += clamp(goal - at, -RATE * dt, RATE * dt);
    },
    /** Asks for a new count soon, because the odds have changed. */
    hurry() {
      left = Math.min(left, 0.25 + random() * 0.5);
    },
  };
}

/** Units per ångström, the drawn half-length of N₂ and the radius of a nitrogen atom. */
const UNIT = 0.122;
const HALF = 0.55 * UNIT;
const ATOM = 1.42 * UNIT;

interface Molecule {
  x: number;
  y: number;
  z: number;
  vx: number;
  vy: number;
  vz: number;
  turn: THREE.Vector3;
  spin: THREE.Vector3;
  /** 0 to 1 as it arrives, and back to 0 as it leaves. */
  here: number;
  leaving: boolean;
}

export function boxScene(canvas: HTMLCanvasElement, small: boolean, boxes: Box[], onUse: () => void, poke: () => void) {
  const s = studio(canvas, { small, key: "#eaf2ff", rim: "#5cc8ff", fill: "#2a3f7a", exposure: 1.28, fov: 25 });
  const { scene, camera, renderer } = s;
  const random = rng(77);
  scene.add(bench(8, { colour: "#0b101c", rough: 0.36, solid: 0.88, glow: "#04142c" }));
  const lights = bokeh(small ? 14 : 28, ["#5cc8ff", "#7b8cff", "#a8e1ff"], { seed: 3, wide: 22, high: 7, z: -9, size: 1, alpha: 0.3 });
  scene.add(lights);

  const gap = 0.62;
  const sides = boxes.map((b) => b.side * UNIT);
  const whole = sides.reduce((a, b) => a + b, 0) + gap * (boxes.length - 1);
  let left = -whole / 2;
  const rigs = boxes.map((box, i) => {
    const L = sides[i]!;
    const group = new THREE.Group();
    group.position.set(left + L / 2, L / 2 + 0.05, 0);
    left += L + gap;
    const pane = new THREE.Mesh(new THREE.BoxGeometry(L, L, L), glass({ tint: "#8fc8ff", edge: 0.03, body: 0.005, shine: 0.55, rough: 0.12 }));
    pane.renderOrder = 4;
    const bar = new THREE.MeshPhysicalMaterial({ color: "#cfe4ff", roughness: 0.2, metalness: 0.4, emissive: "#3f8fd6", emissiveIntensity: 0.5 });
    const frame = new THREE.InstancedMesh(new THREE.CylinderGeometry(0.013, 0.013, 1, 10), bar, 12);
    let k = 0;
    for (const a of [-1, 1])
      for (const b of [-1, 1]) {
        put(frame, k++, (a * L) / 2, 0, (b * L) / 2, [1, L, 1]);
        put(frame, k++, 0, (a * L) / 2, (b * L) / 2, [1, L, 1], along(1, 0, 0));
        put(frame, k++, (a * L) / 2, (b * L) / 2, 0, [1, L, 1], along(0, 0, 1));
      }
    group.add(pane, frame);
    const most = box.odds.length;
    const atoms = new THREE.InstancedMesh(
      new THREE.SphereGeometry(1, small ? 16 : 22, small ? 11 : 15),
      new THREE.MeshPhysicalMaterial({ color: "#4a8bff", roughness: 0.22, clearcoat: 0.8, clearcoatRoughness: 0.16, envMapIntensity: 1.2 }),
      most * 2,
    );
    atoms.frustumCulled = false;
    atoms.castShadow = true;
    group.add(atoms);
    scene.add(group);
    const n0 = i ? 12 : box.split + 40;
    return { box, L, group, atoms, most, molecules: [] as Molecule[], count: visits(random, n0), odds: box.odds, pane, frame };
  });
  scene.add(mirrored(...rigs.map((r) => {
    const twin = new THREE.Group();
    twin.position.copy(r.group.position);
    twin.add(r.frame.clone());
    return twin;
  })));

  const kick = (v: number) => (random() + random() + random() - 1.5) * v;
  function arrive(r: (typeof rigs)[number]) {
    const room = r.L / 2 - ATOM * 1.1;
    // The emptiest of a few places, so newcomers do not land on each other.
    let best = [0, 0, 0];
    let clear = -1;
    for (let t = 0; t < 14; t++) {
      const p = [(random() * 2 - 1) * room, (random() * 2 - 1) * room, (random() * 2 - 1) * room];
      let near = 9;
      for (const m of r.molecules) near = Math.min(near, Math.hypot(m.x - p[0]!, m.y - p[1]!, m.z - p[2]!));
      // Close to a neighbour but not on it: that is where a cluster grows.
      const score = near < 0.36 ? near : r.molecules.length > r.box.split * 0.4 ? 1 - Math.abs(near - 0.44) : 0.5 + near * 0.01;
      if (score > clear) [clear, best] = [score, p];
    }
    r.molecules.push({
      x: best[0]!, y: best[1]!, z: best[2]!,
      vx: kick(0.3), vy: kick(0.3), vz: kick(0.3),
      turn: new THREE.Vector3(kick(1), kick(1), kick(1)).normalize(),
      spin: new THREE.Vector3(kick(3), kick(3), kick(3)),
      here: 0,
      leaving: false,
    });
  }

  function jostle(r: (typeof rigs)[number], dt: number, motion = true) {
    const m = r.molecules;
    const room = r.L / 2 - ATOM * 0.95;
    const touch = 0.468;
    const reach = 0.72;
    for (let i = 0; i < m.length; i++) {
      const a = m[i]!;
      for (let j = i + 1; j < m.length; j++) {
        const b = m[j]!;
        const dx = a.x - b.x;
        if (dx > reach || dx < -reach) continue;
        const dy = a.y - b.y;
        if (dy > reach || dy < -reach) continue;
        const dz = a.z - b.z;
        const d2 = dx * dx + dy * dy + dz * dz;
        if (d2 > reach * reach || d2 < 1e-9) continue;
        const d = Math.sqrt(d2);
        const f = (d < touch ? (touch - d) * 60 : -(d - touch) * (reach - d) * 3.4) * dt;
        const [fx, fy, fz] = [(dx / d) * f, (dy / d) * f, (dz / d) * f];
        a.vx += fx; a.vy += fy; a.vz += fz;
        b.vx -= fx; b.vy -= fy; b.vz -= fz;
      }
    }
    const drag = Math.exp(-dt * 2.6);
    for (let i = m.length - 1; i >= 0; i--) {
      const a = m[i]!;
      a.vx = a.vx * drag + kick(0.42) * Math.sqrt(dt);
      a.vy = a.vy * drag + kick(0.42) * Math.sqrt(dt);
      a.vz = a.vz * drag + kick(0.42) * Math.sqrt(dt);
      a.x += a.vx * dt * 2.2; a.y += a.vy * dt * 2.2; a.z += a.vz * dt * 2.2;
      for (const [p, v] of [["x", "vx"], ["y", "vy"], ["z", "vz"]] as const)
        if (Math.abs(a[p]) > room) {
          a[p] = Math.sign(a[p]) * room;
          a[v] *= -0.6;
        }
      a.turn.addScaledVector(DIR.copy(a.spin).cross(a.turn), dt).normalize();
      // Finish a static jump in this draw. Otherwise invisible departures
      // can fill the box and block arrivals on the next (and last) draw.
      a.here = motion ? clamp(a.here + (a.leaving ? -dt * 5 : dt * 4), 0, 1) : Number(!a.leaving);
      if (a.leaving && a.here <= 0) m.splice(i, 1);
    }
  }
  const DIR = new THREE.Vector3();

  /** Brings the drawn molecules to the walk's count. */
  function match(r: (typeof rigs)[number]) {
    let live = 0;
    for (const m of r.molecules) if (!m.leaving) live++;
    while (live < r.count.n && r.molecules.length < r.most) {
      arrive(r);
      live++;
    }
    while (live > r.count.n) {
      // The one with the fewest neighbours goes first: it is at the edge.
      let pick = -1;
      let far = -1;
      for (let t = 0; t < 8; t++) {
        const i = Math.floor(random() * r.molecules.length);
        const m = r.molecules[i]!;
        if (m.leaving) continue;
        const d = m.x * m.x + m.y * m.y + m.z * m.z;
        if (d > far) [far, pick] = [d, i];
      }
      if (pick < 0) pick = r.molecules.findIndex((m) => !m.leaving);
      r.molecules[pick]!.leaving = true;
      live--;
    }
  }
  function lay(r: (typeof rigs)[number]) {
    let k = 0;
    for (const m of r.molecules) {
      const size = ATOM * smooth(m.here);
      for (const e of [-1, 1]) put(r.atoms, k++, m.x + m.turn.x * HALF * e, m.y + m.turn.y * HALF * e, m.z + m.turn.z * HALF * e, Math.max(1e-4, size));
    }
    r.atoms.count = k;
    r.atoms.instanceMatrix.needsUpdate = true;
  }
  // Settle both boxes before the first frame.
  for (const r of rigs) {
    match(r);
    for (let i = 0; i < 70; i++) jostle(r, 0.03);
    for (const m of r.molecules) m.here = 1;
  }

  let distance = 12;
  let Wpx = 1;
  let Hpx = 1;
  const focus = new THREE.Vector3(0, 1.28, 0);
  const drag = turning(canvas, { az: 0.42, el: 0.2, low: 0.03, high: 0.9, onUse }, poke);
  const v = new THREE.Vector3();

  return {
    studio: s,
    size(w: number, h: number, ratio: number) {
      Wpx = w;
      Hpx = h;
      const wide = w >= 1000;
      frameTo(s, w, h, Math.min(ratio, small ? 1.75 : 2), wide ? [0.05, -0.02] : [0, 0.01]);
      distance = wide ? 20.4 / clamp(w / h / 1.62, 0.72, 1.05) : 15 / clamp(w / h, 0.7, 1.4);
      lights.userData.scale.value = h * Math.min(ratio, 2) * 2.2;
    },
    /** Changes the surrounding gas for both boxes. */
    odds(all: number[][]) {
      rigs.forEach((r, i) => {
        r.odds = all[i]!;
        r.count.hurry();
      });
    },
    counts: () => rigs.map((r) => r.molecules.reduce((n, m) => n + Number(!m.leaving), 0)),
    draw(dt: number, motion: boolean) {
      for (const r of rigs) {
        if (motion) r.count.step(r.odds, dt);
        match(r);
        jostle(r, motion ? dt : 0.016, motion);
        lay(r);
      }
      const moving = drag.step(motion ? dt : 1, motion ? 0.14 : 0);
      orbit(camera, drag.az, drag.el, distance, focus);
      renderer.render(scene, camera);
      return moving;
    },
    /** Without motion, a jump puts each box where its odds are highest. */
    jump() {
      for (const r of rigs) {
        const peak = r.odds.indexOf(Math.max(...r.odds));
        r.count = visits(random, peak);
      }
    },
    labels: () =>
      rigs.map((r) => {
        v.set(r.group.position.x, 0, r.L / 2 + 0.2).project(camera);
        return { x: ((v.x + 1) / 2) * Wpx, y: ((1 - v.y) / 2) * Hpx };
      }),
  };
}
