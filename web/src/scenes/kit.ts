/**
 * What the 3D scenes share: a dark studio with soft lights to reflect, glass and foam to build from, a bench to stand
 * things on, and a camera that turns when the scene is dragged. Nothing here knows any chemistry.
 */
import * as THREE from "three";
import { clamp, rng } from "../figures/lib";

export type Hue = THREE.ColorRepresentation;

/* ---------- The studio ---------- */

export interface Studio {
  renderer: THREE.WebGLRenderer;
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  key: THREE.SpotLight;
  /** Gives back the graphics memory. */
  dispose(): void;
}

/** A renderer, a scene lit by a warm key light and a coloured rim, and softboxes that only the reflections see. */
export function studio(
  canvas: HTMLCanvasElement,
  o: { small: boolean; key?: Hue; rim?: Hue; fill?: Hue; exposure?: number; fov?: number; shadows?: boolean; back?: number },
): Studio {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: "high-performance" });
  renderer.setClearColor(0x000000, 0);
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = o.exposure ?? 1.3;
  renderer.shadowMap.enabled = o.shadows ?? true;
  renderer.shadowMap.type = THREE.PCFSoftShadowMap;

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(o.fov ?? 30, 1, 0.1, 60);

  const env = surround(renderer, scene, o.key ?? "#fff1dc", o.rim ?? "#7db7ff", o.fill ?? "#39456e");

  const key = new THREE.SpotLight(o.key ?? "#fff1dc", 92, 0, 0.52, 0.75, 2);
  key.position.set(-3.6, 7.2, 4.6);
  key.castShadow = o.shadows ?? true;
  key.shadow.mapSize.setScalar(o.small ? 512 : 1024);
  key.shadow.bias = -0.0004;
  key.shadow.normalBias = 0.02;
  key.shadow.radius = 5;
  key.shadow.camera.near = 2;
  key.shadow.camera.far = 16;
  const rim = new THREE.DirectionalLight(o.rim ?? "#7db7ff", o.back ?? 2.4);
  rim.position.set(4.4, 3.4, -5);
  scene.add(key, key.target, rim, new THREE.HemisphereLight("#cfdcff", "#1a1410", 0.35));

  return {
    renderer,
    scene,
    camera,
    key,
    dispose() {
      scene.traverse((x) => {
        const mesh = x as THREE.Mesh;
        mesh.geometry?.dispose();
        for (const m of ([] as (THREE.Material | undefined)[]).concat(mesh.material ?? [])) {
          if (!m) continue;
          for (const v of Object.values(m)) if (v instanceof THREE.Texture) v.dispose();
          m.dispose();
        }
      });
      env.dispose();
      renderer.dispose();
      renderer.forceContextLoss();
    },
  };
}

/** Lights a scene with the room below, which only its reflections see. */
export function surround(renderer: THREE.WebGLRenderer, scene: THREE.Scene, key: Hue, rim: Hue, fill: Hue) {
  const room = softboxes(key, rim, fill);
  const pmrem = new THREE.PMREMGenerator(renderer);
  const env = pmrem.fromScene(room, 0.02, 0.1, 40);
  scene.environment = env.texture;
  scene.environmentIntensity = 0.9;
  pmrem.dispose();
  room.traverse((x) => {
    if (x instanceof THREE.Mesh) {
      x.geometry.dispose();
      (x.material as THREE.Material).dispose();
    }
  });
  return env;
}

/** The room the glass reflects: tall soft boxes either side, a panel above and a dim wall. */
function softboxes(key: Hue, rim: Hue, fill: Hue) {
  const room = new THREE.Scene();
  const wall = new THREE.Mesh(
    new THREE.SphereGeometry(16, 24, 16),
    new THREE.MeshBasicMaterial({ color: new THREE.Color(fill).multiplyScalar(0.16), side: THREE.BackSide }),
  );
  room.add(wall);
  const box = (hue: Hue, power: number, w: number, h: number, x: number, y: number, z: number) => {
    const m = new THREE.Mesh(
      new THREE.PlaneGeometry(w, h),
      new THREE.MeshBasicMaterial({ color: new THREE.Color(hue).multiplyScalar(power), side: THREE.DoubleSide }),
    );
    m.position.set(x, y, z);
    m.lookAt(0, 1, 0);
    room.add(m);
  };
  box(key, 5.2, 2.2, 8, -9.5, 4.5, 2.2);
  box(rim, 5, 1.1, 9, 9, 4, -2.4);
  box(rim, 2.2, 0.9, 7, -7, 3, -8);
  box("#ffffff", 2.6, 7, 3.4, 0, 11, 1);
  return room;
}

