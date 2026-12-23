/**
 * The hero's beaker, drawn with three.js: a glass beaker on a dark bench with a polyol and isocyanate mix at the bottom
 * and a foam that rises with the carbon dioxide FrankenChemistry's pu calculator says the water makes. The picture is a
 * picture (the height is not a prediction, and the CO₂ molecules leaving the crown are drawn millions of times too
 * large); every number printed beside it comes from the calculator.
 */
import * as THREE from "three";
import { along, bench, bokeh, foamCells, foamMaterial, frameTo, glass, liquid, lumps, mirrored, orbit, put, studio, turning } from "../scenes/kit";
import { clamp, mix, rng, smooth } from "./lib";

export interface BeakerLook {
  /** 0 to 1: the foam's rise, scaled from the computed CO₂. */
  rise: number;
  iso: string;
  refused: boolean;
}
/** Points in the scene that the page's readouts are pinned to, in CSS pixels, recomputed every frame. */
export type Pins = Record<string, { x: number; y: number; hidden: boolean }>;

const LIQUID_TOP = 0.62;
const RIM = 2.7;
/** Inside radius of the glass. */
const R = 0.95;

/** The two isocyanates give liquids and foams of different colours; the shades are illustrative. */
const LOOK: Record<string, { low: string; high: string; foam: string }> = {
  tdi: { low: "#a8480c", high: "#ffbf4a", foam: "#f6e3b4" },
  mdi: { low: "#4d1a06", high: "#c8641c", foam: "#dcb885" },
};
const CORAL = new THREE.Color("#ff6a4a");

/** The beaker's section: a rounded foot, a thick base, straight walls and a rolled lip. */
function beakerGlass() {
  const out = R + 0.055;
  const p: [number, number][] = [
    [0, 0.0],
    [out - 0.17, 0.0],
    [out - 0.06, 0.03],
    [out - 0.01, 0.1],
    [out, 0.2],
    [out, RIM - 0.16],
    [out + 0.025, RIM - 0.07],
    [out + 0.075, RIM - 0.015],
    [out + 0.085, RIM + 0.02],
    [out + 0.055, RIM + 0.045],
    [out + 0.01, RIM + 0.025],
    [R + 0.012, RIM - 0.06],
    [R, RIM - 0.16],
    [R, 0.22],
    [R - 0.05, 0.12],
    [R - 0.16, 0.085],
    [0, 0.085],
  ];
  const g = new THREE.LatheGeometry(p.map(([x, y]) => new THREE.Vector2(x, y)), 128);
  // The spout: the lip pulled out and down on one side.
  const at = g.attributes.position as THREE.BufferAttribute;
  for (let i = 0; i < at.count; i++) {
    const y = at.getY(i);
    if (y < RIM - 0.42) continue;
    const a = Math.atan2(at.getZ(i), at.getX(i)) - 2.5;
    const d = Math.atan2(Math.sin(a), Math.cos(a));
    const k = Math.exp(-((d / 0.2) ** 2)) * smooth((y - (RIM - 0.42)) / 0.42);
    const r = Math.hypot(at.getX(i), at.getZ(i));
    const s = (r + 0.2 * k) / r;
    at.setXYZ(i, at.getX(i) * s, y - 0.035 * k, at.getZ(i) * s);
  }
  g.computeVertexNormals();
  return g;
}

/** White printed graduations and a frosted writing patch, as on lab glass. */
function printing() {
  if (typeof document === "undefined") return new THREE.Texture();
  const c = document.createElement("canvas");
  c.width = 512;
  c.height = 1024;
  const g = c.getContext("2d")!;
  g.fillStyle = "rgba(255,255,255,.9)";
  for (let i = 0; i < 17; i++) {
    const long = i % 4 === 0;
    const y = 930 - i * 50;
    g.fillRect(40, y, long ? 190 : i % 2 ? 78 : 118, long ? 7 : 5);
  }
  g.fillStyle = "rgba(255,255,255,.2)";
  g.beginPath();
  g.roundRect(300, 240, 176, 250, 18);
  g.fill();
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  return t;
}

