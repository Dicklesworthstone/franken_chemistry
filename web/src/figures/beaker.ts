/**
 * The hero's beaker, drawn with three.js: a polyol and isocyanate mix at the bottom and a foam that rises with the
 * carbon dioxide FrankenChemistry's pu calculator says the water makes. The picture is a picture (the height is not a
 * prediction); every number printed beside it comes from the calculator.
 */
import * as THREE from "three";
import { clamp, mix, rng } from "./lib";

export interface BeakerLook {
  /** 0 to 1: the foam's rise, scaled from the computed CO₂. */
  rise: number;
  iso: string;
  refused: boolean;
}
/** Points in the scene that the page's readouts are pinned to, in CSS pixels, recomputed every frame. */
export type Pins = Record<string, { x: number; y: number; hidden: boolean }>;

const ISO: Record<string, THREE.Color> = { tdi: new THREE.Color("#fbbf24"), mdi: new THREE.Color("#f08a3c") };
const POLYOL = new THREE.Color("#8b6cff");
const CORAL = new THREE.Color("#ff8f70");
const CREAM = new THREE.Color("#fff1d2");

const LIQUID_TOP = 0.62;
const RIM = 2.7;
const RADIUS = 1;

const glassVertex = /* glsl */ `
varying vec3 vN; varying vec3 vV; varying vec3 vP;
void main() {
  vec4 wp = modelMatrix * vec4(position, 1.0);
  vN = normalize(mat3(modelMatrix) * normal);
  vV = normalize(cameraPosition - wp.xyz);
  vP = wp.xyz;
  gl_Position = projectionMatrix * viewMatrix * wp;
}`;
const glassFragment = /* glsl */ `
uniform vec3 uTint; uniform float uStrength;
varying vec3 vN; varying vec3 vV; varying vec3 vP;
void main() {
  float facing = abs(dot(normalize(vN), normalize(vV)));
  float rim = pow(1.0 - facing, 3.0);
  // Two vertical highlights, as from a softbox on either side.
  float a1 = atan(vP.z, vP.x);
  float streak = smoothstep(0.06, 0.0, abs(a1 - 1.05)) * 0.55 + smoothstep(0.035, 0.0, abs(a1 - 2.2)) * 0.3;
  float fade = smoothstep(0.0, 0.25, vP.y) * (1.0 - smoothstep(${RIM - 0.1}, ${RIM + 0.05}, vP.y) * 0.4);
  float a = (0.025 + rim * 0.55 + streak * 0.5) * uStrength * fade;
  gl_FragColor = vec4(mix(vec3(0.75, 0.86, 1.0), uTint, 0.25) * a, a);
}`;

const liquidVertex = /* glsl */ `
varying vec3 vN; varying vec3 vV; varying float vY;
void main() {
  vec4 wp = modelMatrix * vec4(position, 1.0);
  vN = normalize(mat3(modelMatrix) * normal);
  vV = normalize(cameraPosition - wp.xyz);
  vY = wp.y;
  gl_Position = projectionMatrix * viewMatrix * wp;
}`;
const liquidFragment = /* glsl */ `
uniform vec3 uLow; uniform vec3 uHigh; uniform float uTop; uniform float uTime;
varying vec3 vN; varying vec3 vV; varying float vY;
void main() {
  float t = clamp(vY / uTop, 0.0, 1.0);
  vec3 col = mix(uLow, uHigh, smoothstep(0.0, 1.0, t));
  float facing = abs(dot(normalize(vN), normalize(vV)));
  float rim = pow(1.0 - facing, 2.0);
  float swirl = 0.5 + 0.5 * sin(vY * 18.0 - uTime * 1.3 + facing * 6.0);
  col += rim * 0.55 + swirl * 0.06;
  float a = 0.78 + rim * 0.2;
  gl_FragColor = vec4(col * a, a);
}`;