/** Sizes the renderer and points the camera; the shift slides the picture right and down, as shares of the canvas. */
export function frameTo(s: Studio, w: number, h: number, ratio: number, shift: [x: number, y: number] = [0, 0]) {
  s.renderer.setPixelRatio(ratio);
  s.renderer.setSize(w, h, false);
  s.camera.aspect = w / h;
  if (shift[0] || shift[1]) s.camera.setViewOffset(w, h, -shift[0] * w, -shift[1] * h, w, h);
  else s.camera.clearViewOffset();
  s.camera.updateProjectionMatrix();
}

/* ---------- Turning ---------- */

export interface Turn {
  az: number;
  el: number;
  /** Moves toward what the drag asks for. True while still moving. */
  step(dt: number, drift: number): boolean;
}
/** Dragging sideways turns the scene and, with a mouse, dragging up and down tilts it; a finger's up and down still
 *  scrolls the page. The turn coasts to a stop, and an untouched scene drifts by `drift` radians either way. */
export function turning(
  el: HTMLElement,
  o: { az: number; el: number; reach?: number; low?: number; high?: number; onUse?: () => void },
  poke: () => void,
): Turn {
  const reach = o.reach ?? Infinity;
  let az = 0;
  let tilt = o.el;
  let speed = 0;
  let held: number | undefined;
  let last = [0, 0];
  let clock = 0;
  let used = false;
  const t: Turn = {
    az: o.az,
    el: o.el,
    step(dt, drift) {
      clock += dt;
      if (held === undefined) {
        az = clamp(az + speed * dt, -reach, reach);
        speed *= Math.exp(-dt * 3.2);
      }
      const want = o.az + az + (used ? 0 : Math.sin(clock * 0.22) * drift);
      const k = 1 - Math.exp(-dt * 9);
      t.az += (want - t.az) * k;
      t.el += (tilt - t.el) * k;
      return Math.abs(want - t.az) > 1e-4 || Math.abs(tilt - t.el) > 1e-4 || Math.abs(speed) > 1e-3;
    },
  };
  el.addEventListener("pointerdown", (e) => {
    if (e.button) return;
    held = e.pointerId;
    last = [e.clientX, e.clientY];
    speed = 0;
    el.setPointerCapture(e.pointerId);
    el.dataset.grab = "";
  });
  el.addEventListener("pointermove", (e) => {
    if (e.pointerId !== held) return;
    const dx = e.clientX - last[0]!;
    const dy = e.clientY - last[1]!;
    last = [e.clientX, e.clientY];
    if (!used && dx) {
      used = true;
      o.onUse?.();
    }
    az = clamp(az - dx * 0.0062, -reach, reach);
    speed = clamp(-dx * 0.18, -2.4, 2.4);
    if (e.pointerType === "mouse") tilt = clamp(tilt + dy * 0.004, o.low ?? 0.05, o.high ?? 1.1);
    poke();
  });
  const drop = (e: PointerEvent) => {
    if (e.pointerId !== held) return;
    held = undefined;
    delete el.dataset.grab;
    poke();
  };
  el.addEventListener("pointerup", drop);
  el.addEventListener("pointercancel", drop);
  return t;
}

/** Puts the camera on its sphere around a point. */
export function orbit(camera: THREE.PerspectiveCamera, az: number, el: number, dist: number, at: THREE.Vector3) {
  camera.position.set(
    at.x + Math.sin(az) * Math.cos(el) * dist,
    at.y + Math.sin(el) * dist,
    at.z + Math.cos(az) * Math.cos(el) * dist,
  );
  camera.lookAt(at);
}

/* ---------- Glass ---------- */

