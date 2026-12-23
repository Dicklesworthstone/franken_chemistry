/**
 * Two foam pads under two warm probes. The pad on the left holds wax capsules that turn from white to amber as they
 * melt; the glow runs down each pad with its temperature. The scene draws whatever moment it is handed: the numbers come
 * from contact-model.ts, and the pads' thickness and the capsules' size are drawn far larger than life.
 */
import * as THREE from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import { clamp, mix, rng, smooth } from "../figures/lib";
import { bench, bokeh, foamMaterial, frameTo, mirrored, orbit, put, studio, turning } from "./kit";
import type { Moment } from "./contact-model";

const W = 2.2;
const H = 1.62;
const D = 1.72;
const APART = 1.36;
const LIFT = 0.66;

/** A rounded block whose texture runs at one scale over every face. */
function block(w: number, h: number, d: number, r: number, tile: number) {
  const g = new RoundedBoxGeometry(w, h, d, 5, r);
  const p = g.attributes.position as THREE.BufferAttribute;
  const uv = g.attributes.uv as THREE.BufferAttribute;
  for (const [k, face] of g.groups.entries())
    for (let i = face.start; i < face.start + face.count; i++) {
      const [x, y, z] = [p.getX(i), p.getY(i), p.getZ(i)];
      if (k < 2) uv.setXY(i, z / tile, y / tile);
      else if (k < 4) uv.setXY(i, x / tile, z / tile);
      else uv.setXY(i, x / tile, y / tile);
    }
  g.clearGroups();
  return g;
}

/** Foam that glows with its own temperature, read from a strip of values running from the top down. */
function warmFoam(colour: string) {
  const heat = new THREE.DataTexture(new Float32Array(24 * 4), 1, 24, THREE.RGBAFormat, THREE.FloatType);
  heat.magFilter = heat.minFilter = THREE.NearestFilter;
  heat.needsUpdate = true;
  const m = foamMaterial(colour, { depth: 0.7, warm: 0.05 });
  const foam = m.onBeforeCompile;
  const uniforms = { hMap: { value: heat }, hH: { value: H } };
  m.customProgramCacheKey = () => "studio-foam-warm";
  m.onBeforeCompile = (s, r) => {
    foam.call(m, s, r);
    Object.assign(s.uniforms, uniforms);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying float vHy;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvHy = position.y;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying float vHy; uniform sampler2D hMap; uniform float hH;")
      .replace(
        "#include <opaque_fragment>",
        `float hY = clamp(0.5 - vHy / hH, 0.0, 1.0) * 24.0 - 0.5;
float hA = clamp(floor(hY), 0.0, 23.0);
float hB = min(hA + 1.0, 23.0);
float hT = mix(texture2D(hMap, vec2(0.5, (hA + 0.5) / 24.0)).r, texture2D(hMap, vec2(0.5, (hB + 0.5) / 24.0)).r, clamp(hY - hA, 0.0, 1.0));
vec3 hC = mix(vec3(0.62, 0.05, 0.02), vec3(1.0, 0.42, 0.06), smoothstep(0.35, 0.95, hT));
outgoingLight = mix(outgoingLight, outgoingLight * vec3(1.0, 0.66, 0.42), smoothstep(0.0, 0.7, hT)) + hC * hT * hT * diffuseColor.rgb * 0.95;
#include <opaque_fragment>`,
      );
  };
  return { m, heat };
}

/** Capsules: pearl-white wax that clears to glowing amber, each by its own share. */
function capsules(count: number) {
  const g = new THREE.SphereGeometry(1, 18, 12);
  const melt = new THREE.InstancedBufferAttribute(new Float32Array(count), 1);
  g.setAttribute("melt", melt);
  const m = new THREE.MeshPhysicalMaterial({ color: "#ffffff", roughness: 0.5, clearcoat: 0.6, clearcoatRoughness: 0.25, envMapIntensity: 0.9 });
  m.onBeforeCompile = (s) => {
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute float melt; varying float vMelt;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvMelt = melt;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying float vMelt;")
      .replace("#include <color_fragment>", "#include <color_fragment>\ndiffuseColor.rgb = mix(vec3(0.97, 0.98, 1.0), vec3(0.72, 0.2, 0.015), vMelt);")
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = mix(0.55, 0.1, vMelt);")
      .replace("#include <emissivemap_fragment>", "#include <emissivemap_fragment>\ntotalEmissiveRadiance += vec3(0.16, 0.18, 0.22) * (1.0 - vMelt) + vec3(1.0, 0.34, 0.03) * vMelt * (0.35 + 0.9 * pow(clamp(dot(normalize(vNormal), normalize(vViewPosition)), 0.0, 1.0), 2.0));");
  };
  return { mesh: new THREE.InstancedMesh(g, m, count), melt };
}