/** Standing further back on the bench: a flask and a measuring cylinder, dim and out of the way. */
function company() {
  const group = new THREE.Group();
  const lathe = (p: [number, number][], m: THREE.Material) =>
    new THREE.Mesh(new THREE.LatheGeometry(p.map(([x, y]) => new THREE.Vector2(x, y)), 72), m);
  const pane = glass({ edge: 0.03, body: 0.0015, shine: 0.6 });
  const flask = new THREE.Group();
  flask.add(
    lathe([[0, 0.03], [0.82, 0.03], [0.93, 0.12], [0.9, 0.26], [0.3, 1.5], [0.27, 1.62], [0.27, 2.05], [0.34, 2.12], [0.33, 2.16], [0.25, 2.12]], pane),
    lathe([[0, 0.06], [0.8, 0.06], [0.885, 0.14], [0.86, 0.26], [0.62, 0.77], [0, 0.77]], liquid("#0b3a66", "#2f8fc9", 0.8, { glow: 0.34 })),
  );
  flask.position.set(1.2, 0, -4.1);
  const tube = new THREE.Group();
  tube.add(
    lathe([[0, 0.02], [0.44, 0.02], [0.47, 0.07], [0.24, 0.13], [0.22, 0.2], [0.22, 2.5], [0.27, 2.56], [0.26, 2.6], [0.2, 2.54]], pane),
    lathe([[0, 0.2], [0.2, 0.2], [0.2, 1.42], [0, 1.42]], liquid("#2c1a5e", "#8b6cff", 1.45, { glow: 0.36 })),
  );
  tube.position.set(-2.75, 0, -2.3);
  group.add(flask, tube);
  return group;
}