/** Clear glass: only what it reflects, a brighter edge and a breath of tint, laid over what is behind it. */
export function glass(o: { tint?: Hue; edge?: number; body?: number; rough?: number; shine?: number } = {}) {
  const m = new THREE.MeshPhysicalMaterial({
    color: 0x000000,
    metalness: 0,
    roughness: o.rough ?? 0.05,
    ior: 1.5,
    envMapIntensity: o.shine ?? 1.2,
    transparent: true,
    depthWrite: false,
    premultipliedAlpha: true,
    side: THREE.DoubleSide,
  });
  const uniforms = {
    gTint: { value: new THREE.Color(o.tint ?? "#bcd6ff") },
    gEdge: { value: o.edge ?? 0.16 },
    gBody: { value: o.body ?? 0.006 },
    gShow: { value: 1 },
  };
  m.userData.glass = uniforms;
  m.customProgramCacheKey = () => "studio-glass";
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms);
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nuniform vec3 gTint; uniform float gEdge; uniform float gBody; uniform float gShow;")
      .replace(
        "#include <opaque_fragment>",
        `float gF = pow(1.0 - clamp(abs(dot(normalize(normal), normalize(vViewPosition))), 0.0, 1.0), 2.6);
vec3 gC = (outgoingLight + gTint * (gBody + gF * gEdge)) * gShow;
gl_FragColor = vec4(gC, clamp(max(max(gC.r, gC.g), gC.b) * 0.7 + gF * 0.2 * gShow, 0.0, 1.0));`,
      )
      .replace("#include <premultiplied_alpha_fragment>", "");
  };
  return m;
}

/** A coloured liquid with light coming through it: brighter in the middle, deeper at the edges and the bottom. */
export function liquid(low: Hue, high: Hue, top: number, o: { glow?: number; rough?: number } = {}) {
  const m = new THREE.MeshPhysicalMaterial({
    color: "#1a0f06",
    roughness: o.rough ?? 0.14,
    clearcoat: 1,
    clearcoatRoughness: 0.08,
    envMapIntensity: 0.8,
  });
  const uniforms = {
    lLow: { value: new THREE.Color(low) },
    lHigh: { value: new THREE.Color(high) },
    lTop: { value: top },
    lGlow: { value: o.glow ?? 1 },
  };
  m.userData.liquid = uniforms;
  m.customProgramCacheKey = () => "studio-liquid";
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying float vLy;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvLy = position.y;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying float vLy; uniform vec3 lLow; uniform vec3 lHigh; uniform float lTop; uniform float lGlow;")
      .replace(
        "#include <emissivemap_fragment>",
        `#include <emissivemap_fragment>
float lT = clamp(vLy / lTop, 0.0, 1.0);
float lN = clamp(abs(dot(normalize(normal), normalize(vViewPosition))), 0.0, 1.0);
totalEmissiveRadiance += mix(lLow, lHigh, smoothstep(0.05, 0.95, lT)) * (0.16 + 0.84 * pow(lN, 1.5)) * lGlow;`,
      );
  };
  return m;
}

/* ---------- Foam ---------- */

let cellMaps: { normal: THREE.DataTexture; tone: THREE.DataTexture } | undefined;
/** Two tiles of foam cells, no two alike: which way the surface faces, and how dark each pore is. */
export function foamCells(size = 512, across = 24): { normal: THREE.DataTexture; tone: THREE.DataTexture } {
  if (cellMaps) return cellMaps;
  const random = rng(4711);
  const pts = Array.from({ length: across * across }, () => [random(), random(), random(), random()] as const);
  const height = new Float32Array(size * size);
  const shade = new Float32Array(size * size);
  for (let y = 0; y < size; y++) {
    const fy = (y / size) * across;
    const cy = Math.floor(fy);
    for (let x = 0; x < size; x++) {
      const fx = (x / size) * across;
      const cx = Math.floor(fx);
      let d1 = 9;
      let d2 = 9;
      let who = pts[0]!;
      for (let oy = -1; oy <= 1; oy++)
        for (let ox = -1; ox <= 1; ox++) {
          const p = pts[((cy + oy + across) % across) * across + ((cx + ox + across) % across)]!;
          // A cell's own size, so big and small cells sit side by side.
          const d = Math.hypot(cx + ox + p[0] - fx, cy + oy + p[1] - fy) - p[2] * 0.3;
          if (d < d1) {
            d2 = d1;
            d1 = d;
            who = p;
          } else if (d < d2) d2 = d;
        }
      const wall = clamp((d2 - d1) * 2.6, 0, 1);
      const i = y * size + x;
      // A dish with a raised rim; one cell in five is open and dark inside.
      const dish = wall * wall * (3 - 2 * wall);
      const open = who[3] < 0.1 ? 1 : 0;
      height[i] = 1 - dish * (0.4 + 0.4 * open);
      shade[i] = 1 - dish * (0.07 + 0.2 * open) - (who[2] - 0.5) * 0.05;
    }
  }
  const n = new Uint8Array(size * size * 4);
  const c = new Uint8Array(size * size * 4);
  const at = (x: number, y: number) => height[((y + size) % size) * size + ((x + size) % size)]!;
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const i = (y * size + x) * 4;
      const nx = (at(x - 1, y) - at(x + 1, y)) * 2.4;
      const ny = (at(x, y - 1) - at(x, y + 1)) * 2.4;
      const l = Math.hypot(nx, ny, 1);
      n[i] = Math.round((nx / l / 2 + 0.5) * 255);
      n[i + 1] = Math.round((ny / l / 2 + 0.5) * 255);
      n[i + 2] = Math.round((1 / l / 2 + 0.5) * 255);
      n[i + 3] = 255;
      const s = shade[i / 4]!;
      // Pores warm as they darken, the way light does inside foam.
      c[i] = Math.round(255 * clamp(s ** 0.8, 0, 1));
      c[i + 1] = Math.round(255 * clamp(s, 0, 1));
      c[i + 2] = Math.round(255 * clamp(s ** 1.35, 0, 1));
      c[i + 3] = 255;
    }
  const make = (data: Uint8Array, colour: boolean) => {
    const t = new THREE.DataTexture(data, size, size, THREE.RGBAFormat);
    t.wrapS = t.wrapT = THREE.RepeatWrapping;
    t.magFilter = THREE.LinearFilter;
    t.minFilter = THREE.LinearMipmapLinearFilter;
    t.generateMipmaps = true;
    t.anisotropy = 8;
    t.colorSpace = colour ? THREE.SRGBColorSpace : THREE.NoColorSpace;
    t.needsUpdate = true;
    return t;
  };
  cellMaps = { normal: make(n, false), tone: make(c, true) };
  return cellMaps;
}