const bubbleVertex = /* glsl */ `
varying vec3 vN; varying vec3 vV; varying float vY;
void main() {
  vec4 wp = modelMatrix * instanceMatrix * vec4(position, 1.0);
  vN = normalize(mat3(modelMatrix) * mat3(instanceMatrix) * normal);
  vV = normalize(cameraPosition - wp.xyz);
  vY = wp.y;
  gl_Position = projectionMatrix * viewMatrix * wp;
}`;
const bubbleFragment = /* glsl */ `
uniform vec3 uCream; uniform vec3 uTint; uniform float uOpacity; uniform float uTop;
varying vec3 vN; varying vec3 vV; varying float vY;
void main() {
  float facing = abs(dot(normalize(vN), normalize(vV)));
  float rim = pow(1.0 - facing, 2.4);
  // A thin-film shimmer at grazing angles.
  vec3 film = 0.5 + 0.5 * cos(6.2831 * (rim * 1.4 + vec3(0.0, 0.33, 0.67)));
  vec3 col = mix(uCream, uTint, 0.22 + 0.25 * (1.0 - clamp(vY / max(uTop, 0.001), 0.0, 1.0)));
  col = mix(col, film, 0.28 * rim);
  float a = (0.035 + 0.5 * rim) * uOpacity;
  gl_FragColor = vec4(col * a, a);
}`;

const sparkVertex = /* glsl */ `
attribute float aSize;
uniform float uScale;
void main() {
  vec4 mv = modelViewMatrix * vec4(position, 1.0);
  gl_PointSize = aSize * uScale / -mv.z;
  gl_Position = projectionMatrix * mv;
}`;
const sparkFragment = /* glsl */ `
uniform vec3 uColor; uniform float uOpacity;
void main() {
  vec2 p = gl_PointCoord - 0.5;
  float d = length(p);
  float ring = smoothstep(0.5, 0.36, d) * (0.35 + 0.65 * smoothstep(0.18, 0.42, d));
  float a = ring * uOpacity;
  gl_FragColor = vec4(uColor * a, a);
}`;

const floorVertex = /* glsl */ `
varying vec2 vP;
void main() {
  vec4 wp = modelMatrix * vec4(position, 1.0);
  vP = wp.xz;
  gl_Position = projectionMatrix * viewMatrix * wp;
}`;
const floorFragment = /* glsl */ `
uniform vec3 uGlow;
varying vec2 vP;
void main() {
  float d = length(vP);
  float glow = exp(-d * 1.35) * 0.55;
  vec2 g = abs(fract(vP * 2.0) - 0.5);
  float grid = smoothstep(0.035, 0.0, min(g.x, g.y)) * exp(-d * 0.38) * 0.16;
  float ring = smoothstep(0.03, 0.0, abs(d - 1.32)) * 0.5 + smoothstep(0.02, 0.0, abs(d - 1.7)) * 0.18;
  vec3 col = uGlow * (glow + ring) + vec3(0.62, 0.68, 0.95) * grid;
  float a = clamp(glow + grid + ring * 0.8, 0.0, 1.0) * (1.0 - smoothstep(3.5, 6.5, d));
  gl_FragColor = vec4(col * a, a);
}`;

interface Cell {
  angle: number;
  r: number;
  v: number;
  size: number;
  phase: number;
}

