/**
 * A film held together by a network of strands: blue where a strand has held since the start, amber where it formed after
 * the heat. The share of blue strands left is the archived simulation's; which strands they are, where the amber ones
 * run and how many there are is drawn to show the idea.
 */
import * as THREE from "three";
import { clamp, mix, rng, smooth } from "../figures/lib";
import { along, bench, bokeh, frameTo, glass, mirrored, orbit, put, studio, turning } from "./kit";

const NX = 11;
const NY = 5;
const NZ = 5;
const STEP = 0.52;

export interface Stage {
  /** Share of the original strands still unbroken in the body, 0 to 1. */
  kept: number;
  /** Share of strand places filled by new strands, 0 to 1. */
  fresh: number;
  /** How hot the film is, 0 to 1. */
  heat: number;
  /** Whether the skin (the top layer) is connected through. */
  skin: boolean;
}

export function bondScene(canvas: HTMLCanvasElement, small: boolean, onUse: () => void, poke: () => void) {
  const s = studio(canvas, { small, key: "#fff0dd", rim: "#8b9cff", fill: "#3d3566", exposure: 1.26, fov: 25, back: 0.9 });
  const { scene, camera, renderer } = s;
  const random = rng(19);
  scene.add(bench(8, { colour: "#100f1a", rough: 0.38, solid: 0.9, glow: "#0c0820" }));
  const lights = bokeh(small ? 14 : 26, ["#bef264", "#8b6cff", "#ffb45c"], { seed: 21, wide: 22, high: 7, z: -9, size: 1, alpha: 0.26 });
  scene.add(lights);

  /* The film: a clear slab on a metal plate. */
  const w = (NX - 1) * STEP + 0.44;
  const h = (NY - 1) * STEP * 0.72 + 0.4;
  const d = (NZ - 1) * STEP + 0.44;
  const y0 = 0.2;
  const plate = new THREE.Mesh(
    new THREE.BoxGeometry(w + 0.5, 0.16, d + 0.5),
    new THREE.MeshPhysicalMaterial({ color: "#3f4552", metalness: 0.7, roughness: 0.55, clearcoat: 0.2 }),
  );
  plate.position.y = 0.08;
  plate.receiveShadow = plate.castShadow = true;
  const film = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), glass({ tint: "#d8d0ff", edge: 0.03, body: 0.006, shine: 0.5, rough: 0.16 }));
  film.position.y = y0 + h / 2;
  film.renderOrder = 4;
  scene.add(plate, film);
  const under = mirrored(plate);
  scene.add(under);

  /* Junctions on a shaken lattice, and strands between neighbours. */
  const nodes: THREE.Vector3[] = [];
  const id = (x: number, y: number, z: number) => (z * NY + y) * NX + x;
  for (let z = 0; z < NZ; z++)
    for (let y = 0; y < NY; y++)
      for (let x = 0; x < NX; x++)
        nodes.push(
          new THREE.Vector3(
            (x - (NX - 1) / 2) * STEP + (random() - 0.5) * 0.24,
            y0 + 0.2 + y * STEP * 0.72 + (random() - 0.5) * 0.16,
            (z - (NZ - 1) / 2) * STEP + (random() - 0.5) * 0.24,
          ),
        );
  interface Strand {
    a: number;
    b: number;
    skin: boolean;
    /** Its place in the order strands break, and new ones form, 0 to 1. */
    luck: number;
    hold: number;
    new: number;
  }
  const strands: Strand[] = [];
  const link = (a: number, b: number, skin: boolean) => strands.push({ a, b, skin, luck: 0, hold: 1, new: 0 });
  for (let z = 0; z < NZ; z++)
    for (let y = 0; y < NY; y++)
      for (let x = 0; x < NX; x++) {
        const skin = y === NY - 1;
        if (x < NX - 1 && random() < 0.86) link(id(x, y, z), id(x + 1, y, z), skin);
        if (y < NY - 1 && random() < 0.72) link(id(x, y, z), id(x, y + 1, z), y === NY - 2);
        if (z < NZ - 1 && random() < 0.8) link(id(x, y, z), id(x, y, z + 1), skin);
        if (x < NX - 1 && y < NY - 1 && random() < 0.16) link(id(x, y, z), id(x + 1, y + 1, z), y === NY - 2);
      }
  // A shuffled order, so any share of the strands is spread through the film.
  const order = strands.map((_, i) => i);
  for (let i = order.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [order[i], order[j]] = [order[j]!, order[i]!];
  }
  order.forEach((k, i) => (strands[k]!.luck = (i + 0.5) / order.length));

  const SEG = small ? 3 : 4;
  const tube = new THREE.CylinderGeometry(1, 1, 1, small ? 7 : 9, 1);
  const paint = (c: string, glow: number) =>
    new THREE.MeshPhysicalMaterial({ color: c, roughness: 0.3, clearcoat: 0.6, clearcoatRoughness: 0.2, emissive: c, emissiveIntensity: glow });
  const blue = new THREE.InstancedMesh(tube, paint("#3f9bff", 0.34), strands.length * SEG * 2);
  const amber = new THREE.InstancedMesh(tube, paint("#ff9d2e", 0.5), strands.length * SEG);
  const knots = new THREE.InstancedMesh(new THREE.SphereGeometry(1, 16, 12), paint("#dfe6ff", 0.08), nodes.length);
  for (const m of [blue, amber, knots]) {
    m.frustumCulled = false;
    m.castShadow = true;
    scene.add(m);
  }
  const glow = new THREE.PointLight("#ff6a2c", 0, 9, 1.6);
  glow.position.set(0, y0 + h + 1.1, 0.6);
  scene.add(glow);
  /* The hot plate that comes down on the film. */
  const press = new THREE.Group();
  const face = new THREE.MeshPhysicalMaterial({ color: "#8a8f9c", metalness: 1, roughness: 0.36, emissive: "#ff4a14", emissiveIntensity: 0 });
  const slab = new THREE.Mesh(new THREE.BoxGeometry(w * 0.96, 0.2, d * 0.96), face);
  const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.14, 0.14, 3, 32), new THREE.MeshStandardMaterial({ color: "#2a2e3a", metalness: 0.8, roughness: 0.4 }));
  stem.position.y = 1.6;
  press.add(slab, stem);
  slab.castShadow = true;
  scene.add(press);

  /** A strand sags: a shallow curve through a point below the straight line. */
  const A = new THREE.Vector3();
  const B = new THREE.Vector3();
  const C = new THREE.Vector3();
  const D = new THREE.Vector3();
  const Q = new THREE.Quaternion();
  const bend = strands.map(() => new THREE.Vector3((random() - 0.5) * 0.16, -0.03 - random() * 0.1, (random() - 0.5) * 0.16));
  const on = (out: THREE.Vector3, a: THREE.Vector3, b: THREE.Vector3, c: THREE.Vector3, t: number) =>
    out.set(
      mix(a.x, b.x, t) + c.x * 4 * t * (1 - t),
      mix(a.y, b.y, t) + c.y * 4 * t * (1 - t),
      mix(a.z, b.z, t) + c.z * 4 * t * (1 - t),
    );
  function piece(mesh: THREE.InstancedMesh, k: number, i: number, from: number, to: number, r: number) {
    const st = strands[i]!;
    if (to - from < 1e-3 || r < 1e-3) {
      put(mesh, k, 0, -9, 0, 1e-4);
      return;
    }
    on(A, nodes[st.a]!, nodes[st.b]!, bend[i]!, from);
    on(B, nodes[st.a]!, nodes[st.b]!, bend[i]!, to);
    C.addVectors(A, B).multiplyScalar(0.5);
    D.subVectors(B, A);
    const l = D.length();
    put(mesh, k, C.x, C.y, C.z, [r, l * 1.04, r], along(D.x, D.y, D.z, Q));
  }

  const want: Stage = { kept: 1, fresh: 0, heat: 0, skin: true };
  let heat = 0;
  let laid = false;
  let time = 0;
  function lay(dt: number, motion: boolean) {
    const k = motion ? 1 - Math.exp(-dt * 3.4) : 1;
    let moving = false;
    strands.forEach((st, i) => {
      const hold = st.luck < want.kept ? 1 : 0;
      // New strands take the places whose turn comes last, so a kept strand's place stays its own. A skin that is not
      // yet connected gets none.
      const grown = st.luck > 1 - want.fresh * (st.skin ? (want.skin ? 1.25 : 0) : 1) ? 1 : 0;
      if (Math.abs(st.hold - hold) > 1e-3 || Math.abs(st.new - grown) > 1e-3) moving = true;
      // They break in turn, not all at once.
      const pace = motion ? k * (0.55 + st.luck * 0.9) : 1;
      st.hold = mix(st.hold, hold, Math.min(1, pace));
      st.new = mix(st.new, grown, Math.min(1, pace * 0.7));
    });
    if (!moving && laid) return false;
    laid = true;
    strands.forEach((st, i) => {
      // A broken strand draws back to its two junctions, leaving short ends.
      const span = 0.13 + 0.37 * smooth(st.hold);
      const r = 0.016 + 0.018 * smooth(st.hold);
      for (let j = 0; j < SEG; j++) {
        const a = (j / SEG) * span;
        const b = ((j + 1) / SEG) * span;
        piece(blue, i * SEG * 2 + j, i, a, b, r);
        piece(blue, i * SEG * 2 + SEG + j, i, 1 - b, 1 - a, r);
        piece(amber, i * SEG + j, i, (j / SEG) * smooth(st.new), ((j + 1) / SEG) * smooth(st.new), 0.034 * smooth(st.new * 3));
      }
    });
    blue.instanceMatrix.needsUpdate = amber.instanceMatrix.needsUpdate = true;
    // A junction nothing holds any more is drawn small.
    const held = new Float32Array(nodes.length);
    for (const st of strands) for (const e of [st.a, st.b]) held[e] = Math.max(held[e]!, st.hold, st.new);
    nodes.forEach((n, i) => put(knots, i, n.x, n.y, n.z, 0.026 + 0.034 * smooth(held[i]!)));
    knots.instanceMatrix.needsUpdate = true;
    return true;
  }

  let distance = 12;
  let Wpx = 1;
  let Hpx = 1;
  const focus = new THREE.Vector3(0, 1.16, 0);
  const drag = turning(canvas, { az: -0.5, el: 0.26, low: 0.03, high: 1, onUse }, poke);
  const v = new THREE.Vector3();
  return {
    studio: s,
    size(w2: number, h2: number, ratio: number) {
      Wpx = w2;
      Hpx = h2;
      const wide = w2 >= 1000;
      frameTo(s, w2, h2, Math.min(ratio, small ? 1.75 : 2), wide ? [0.04, 0] : [0, 0.01]);
      distance = wide ? 21.4 / clamp(w2 / h2 / 1.62, 0.72, 1.05) : 17.4 / clamp(w2 / h2, 0.7, 1.4);
      lights.userData.scale.value = h2 * Math.min(ratio, 2) * 2.2;
    },
    set(next: Stage) {
      Object.assign(want, next);
    },
    strands: strands.length,
    draw(dt: number, motion: boolean) {
      time += dt;
      heat = motion ? mix(heat, want.heat, 1 - Math.exp(-dt * 3)) : want.heat;
      const moved = lay(dt, motion);
      glow.intensity = heat * (15 + (motion ? Math.sin(time * 7) * 0.5 : 0));
      face.emissiveIntensity = heat * 0.9;
      press.position.y = y0 + h + 0.12 + (1 - smooth(heat)) * 2.5;
      press.visible = heat > 0.01;
      const moving = drag.step(motion ? dt : 1, motion ? 0.14 : 0);
      orbit(camera, drag.az, drag.el, distance, focus);
      renderer.render(scene, camera);
      return moved || moving || Math.abs(heat - want.heat) > 0.002;
    },
    labels() {
      const at = (x: number, y: number, z: number) => {
        v.set(x, y, z).project(camera);
        return { x: ((v.x + 1) / 2) * Wpx, y: ((1 - v.y) / 2) * Hpx };
      };
      return { skin: at(w / 2, y0 + h - 0.14, d / 2), body: at(w / 2, y0 + h * 0.36, d / 2) };
    },
  };
}