/** Foam as a solid: cream, matt, cells on the surface, and light carried a little way round its edges. */
export function foamMaterial(colour: Hue, o: { depth?: number; warm?: number } = {}) {
  const maps = foamCells();
  const m = new THREE.MeshStandardMaterial({
    color: colour,
    map: maps.tone,
    normalMap: maps.normal,
    normalScale: new THREE.Vector2(o.depth ?? 0.9, o.depth ?? 0.9),
    roughness: 0.92,
    metalness: 0,
    envMapIntensity: 0.75,
  });
  const uniforms = { fWarm: { value: new THREE.Color("#ffb067").multiplyScalar(o.warm ?? 0.1) } };
  m.userData.foam = uniforms;
  m.customProgramCacheKey = () => "studio-foam";
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms);
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nuniform vec3 fWarm;")
      .replace(
        "#include <emissivemap_fragment>",
        `#include <emissivemap_fragment>
totalEmissiveRadiance += fWarm * diffuseColor.rgb * (0.35 + 0.65 * pow(1.0 - clamp(abs(dot(normalize(vNormal), normalize(vViewPosition))), 0.0, 1.0), 1.6));`,
      );
  };
  return m;
}

/* ---------- The bench ---------- */

/** A dark slate top that fades out at its edge, so the scene sits in the page with no border. */
export function bench(radius: number, o: { colour?: Hue; rough?: number; solid?: number; glow?: Hue } = {}) {
  const m = new THREE.MeshPhysicalMaterial({
    color: o.colour ?? "#11141d",
    roughness: o.rough ?? 0.34,
    metalness: 0,
    // Slate, not a mirror: a full highlight from the rim light would wash the bench out from some angles.
    specularIntensity: 0.1,
    transparent: true,
    envMapIntensity: 0.5,
  });
  const uniforms = {
    bR: { value: radius },
    bSolid: { value: o.solid ?? 0.9 },
    bGlow: { value: new THREE.Color(o.glow ?? "#000000") },
  };
  m.userData.bench = uniforms;
  m.customProgramCacheKey = () => "studio-bench";
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying vec2 vB;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvB = position.xy;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec2 vB; uniform float bR; uniform float bSolid; uniform vec3 bGlow;")
      .replace(
        "#include <emissivemap_fragment>",
        `#include <emissivemap_fragment>
float bD = length(vB);
totalEmissiveRadiance += bGlow * exp(-bD * 1.15);
diffuseColor.a *= bSolid * (1.0 - smoothstep(bR * 0.3, bR * 0.98, bD));`,
      );
  };
  const mesh = new THREE.Mesh(new THREE.CircleGeometry(radius, 96), m);
  mesh.rotation.x = -Math.PI / 2;
  mesh.receiveShadow = true;
  mesh.renderOrder = -1;
  return mesh;
}