export function beaker(canvas: HTMLCanvasElement, small: boolean) {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: "high-performance" });
  renderer.setClearColor(0x000000, 0);
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(30, 1, 0.1, 60);
  const add = (o: THREE.Object3D) => (scene.add(o), o);
  const additive = { transparent: true, depthWrite: false, blending: THREE.AdditiveBlending } as const;

  // The bench under the glass.
  const floorU = { uGlow: { value: ISO.tdi!.clone() } };
  const floor = add(
    new THREE.Mesh(
      new THREE.PlaneGeometry(16, 16),
      new THREE.ShaderMaterial({ vertexShader: floorVertex, fragmentShader: floorFragment, uniforms: floorU, ...additive }),
    ),
  );
  floor.rotation.x = -Math.PI / 2;

  // The liquid: polyol at the bottom shading into isocyanate where they meet.
  const liquidU = {
    uLow: { value: POLYOL.clone() },
    uHigh: { value: ISO.tdi!.clone() },
    uTop: { value: LIQUID_TOP },
    uTime: { value: 0 },
  };
  const liquidMat = new THREE.ShaderMaterial({ vertexShader: liquidVertex, fragmentShader: liquidFragment, uniforms: liquidU, ...additive });
  const liquid = add(new THREE.Mesh(new THREE.CylinderGeometry(RADIUS * 0.965, RADIUS * 0.94, LIQUID_TOP, 72, 1), liquidMat));
  liquid.position.y = LIQUID_TOP / 2 + 0.02;
  const surface = add(new THREE.Mesh(new THREE.CircleGeometry(RADIUS * 0.965, 72), liquidMat));
  surface.rotation.x = -Math.PI / 2;
  surface.position.y = LIQUID_TOP + 0.02;

  // The foam: cells packed on rings in layers, scaled to the height the CO₂ gives.
  const random = rng(7);
  const cells: Cell[] = [];
  const layers = small ? 13 : 17;
  const rings = small ? [0.3, 0.62, 0.9] : [0.14, 0.38, 0.62, 0.8, 0.93];
  for (let l = 0; l < layers; l++)
    for (const r of rings) {
      const count = Math.max(3, Math.round((2 * Math.PI * r) / (small ? 0.26 : 0.2)));
      const turn = random() * Math.PI * 2;
      for (let i = 0; i < count; i++)
        cells.push({
          angle: turn + (i / count) * Math.PI * 2 + (random() - 0.5) * 0.12,
          r: r + (random() - 0.5) * 0.05,
          v: (l + 0.5 + (random() - 0.5) * 0.5) / layers,
          size: 0.75 + random() * 0.55,
          phase: random() * Math.PI * 2,
        });
    }
  const bubbleU = {
    uCream: { value: CREAM.clone() },
    uTint: { value: ISO.tdi!.clone() },
    uOpacity: { value: 1 },
    uTop: { value: 2 },
  };
  const foam = new THREE.InstancedMesh(
    new THREE.IcosahedronGeometry(1, small ? 1 : 2),
    new THREE.ShaderMaterial({ vertexShader: bubbleVertex, fragmentShader: bubbleFragment, uniforms: bubbleU, ...additive }),
    cells.length,
  );
  foam.frustumCulled = false;
  add(foam);

  // Gas rising through the liquid and the foam.
  const sparks = small ? 70 : 140;
  const sparkPos = new Float32Array(sparks * 3);
  const sparkSize = new Float32Array(sparks);
  const sparkSpeed = new Float32Array(sparks);
  for (let i = 0; i < sparks; i++) {
    const a = random() * Math.PI * 2;
    const r = Math.sqrt(random()) * 0.85;
    sparkPos.set([Math.cos(a) * r, random() * 2.4, Math.sin(a) * r], i * 3);
    sparkSize[i] = 16 + random() * 34;
    sparkSpeed[i] = 0.35 + random() * 0.6;
  }
  const sparkGeo = new THREE.BufferGeometry();
  sparkGeo.setAttribute("position", new THREE.BufferAttribute(sparkPos, 3));
  sparkGeo.setAttribute("aSize", new THREE.BufferAttribute(sparkSize, 1));
  const sparkU = { uColor: { value: new THREE.Color("#c9f1ff") }, uOpacity: { value: 0.8 }, uScale: { value: 1 } };
  const spark = add(
    new THREE.Points(sparkGeo, new THREE.ShaderMaterial({ vertexShader: sparkVertex, fragmentShader: sparkFragment, uniforms: sparkU, ...additive })),
  );
  spark.frustumCulled = false;

  // The glass, drawn last so the contents glow through it.
  const glassU = { uTint: { value: ISO.tdi!.clone() }, uStrength: { value: 1 } };
  const glassMat = new THREE.ShaderMaterial({
    vertexShader: glassVertex,
    fragmentShader: glassFragment,
    uniforms: glassU,
    side: THREE.DoubleSide,
    ...additive,
  });
  const glass = add(new THREE.Mesh(new THREE.CylinderGeometry(RADIUS * 1.03, RADIUS * 1.0, RIM, 96, 1, true), glassMat));
  glass.position.y = RIM / 2;
  const base = add(new THREE.Mesh(new THREE.CircleGeometry(RADIUS * 1.0, 72), glassMat));
  base.rotation.x = -Math.PI / 2;
  base.position.y = 0.01;
  const lip = add(
    new THREE.Mesh(
      new THREE.TorusGeometry(RADIUS * 1.03, 0.018, 12, 120),
      new THREE.MeshBasicMaterial({ color: new THREE.Color("#cfe2ff"), transparent: true, opacity: 0.55, depthWrite: false, blending: THREE.AdditiveBlending }),
    ),
  );
  lip.rotation.x = Math.PI / 2;
  lip.position.y = RIM;
  // Graduations on the side facing the viewer.
  const marks: number[] = [];
  for (let y = 0.5; y < RIM - 0.2; y += 0.25) {
    const long = Math.abs((y * 2) % 1) < 0.01;
    const span = long ? 0.3 : 0.16;
    for (let k = 0; k < 12; k++) {
      const a0 = Math.PI / 2 - span / 2 + (span * k) / 12 + 0.35;
      const a1 = Math.PI / 2 - span / 2 + (span * (k + 1)) / 12 + 0.35;
      marks.push(Math.cos(a0) * 1.035, y, Math.sin(a0) * 1.035, Math.cos(a1) * 1.035, y, Math.sin(a1) * 1.035);
    }
  }
  const markGeo = new THREE.BufferGeometry();
  markGeo.setAttribute("position", new THREE.Float32BufferAttribute(marks, 3));
  add(new THREE.LineSegments(markGeo, new THREE.LineBasicMaterial({ color: new THREE.Color("#b9c8ff"), transparent: true, opacity: 0.35, depthWrite: false })));

  /* ---------- State ---------- */
  const want: BeakerLook = { rise: 0.6, iso: "tdi", refused: false };
  const now = { rise: 0.6, refused: 0 };
  const tint = ISO.tdi!.clone();
  let W = 1;
  let H = 1;
  let pointer = 0;
  let time = 0;
  const m = new THREE.Matrix4();
  const q = new THREE.Quaternion();
  const s = new THREE.Vector3();
  const p = new THREE.Vector3();
  const foamTop = () => LIQUID_TOP + 0.05 + now.rise * 2.55;

  function size(w: number, h: number, ratio: number) {
    W = w;
    H = h;
    renderer.setPixelRatio(ratio);
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    // Frame the beaker and its foam whatever the shape of the stage.
    const fit = small ? 7.6 / Math.min(1, Math.max(camera.aspect, 0.75)) : camera.aspect < 0.9 ? 9.4 / Math.max(camera.aspect, 0.55) : 8.6;
    camera.userData.distance = Math.min(15, fit);
    camera.updateProjectionMatrix();
    sparkU.uScale.value = h * ratio * 0.012;
  }

  const anchors: Record<string, () => THREE.Vector3> = {
    iso: () => p.set(0.98, 0.34, 0.28),
    polyol: () => p.set(-0.98, 0.2, 0.3),
    water: () => p.set(-0.96, 0.55, 0.32),
    co2: () => p.set(0.42, Math.min(foamTop() + 0.08, 3.5), 0.4),
    urea: () => p.set(0.95, LIQUID_TOP + (foamTop() - LIQUID_TOP) * 0.5, 0.3),
    urethane: () => p.set(-0.95, LIQUID_TOP + (foamTop() - LIQUID_TOP) * 0.62, 0.3),
  };

  function frame(dt: number, pins: Pins, motion: boolean) {
    time += dt;
    const k = 1 - Math.exp(-dt * (motion ? 2.4 : 60));
    now.rise = mix(now.rise, want.refused ? 0 : want.rise, k * 0.8);
    now.refused = mix(now.refused, want.refused ? 1 : 0, k);
    tint.lerp(ISO[want.iso] ?? ISO.tdi!, k);

    // Camera: a slow drift, nudged by the pointer.
    const az = (motion ? Math.sin(time * 0.16) * 0.32 : 0.18) + pointer * 0.22;
    const d = camera.userData.distance as number;
    camera.position.set(Math.sin(az) * d, 2.9, Math.cos(az) * d);
    camera.lookAt(0, 1.45, 0);

    const coral = now.refused;
    const high = tint.clone().lerp(CORAL, coral);
    liquidU.uHigh.value.copy(high);
    liquidU.uLow.value.copy(POLYOL).lerp(CORAL, coral * 0.6);
    liquidU.uTime.value = time;
    floorU.uGlow.value.copy(high);
    glassU.uTint.value.copy(high);
    bubbleU.uTint.value.copy(tint);
    const top = foamTop();
    const height = top - LIQUID_TOP;
    bubbleU.uTop.value = top;
    bubbleU.uOpacity.value = clamp(height / 0.35, 0, 1) * (1 - coral);

    // Cells: their spacing follows the height, and the top rounds into a dome above the rim.
    const spacing = Math.min(height / layers, small ? 0.26 : 0.2);
    cells.forEach((c, i) => {
      const dome = Math.max(0, c.v - 0.78) / 0.22;
      const over = clamp((top - RIM) / 0.6, 0, 1);
      const shrink = 1 - dome * dome * (0.45 + 0.35 * over);
      const r = c.r * RADIUS * 0.96 * shrink * (1 + over * 0.12 * (1 - dome));
      const wob = motion ? Math.sin(time * 1.4 + c.phase) * 0.012 : 0;
      p.set(Math.cos(c.angle) * r, LIQUID_TOP + 0.04 + c.v * height + wob, Math.sin(c.angle) * r);
      const sc = Math.max(0.0001, spacing * 0.58 * c.size * (1 + (motion ? Math.sin(time * 0.9 + c.phase) * 0.04 : 0)));
      s.set(sc, sc * 0.92, sc);
      m.compose(p, q, s);
      foam.setMatrixAt(i, m);
    });
    foam.instanceMatrix.needsUpdate = true;

    // Gas: rises while the reaction runs; stops when the request was refused.
    const flow = (0.25 + now.rise) * (1 - coral);
    sparkU.uOpacity.value = 0.75 * (1 - coral) * clamp(now.rise * 3, 0.15, 1);
    for (let i = 0; i < sparks; i++) {
      let y = sparkPos[i * 3 + 1]!;
      if (motion) y += dt * sparkSpeed[i]! * flow;
      if (y > top) y = 0.08 + (y - top) * 0.1;
      sparkPos[i * 3 + 1] = y;
    }
    sparkGeo.attributes.position!.needsUpdate = true;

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
    set(look: BeakerLook) {
      Object.assign(want, look);
    },
    /** -1 to 1, from the pointer's place across the stage. */
    lean(x: number) {
      pointer = clamp(x, -1, 1);
    },
    /** True once the scene has caught up with the last change. */
    settled() {
      return Math.abs(now.rise - (want.refused ? 0 : want.rise)) < 0.002 && Math.abs(now.refused - (want.refused ? 1 : 0)) < 0.002;
    },
  };
}