/** One face of a pad: scatter points on it no closer than their own size allows. */
function scatter(random: () => number, want: number) {
  const out: { x: number; y: number; z: number; r: number }[] = [];
  const faces: [number, (u: number, v: number) => [number, number, number]][] = [
    [0.5, (u, v) => [(u - 0.5) * (W - 0.3), (v - 0.5) * (H - 0.24), D / 2]],
    [0.86, (u, v) => [W / 2, (v - 0.5) * (H - 0.24), (u - 0.5) * (D - 0.3)]],
    [1, (u, v) => [-W / 2, (v - 0.5) * (H - 0.24), (u - 0.5) * (D - 0.3)]],
  ];
  for (let tries = 0; tries < want * 30 && out.length < want; tries++) {
    const pick = random();
    const [x, y, z] = faces.find(([p]) => pick < p)![1](random(), random());
    const r = 0.034 + random() ** 2 * 0.05;
    if (out.every((o) => Math.hypot(o.x - x, o.y - y, o.z - z) > (o.r + r) * 1.18)) out.push({ x, y, z, r });
  }
  return out;
}

export type Labels = Record<"wax" | "plain", { x: number; y: number }>;

export function foamScene(canvas: HTMLCanvasElement, small: boolean, onUse: () => void, poke: () => void) {
  const s = studio(canvas, { small, key: "#ffe9cf", rim: "#7fb4ff", exposure: 1.24, fov: 25 });
  const { scene, camera, renderer } = s;
  const random = rng(31);
  scene.add(bench(8, { colour: "#0f1119", rough: 0.4, solid: 0.9 }));
  const lights = bokeh(small ? 14 : 26, ["#ffb45c", "#5cc8ff", "#ffd9a0"], { seed: 9, wide: 22, high: 7, z: -9, size: 1.1, alpha: 0.32 });
  scene.add(lights);

  const shape = block(W, H, D, 0.13, 0.92);
  const pads = (["wax", "plain"] as const).map((name, i) => {
    const group = new THREE.Group();
    group.position.x = i ? APART : -APART;
    const foam = warmFoam(name === "wax" ? "#efe6d2" : "#d3dae6");
    const body = new THREE.Mesh(shape, foam.m);
    body.position.y = H / 2 + 0.02;
    body.castShadow = body.receiveShadow = true;
    group.add(body);

    // The probe: a soft pad the size of a palm under a metal block on a rod.
    const probe = new THREE.Group();
    const skin = new THREE.MeshPhysicalMaterial({ color: "#c9745a", roughness: 0.55, sheen: 0.5, sheenColor: new THREE.Color("#ffb59a"), envMapIntensity: 0.6 });
    const metal = new THREE.MeshPhysicalMaterial({ color: "#aeb6c6", metalness: 0.62, roughness: 0.36, clearcoat: 0.5, envMapIntensity: 1.5 });
    const dark = new THREE.MeshStandardMaterial({ color: "#39404f", metalness: 0.5, roughness: 0.42 });
    const palm = new THREE.Mesh(new RoundedBoxGeometry(W - 0.34, 0.2, D - 0.3, 5, 0.09), skin);
    palm.position.y = 0.1;
    const plate = new THREE.Mesh(new RoundedBoxGeometry(W - 0.5, 0.16, D - 0.46, 4, 0.04), metal);
    plate.position.y = 0.27;
    const collar = new THREE.Mesh(new THREE.CylinderGeometry(0.2, 0.26, 0.2, 40), dark);
    collar.position.y = 0.45;
    const rod = new THREE.Mesh(new THREE.CylinderGeometry(0.085, 0.085, 3.4, 32), metal);
    rod.position.y = 2.2;
    probe.add(palm, plate, collar, rod);
    probe.traverse((x) => {
      x.castShadow = true;
    });
    group.add(probe);
    scene.add(group);

    const spots = name === "wax" ? scatter(random, small ? 210 : 340) : [];
    const wax = spots.length ? capsules(spots.length) : undefined;
    if (wax) {
      spots.forEach((c, k) => put(wax.mesh, k, c.x, c.y + H / 2 + 0.02, c.z, c.r));
      wax.mesh.castShadow = false;
      wax.mesh.receiveShadow = true;
      group.add(wax.mesh);
    }
    return { name, group, foam, probe, skin, wax, spots, seeds: spots.map(() => random() - 0.5) };
  });
  scene.add(mirrored(...pads.map((p) => p.group.children[0]!).map((b, i) => {
    const twin = b.clone();
    twin.position.x = i ? APART : -APART;
    return twin;
  })));

  /* Heat on its way in: sparks that sink from the probe into the pad's face, faster while more heat flows. */
  const SPARKS = small ? 26 : 44;
  const sparks = pads.map((p, side) => {
    const list = Array.from({ length: SPARKS }, () => ({ x: (random() - 0.5) * (W - 0.5), v: random(), sway: random() * 6.28, r: 0.012 + random() * 0.012 }));
    const mesh = new THREE.InstancedMesh(new THREE.SphereGeometry(1, 10, 8), new THREE.MeshBasicMaterial({ color: new THREE.Color("#ff8a2b").multiplyScalar(1.7), toneMapped: true }), SPARKS);
    mesh.frustumCulled = false;
    mesh.position.x = side ? APART : -APART;
    scene.add(mesh);
    return { list, mesh, p };
  });

  let distance = 12;
  let Wpx = 1;
  let Hpx = 1;
  let drop = [0, 0];
  const focus = new THREE.Vector3(0, 1.32, 0);
  const drag = turning(canvas, { az: -0.36, el: 0.2, low: 0.04, high: 0.8, reach: 1.1, onUse }, poke);
  const hot = new THREE.Color("#ff5a2c");
  const cool = new THREE.Color("#7a4a44");
  const v = new THREE.Vector3();

  return {
    studio: s,
    size(w: number, h: number, ratio: number) {
      Wpx = w;
      Hpx = h;
      const wide = w >= 1000;
      frameTo(s, w, h, Math.min(ratio, small ? 1.75 : 2), wide ? [0.032, -0.045] : [0, 0.02]);
      distance = wide ? 17.6 / clamp(w / h / 1.62, 0.72, 1.05) : 14.6 / clamp(w / h, 0.7, 1.4);
      lights.userData.scale.value = h * Math.min(ratio, 2) * 2.2;
    },
    /** Draws one moment for each foam. `flow` is each probe's heat flux as a share of the most it reaches. */
    draw(dt: number, now: Record<"wax" | "plain", Moment>, flow: Record<"wax" | "plain", number>, motion: boolean) {
      pads.forEach((p, i) => {
        const m = now[p.name];
        const goal = m.touching ? 0 : 1;
        drop[i] = motion ? mix(drop[i]!, goal, 1 - Math.exp(-dt * 6)) : goal;
        p.probe.position.y = H + 0.02 - 0.03 + smooth(drop[i]!) * LIFT;
        const warm = clamp((m.probe - 27) / 23, 0, 1);
        p.skin.color.copy(cool).lerp(hot, warm);
        p.skin.emissive.copy(hot).multiplyScalar(0.42 * warm * warm);
        const data = p.foam.heat.image.data as unknown as Float32Array;
        m.foam.forEach((t, k) => (data[k * 4] = clamp((t - 27) / 23, 0, 1)));
        p.foam.heat.needsUpdate = true;
        if (p.wax) {
          p.spots.forEach((c, k) => {
            const depth = clamp(0.5 - c.y / H + p.seeds[k]! * 0.03, 0, 0.999) * m.molten.length;
            p.wax!.melt.setX(k, m.molten[Math.floor(depth)]!);
          });
          p.wax.melt.needsUpdate = true;
        }
      });
      for (const { list, mesh, p } of sparks) {
        const f = now[p.name].touching ? clamp(flow[p.name], 0, 1) : 0;
        list.forEach((k, i) => {
          if (motion) k.v += dt * (0.16 + 0.5 * f);
          if (k.v > 1) k.v -= 1;
          const show = smooth(k.v / 0.1) * smooth((1 - k.v) / 0.6) * smooth(f / 0.12);
          put(mesh, i, k.x + Math.sin(k.sway + k.v * 7) * 0.03, H - 0.02 - k.v * H * 0.72, D / 2 + 0.055, Math.max(1e-4, k.r * show));
        });
        mesh.instanceMatrix.needsUpdate = true;
      }
      const moving = drag.step(motion ? dt : 1, motion ? 0.1 : 0);
      orbit(camera, drag.az, drag.el, distance, focus);
      renderer.render(scene, camera);
      return moving || pads.some((_, i) => Math.abs(drop[i]! - (now[pads[i]!.name].touching ? 0 : 1)) > 0.002);
    },
    labels(): Labels {
      const at = (x: number) => {
        v.set(x, 0.02, D / 2 + 0.12).project(camera);
        return { x: ((v.x + 1) / 2) * Wpx, y: ((1 - v.y) / 2) * Hpx };
      };
      return { wax: at(-APART), plain: at(APART) };
    },
  };
}