/** The objects again, upside down under the bench, which lets a little of them through: a polished top's reflection. */
export function mirrored(...objects: THREE.Object3D[]) {
  const under = new THREE.Group();
  under.scale.y = -1;
  for (const o of objects) {
    const twin = o.clone();
    twin.traverse((x) => {
      x.castShadow = x.receiveShadow = false;
      x.renderOrder = -3;
    });
    under.add(twin);
  }
  return under;
}

/** Round, soft lights far behind the scene, out of focus. */
export function bokeh(count: number, hues: Hue[], o: { seed?: number; wide?: number; high?: number; z?: number; size?: number; alpha?: number } = {}) {
  const random = rng(o.seed ?? 5);
  const pos = new Float32Array(count * 3);
  const col = new Float32Array(count * 4);
  const size = new Float32Array(count);
  const c = new THREE.Color();
  for (let i = 0; i < count; i++) {
    pos.set([(random() - 0.5) * (o.wide ?? 16), 0.2 + random() * (o.high ?? 6), (o.z ?? -9) - random() * 4], i * 3);
    c.set(hues[Math.floor(random() * hues.length)]!);
    col.set([c.r, c.g, c.b, (0.25 + 0.75 * random() ** 2) * (o.alpha ?? 0.16)], i * 4);
    size[i] = (0.5 + random()) * (o.size ?? 0.9);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("tone", new THREE.BufferAttribute(col, 4));
  g.setAttribute("size", new THREE.BufferAttribute(size, 1));
  const uniforms = { uScale: { value: 800 } };
  const points = new THREE.Points(
    g,
    new THREE.ShaderMaterial({
      uniforms,
      transparent: true,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
      vertexShader: `attribute float size; attribute vec4 tone; uniform float uScale; varying vec4 vC;
void main() { vC = tone; vec4 mv = modelViewMatrix * vec4(position, 1.0); gl_PointSize = size * uScale / -mv.z; gl_Position = projectionMatrix * mv; }`,
      fragmentShader: `varying vec4 vC;
void main() { float d = length(gl_PointCoord - 0.5) * 2.0; float a = smoothstep(1.0, 0.86, d) * (0.62 + 0.38 * smoothstep(0.3, 0.95, d)); gl_FragColor = vec4(vC.rgb * a * vC.a, a * vC.a); }`,
    }),
  );
  points.frustumCulled = false;
  points.renderOrder = -5;
  points.userData.scale = uniforms.uScale;
  return points;
}

/* ---------- Small parts ---------- */

/** Smooth bumps in space, from a few slow waves: enough to make a surface look risen rather than turned. */
export function lumps(seed: number, waves = 7) {
  const random = rng(seed);
  const w = Array.from({ length: waves }, () => [1.5 + random() * 3.2, 1.5 + random() * 3.2, 1.5 + random() * 3.2, random() * 6.28, 0.5 + random() * 0.5]);
  const sum = w.reduce((a, k) => a + k[4]!, 0);
  return (x: number, y: number, z: number) => {
    let v = 0;
    for (const k of w) v += Math.sin(x * k[0]! + k[3]!) * Math.sin(y * k[1]! + k[3]! * 1.7) * Math.cos(z * k[2]! + k[3]! * 0.6) * k[4]!;
    return (v / sum) * 2.2;
  };
}

/** Fills an instanced mesh from a list of places and sizes. */
const M = new THREE.Matrix4();
const Q = new THREE.Quaternion();
const P = new THREE.Vector3();
const S = new THREE.Vector3();
export function put(mesh: THREE.InstancedMesh, i: number, x: number, y: number, z: number, size: number | [number, number, number], turn?: THREE.Quaternion) {
  P.set(x, y, z);
  if (typeof size === "number") S.setScalar(size);
  else S.set(...size);
  mesh.setMatrixAt(i, M.compose(P, turn ?? Q.identity(), S));
}
/** The turn that lays a cylinder (standing on y) along a direction. */
export const along = (dx: number, dy: number, dz: number, out = new THREE.Quaternion()) =>
  out.setFromUnitVectors(UP, DIR.set(dx, dy, dz).normalize());
const UP = new THREE.Vector3(0, 1, 0);
const DIR = new THREE.Vector3();