export function beaker(canvas: HTMLCanvasElement, small: boolean) {
  const s = studio(canvas, { small, key: "#ffefd8", rim: "#86b8ff", exposure: 1.32, fov: 27 });
  const { scene, camera, renderer } = s;
  const random = rng(7);

  /* The bench, the light behind and the glass that stands about. */
  const top = bench(7.5, { colour: "#0d0f16", rough: 0.42, solid: 0.88, glow: "#2a1405" });
  const lights = bokeh(small ? 20 : 34, ["#ffb45c", "#5cc8ff", "#8b6cff", "#ffd9a0"], { wide: 22, high: 7.5, z: -9, size: 1.15, alpha: 0.42 });
  scene.add(top, lights);
  if (!small) scene.add(company());

  /* The liquid. */
  const mixGeo = new THREE.LatheGeometry(
    [[0, 0.095], [R - 0.17, 0.095], [R - 0.06, 0.13], [R - 0.026, 0.23], [R - 0.026, LIQUID_TOP], [R - 0.08, LIQUID_TOP - 0.012], [0, LIQUID_TOP - 0.02]].map(
      ([x, y]) => new THREE.Vector2(x!, y!),
    ),
    96,
  );
  const mixMat = liquid(LOOK.tdi!.low, LOOK.tdi!.high, LIQUID_TOP, { glow: 0.92 });
  const pool = new THREE.Mesh(mixGeo, mixMat);
  scene.add(pool);
  const glowLight = new THREE.PointLight("#ffae4a", 2.2, 5, 2);
  glowLight.position.set(0, 0.4, 0.2);
  scene.add(glowLight);

  /* The foam: a wall against the glass and a risen crown, one sheet from the liquid's edge to the middle of the top. */
  const NU = small ? 72 : 112;
  const NV = small ? 44 : 64;
  const WALL = Math.round(NV * 0.46);
  const foamGeo = new THREE.BufferGeometry();
  const fPos = new Float32Array((NU + 1) * (NV + 1) * 3);
  const fUv = new Float32Array((NU + 1) * (NV + 1) * 2);
  const index: number[] = [];
  for (let j = 0; j <= NV; j++)
    for (let i = 0; i <= NU; i++) {
      const k = j * (NU + 1) + i;
      fUv.set([(i / NU) * 9, (j / NV) * 4.8], k * 2);
      if (i < NU && j < NV) index.push(k, k + NU + 1, k + 1, k + 1, k + NU + 1, k + NU + 2);
    }
  foamGeo.setIndex(index);
  foamGeo.setAttribute("position", new THREE.BufferAttribute(fPos, 3));
  foamGeo.setAttribute("uv", new THREE.BufferAttribute(fUv, 2));
  const foamMat = foamMaterial(LOOK.tdi!.foam, { depth: 0.62, warm: 0.1 });
  const foam = new THREE.Mesh(foamGeo, foamMat);
  foam.castShadow = foam.receiveShadow = true;
  foam.frustumCulled = false;
  scene.add(foam);
  const bump = lumps(12);
  /** Lays the sheet for a crown that tops out at `y`. */
  function rise(y: number) {
    const h = Math.max(0.001, y - LIQUID_TOP);
    const crown = Math.min(h * 0.66, 0.56);
    const shoulder = y - crown;
    const over = clamp((shoulder - (RIM - 0.12)) / 0.34, 0, 1);
    for (let j = 0; j <= NV; j++) {
      const wall = j <= WALL;
      const t = wall ? j / WALL : (j - WALL) / (NV - WALL);
      const phi = (t * Math.PI) / 2;
      const y0 = wall ? mix(LIQUID_TOP - 0.02, shoulder, t) : shoulder + crown * Math.sin(phi) ** 0.92;
      // Past the rim nothing holds the foam in, so it swells over the lip.
      const swell = over * 0.17 * smooth((y0 - (RIM - 0.02)) / 0.2);
      const r0 = (R - 0.006 + swell) * (wall ? 1 : Math.max(0, Math.cos(phi)) ** 0.74);
      for (let i = 0; i <= NU; i++) {
        const a = (i / NU) * Math.PI * 2;
        const cx = Math.cos(a);
        const cz = Math.sin(a);
        const free = wall ? smooth((y0 - RIM) / 0.16) * over : smooth(t * 2.2);
        const b = bump(cx * r0 * 1.15, (y0 - y) * 1.1 + 3, cz * r0 * 1.15) * free * Math.min(1, h * 1.4);
        const r = r0 + b * 0.05;
        fPos.set([cx * r, y0 + b * 0.085 * (wall ? 0.2 : 1), cz * r], (j * (NU + 1) + i) * 3);
      }
    }
    foamGeo.attributes.position!.needsUpdate = true;
    foamGeo.computeVertexNormals();
    // The sheet's two edges meet, so their normals must too.
    const n = foamGeo.attributes.normal as THREE.BufferAttribute;
    for (let j = 0; j <= NV; j++) {
      const p = j * (NU + 1);
      const q = p + NU;
      const x = n.getX(p) + n.getX(q);
      const ny = n.getY(p) + n.getY(q);
      const z = n.getZ(p) + n.getZ(q);
      const l = Math.hypot(x, ny, z) || 1;
      n.setXYZ(p, x / l, ny / l, z / l);
      n.setXYZ(q, x / l, ny / l, z / l);
    }
    n.needsUpdate = true;
  }

  /* Bubbles: small ones climbing through the liquid, and a few that swell on the crown and burst. */
  const skin = glass({ tint: "#ffe9c4", edge: 0.32, body: 0.012, shine: 1.5 });
  const ball = new THREE.SphereGeometry(1, 20, 14);
  const climbing = Array.from({ length: small ? 34 : 70 }, () => ({
    a: random() * Math.PI * 2,
    r: Math.sqrt(random()) * (R - 0.08),
    v: random(),
    speed: 0.1 + random() * 0.22,
    size: 0.008 + random() ** 2 * 0.024,
  }));
  const gas = new THREE.InstancedMesh(ball, glass({ tint: "#fff3d6", edge: 0.8, body: 0.05, shine: 1.6 }), climbing.length);
  gas.frustumCulled = false;
  gas.renderOrder = 2;
  const crowning = Array.from({ length: small ? 22 : 46 }, () => ({
    a: random() * Math.PI * 2,
    r: Math.sqrt(random()) * 0.84,
    life: random(),
    speed: 0.1 + random() * 0.16,
    size: 0.03 + random() ** 2 * 0.075,
  }));
  const domes = new THREE.InstancedMesh(ball, skin, crowning.length);
  domes.frustumCulled = false;
  domes.renderOrder = 3;
  scene.add(gas, domes);

  /* CO₂ leaving the crown, a carbon between two oxygens. */
  const flying = Array.from({ length: small ? 8 : 15 }, (_, i) => ({
    a: random() * Math.PI * 2,
    r: 0.15 + random() * 0.62,
    v: (i + random() * 0.6) / (small ? 8 : 15),
    turn: new THREE.Vector3(random() - 0.5, random() - 0.5, random() - 0.5).normalize(),
    phase: random() * 6.28,
  }));
  const atom = new THREE.SphereGeometry(1, 28, 18);
  const satin = (c: string) => new THREE.MeshPhysicalMaterial({ color: c, roughness: 0.28, clearcoat: 0.7, clearcoatRoughness: 0.2, envMapIntensity: 1.1 });
  const carbons = new THREE.InstancedMesh(atom, satin("#3a3f4d"), flying.length);
  const oxygens = new THREE.InstancedMesh(atom, satin("#e0412f"), flying.length * 2);
  const bonds = new THREE.InstancedMesh(new THREE.CylinderGeometry(1, 1, 1, 10), satin("#aab2c8"), flying.length * 2);
  for (const m of [carbons, oxygens, bonds]) {
    m.frustumCulled = false;
    scene.add(m);
  }

  /* The glass, drawn last so its reflections lie over what it holds. */
  const pane = glass({ tint: "#cfe2ff", edge: 0.055, body: 0.002, shine: 0.95 });
  const vessel = new THREE.Mesh(beakerGlass(), pane);
  vessel.renderOrder = 4;
  const print = new THREE.Mesh(
    new THREE.CylinderGeometry(R + 0.058, R + 0.058, 1.9, 48, 1, true, -0.12, 0.98),
    new THREE.MeshBasicMaterial({ map: printing(), transparent: true, depthWrite: false, opacity: 0.62, color: "#dfe8ff" }),
  );
  print.position.y = 1.5;
  print.renderOrder = 5;
  scene.add(vessel, print);
  const under = mirrored(pool, foam, vessel);
  scene.add(under);
  // What the shadow falls from: the glass itself is too clear to cast one, so a ring at its foot does.
  const foot = new THREE.Mesh(new THREE.CylinderGeometry(R + 0.03, R, 0.12, 48), new THREE.MeshBasicMaterial({ colorWrite: false, depthWrite: false }));
  foot.position.y = 0.06;
  foot.castShadow = true;
  scene.add(foot);

  /* ---------- State ---------- */
  const want: BeakerLook = { rise: 0.6, iso: "tdi", refused: false };
  const now = { rise: 0.35, refused: 0 };
  let laid = -1;
  let W = 1;
  let H = 1;
  let time = 0;
  let pointer = 0;
  let wake = () => {};
  const drag = turning(canvas, { az: 0.26, el: 0.17, low: 0.05, high: 0.62 }, () => wake());
  const look = { low: new THREE.Color(LOOK.tdi!.low), high: new THREE.Color(LOOK.tdi!.high), foam: new THREE.Color(LOOK.tdi!.foam) };
  const to = new THREE.Color();
  const p = new THREE.Vector3();
  const spin = new THREE.Quaternion();
  const stick = new THREE.Quaternion();
  const dir = new THREE.Vector3();
  const focus = new THREE.Vector3(0, 1.5, 0);
  const foamTop = () => LIQUID_TOP + 0.05 + now.rise * 2.62;
  let dist = 9;

  function size(w: number, h: number, ratio: number) {
    W = w;
    H = h;
    const wide = w >= 900;
    // The copy takes the left of a wide stage, so the beaker stands right of the middle.
    frameTo(s, w, h, Math.min(ratio, small ? 1.75 : 2), wide ? [0.205, 0.015] : [0, 0.01]);
    dist = wide ? 9.3 : 9.7 / clamp(w / h, 0.72, 1);
    lights.userData.scale.value = h * Math.min(ratio, 2) * 2.05;
  }

  const anchors: Record<string, () => THREE.Vector3> = {
    iso: () => p.set(0.93, 0.36, 0.34),
    polyol: () => p.set(-0.93, 0.2, 0.3),
    water: () => p.set(-0.92, 0.5, 0.32),
    co2: () => p.set(0.4, Math.min(foamTop() + 0.12, 3.6), 0.2),
    urea: () => p.set(0.9, LIQUID_TOP + (foamTop() - LIQUID_TOP) * 0.56, 0.3),
    urethane: () => p.set(-0.9, LIQUID_TOP + (foamTop() - LIQUID_TOP) * 0.66, 0.3),
  };

  function frame(dt: number, pins: Pins, motion: boolean) {
    time += dt;
    const k = 1 - Math.exp(-dt * (motion ? 2.4 : 60));
    now.rise = mix(now.rise, want.refused ? 0 : want.rise, k * 0.7);
    now.refused = mix(now.refused, want.refused ? 1 : 0, k);
    const goal = LOOK[want.iso] ?? LOOK.tdi!;
    look.low.lerp(to.set(goal.low), k);
    look.high.lerp(to.set(goal.high), k);
    look.foam.lerp(to.set(goal.foam), k);

    drag.step(motion ? dt : 1, motion ? 0.2 : 0);
    orbit(camera, drag.az + pointer * 0.07, drag.el, dist, focus);

    const no = now.refused;
    const u = mixMat.userData.liquid;
    u.lLow.value.copy(look.low).lerp(CORAL, no * 0.35);
    u.lHigh.value.copy(look.high).lerp(CORAL, no * 0.6);
    u.lGlow.value = 0.92 - no * 0.2 + (motion ? Math.sin(time * 1.3) * 0.02 : 0);
    glowLight.color.copy(look.high).lerp(CORAL, no);
    top.material.userData.bench.bGlow.value.copy(glowLight.color).multiplyScalar(0.06);
    pane.userData.glass.gTint.value.set("#cfe2ff").lerp(CORAL, no * 0.8);
    foamMat.color.copy(look.foam);

    const y = foamTop();
    if (Math.abs(y - laid) > 0.0015) {
      rise(y);
      laid = y;
    }
    const shown = y - LIQUID_TOP > 0.07;
    foam.visible = shown;
    under.children[1]!.visible = shown;

    // Gas climbs while the reaction runs; a refused recipe makes none.
    const flow = motion ? (0.3 + now.rise) * (1 - no) : 0;
    climbing.forEach((b, i) => {
      b.v += dt * b.speed * flow;
      if (b.v > 1) b.v -= 1;
      const sway = Math.sin(time * 2 + i) * 0.01;
      put(gas, i, Math.cos(b.a) * b.r + sway, 0.13 + b.v * (LIQUID_TOP - 0.16), Math.sin(b.a) * b.r, b.size * (0.5 + b.v * 0.7) * (1 - no));
    });
    gas.instanceMatrix.needsUpdate = true;
    crowning.forEach((b, i) => {
      if (motion) b.life += dt * b.speed;
      if (b.life > 1) b.life -= 1;
      // Where the crown is at this radius.
      const crown = Math.min((y - LIQUID_TOP) * 0.66, 0.56);
      const at = y - crown + crown * Math.sqrt(Math.max(0, 1 - (b.r / 0.97) ** 2.7));
      const grow = smooth(b.life / 0.55) * (b.life > 0.97 ? 0 : 1);
      put(domes, i, Math.cos(b.a) * b.r, at, Math.sin(b.a) * b.r, shown ? Math.max(1e-4, b.size * grow * Math.min(1, now.rise * 2)) : 1e-4);
    });
    domes.instanceMatrix.needsUpdate = true;

    flying.forEach((m, i) => {
      if (motion) m.v = (m.v + dt * 0.055 * (0.5 + now.rise)) % 1;
      const fade = smooth(m.v / 0.16) * smooth((1 - m.v) / 0.3) * (shown ? Math.min(1, now.rise * 3) : 0);
      const size = Math.max(1e-4, 0.052 * fade);
      const a = m.a + m.v * 1.3 + Math.sin(m.phase + m.v * 5) * 0.2;
      const r = m.r * (0.75 + m.v * 0.95);
      const x = Math.cos(a) * r;
      const yy = y - 0.12 + m.v * 1.85;
      const z = Math.sin(a) * r;
      spin.setFromAxisAngle(m.turn, m.phase + time * (motion ? 0.5 : 0));
      dir.set(0, 1, 0).applyQuaternion(spin);
      put(carbons, i, x, yy, z, size * 1.16);
      along(dir.x, dir.y, dir.z, stick);
      for (const e of [0, 1]) {
        const g = e ? 1 : -1;
        put(oxygens, i * 2 + e, x + dir.x * size * 2.5 * g, yy + dir.y * size * 2.5 * g, z + dir.z * size * 2.5 * g, size);
        put(bonds, i * 2 + e, x + dir.x * size * 1.25 * g, yy + dir.y * size * 1.25 * g, z + dir.z * size * 1.25 * g, [size * 0.34, size * 2.5, size * 0.34], stick);
      }
    });
    for (const m of [carbons, oxygens, bonds]) m.instanceMatrix.needsUpdate = true;

    renderer.render(scene, camera);
    for (const [id, at] of Object.entries(anchors)) {
      const v = at().project(camera);
      pins[id] = { x: ((v.x + 1) / 2) * W, y: ((1 - v.y) / 2) * H, hidden: v.z > 1 };
    }
  }

  return {
    size,
    frame,
    /** Starts compiling every shader the scene draws with and resolves once they are ready. Where the browser compiles
     *  them in parallel (KHR_parallel_shader_compile) the page is free meanwhile, and the first frame no longer stops to
     *  wait for them; the programs are the ones that frame would have built. */
    compile: () => renderer.compileAsync(scene, camera),
    set(next: BeakerLook) {
      Object.assign(want, next);
    },
    /** -1 to 1, from the pointer's place across the stage. */
    lean(x: number) {
      pointer = clamp(x, -1, 1);
    },
    /** Called when a drag wants a frame drawn. */
    onDrag(fn: () => void) {
      wake = fn;
    },
    /** True once the scene has caught up with the last change. */
    settled() {
      return Math.abs(now.rise - (want.refused ? 0 : want.rise)) < 0.002 && Math.abs(now.refused - (want.refused ? 1 : 0)) < 0.002;
    },
  };
}

/** Bakes the foam's texture ahead of the scene, so that the two are separate tasks. */
export const prepare = () => void foamCells();
