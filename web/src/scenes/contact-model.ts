/**
 * Repeated contact between a warm probe and two foams, one with wax capsules and one without. This is the research
 * calculation in docs/delivery/BD-554 (slab.py, cycles.py and foam_contact.py), written again in TypeScript so that the
 * page can answer for other rest and freezing times. contact-model.test.ts holds it to the archived run.
 *
 * Heat moves in one dimension through a stack of cells, stepped by backward Euler in energy. The wax melts and freezes
 * at fixed temperatures and approaches each new state with its own time constant. All of it is an estimate: no
 * instrument has measured these contacts.
 */

export interface Foam {
  rho: number;
  k: number;
  cp: number;
  /** J/g released or taken up by the wax, and the temperatures (K) it does so at. */
  latent: number;
  melts: number;
  freezes: number;
}
/** PW05 and P05 as published by Sobolciak et al., with the contact protocol the study assumed. */
export const FOAMS: Record<"wax" | "plain", Foam> = {
  wax: { rho: 80, k: 0.054, cp: 1720, latent: 25.1, melts: 316.05, freezes: 310.25 },
  plain: { rho: 128, k: 0.073, cp: 1240, latent: 0, melts: 0, freezes: 0 },
};
export const PROTOCOL = {
  hot: 323.15,
  room: 300.15,
  thick: 0.01,
  cells: 24,
  contact: 300,
  step: 1,
  restStep: 2,
  melt: 30,
  probe: { thick: 0.002, cells: 12, k: 0.4, rho: 1000, cp: 3500 },
  /** m²·K/W between the probe and the foam, and from each foam face to the room at rest. */
  touch: 0.005,
  air: 0.1,
};

export interface Moment {
  /** Seconds since the first contact began. */
  time: number;
  use: number;
  touching: boolean;
  /** Heat taken from the probe so far in this contact, J/m². */
  heat: number;
  /** °C of the probe's face, and of the foam at each cell from the face down. */
  probe: number;
  foam: number[];
  /** Share of the wax that is liquid at each cell. */
  molten: number[];
}
export interface Session {
  /** Heat taken from the probe over each contact, J/m². */
  uses: number[];
  moments: Moment[];
}

interface Stack {
  n: number;
  /** Cells before this index belong to the probe. */
  from: number;
  mass: Float64Array;
  cp: Float64Array;
  start: Float64Array;
  /** Conductance at each face, W/(m²·K). */
  g: Float64Array;
  energy: Float64Array;
  t: Float64Array;
  q: Float64Array;
}

function stack(foam: Foam, probe: boolean): Stack {
  const p = PROTOCOL.probe;
  const from = probe ? p.cells : 0;
  const n = from + PROTOCOL.cells;
  const s: Stack = {
    n,
    from,
    mass: new Float64Array(n),
    cp: new Float64Array(n),
    start: new Float64Array(n),
    g: new Float64Array(n + 1),
    energy: new Float64Array(n),
    t: new Float64Array(n),
    q: new Float64Array(n),
  };
  const half = (thick: number, cells: number, k: number) => thick / cells / (2 * k);
  const inner = half(PROTOCOL.thick, PROTOCOL.cells, foam.k);
  const outer = half(p.thick, p.cells, p.k);
  for (let i = 0; i < n; i++) {
    const inProbe = i < from;
    s.mass[i] = (inProbe ? (p.rho * p.thick) / p.cells : (foam.rho * PROTOCOL.thick) / PROTOCOL.cells) * 1000;
    s.cp[i] = (inProbe ? p.cp : foam.cp) / 1000;
    s.t[i] = s.start[i] = inProbe ? PROTOCOL.hot : PROTOCOL.room;
    s.g[i] = 1 / (2 * (inProbe ? outer : inner));
  }
  // The probe's back is insulated; its face meets the foam through the contact resistance. At rest both faces meet air.
  s.g[0] = probe ? 0 : 1 / (PROTOCOL.air + inner);
  if (probe) s.g[from] = 1 / (outer + PROTOCOL.touch + inner);
  s.g[n] = probe ? 0 : 1 / (inner + PROTOCOL.air);
  return s;
}

/** One implicit step; false when the nonlinear solve did not settle and the step must be halved. */
function step(s: Stack, foam: Foam, dt: number, front: number, rear: number, freeze: number): boolean {
  const { n, from, mass, cp, start, g } = s;
  const energy = s.energy.slice();
  const q = new Float64Array(n);
  const slope = new Float64Array(n);
  const t = new Float64Array(n);
  const residual = new Float64Array(n);
  const diag = new Float64Array(n);
  const upper = new Float64Array(n);
  const flux = new Float64Array(n + 1);
  const keepMelt = Math.exp(-dt / PROTOCOL.melt);
  const keepFreeze = Math.exp(-dt / freeze);
  /** The wax's state after the step if only this branch acted. It jumps at one temperature, so there all energy is latent. */
  const branch = (h: number, i: number, kept: number, at: number): [q: number, slope: number] => {
    const carried = kept * s.q[i]!;
    const span = (1 - kept) * foam.latent;
    const u = h - carried - cp[i]! * (at - start[i]!);
    return u <= 0 ? [carried, 0] : u >= span ? [carried + span, 0] : [carried + u, 1];
  };
  const slack = (i: number) => (1 - slope[i]!) / (mass[i]! * cp[i]!);
  let anchor: Float64Array | undefined;
  let best = 0;
  for (let iteration = 0; iteration < 40; iteration++) {
    let error = 0;
    let most = 0;
    for (let i = 0; i < n; i++) {
      const h = energy[i]! / mass[i]!;
      slope[i] = q[i] = 0;
      if (foam.latent && i >= from) {
        const prior = s.q[i]!;
        const melting = branch(h, i, keepMelt, foam.melts);
        const freezing = branch(h, i, keepFreeze, foam.freezes);
        const next: [number, number] = prior < melting[0] ? melting : prior > freezing[0] ? freezing : [prior, 0];
        q[i] = Math.min(foam.latent, Math.max(0, next[0]));
        slope[i] = next[1];
      }
      t[i] = start[i]! + (h - q[i]!) / cp[i]!;
      most = Math.max(most, Math.abs(energy[i]!));
    }
    flux[0] = (front - t[0]!) * g[0]!;
    for (let i = 1; i < n; i++) flux[i] = (t[i - 1]! - t[i]!) * g[i]!;
    flux[n] = (t[n - 1]! - rear) * g[n]!;
    for (let i = 0; i < n; i++) {
      residual[i] = energy[i]! - s.energy[i]! + dt * (flux[i + 1]! - flux[i]!);
      error = Math.max(error, Math.abs(residual[i]!));
    }
    if (error === 0 || (iteration && error <= 1e-8 + 1e-11 * most)) {
      s.energy = energy;
      s.t = t;
      s.q = q;
      return true;
    }
    // A full correction can jump from one plateau to the other and back forever, so an uphill one is halved.
    if (iteration >= 4) {
      if (anchor && error >= best) {
        for (let i = 0; i < n; i++) energy[i] = anchor[i]! + 0.5 * (energy[i]! - anchor[i]!);
        continue;
      }
      anchor = energy.slice();
      best = error;
    }
    for (let i = 0; i < n; i++) {
      diag[i] = 1 + dt * (g[i]! + g[i + 1]!) * slack(i);
      upper[i] = i < n - 1 ? -dt * g[i + 1]! * slack(i + 1) : 0;
      if (!i) continue;
      const w = (-dt * g[i]! * slack(i - 1)) / diag[i - 1]!;
      diag[i] = diag[i]! - w * upper[i - 1]!;
      residual[i] = residual[i]! - w * residual[i - 1]!;
    }
    for (let i = n - 1; i >= 0; i--) {
      residual[i] = (residual[i]! - (i < n - 1 ? upper[i]! * residual[i + 1]! : 0)) / diag[i]!;
      energy[i] = energy[i]! - residual[i]!;
    }
  }
  return false;
}

function advance(s: Stack, foam: Foam, dt: number, front: number, rear: number, freeze: number, depth = 0) {
  if (step(s, foam, dt, front, rear, freeze)) return;
  if (depth > 14) throw Error("The contact step did not settle");
  advance(s, foam, dt / 2, front, rear, freeze, depth + 1);
  advance(s, foam, dt / 2, front, rear, freeze, depth + 1);
}

/** Contact, rest and contact again. `every` is how many seconds apart the recorded moments are. */
export function contacts(foam: Foam, o: { rest: number; freeze: number; uses?: number; every?: number }): Session {
  const { hot, room, contact, cells, probe } = PROTOCOL;
  const uses: number[] = [];
  const moments: Moment[] = [];
  const every = o.every ?? 0;
  let clock = 0;
  const note = (s: Stack, use: number, touching: boolean, heat: number) => {
    const inside = [...s.t.subarray(s.from)];
    // The probe's face is half a cell beyond its last centre.
    let face = hot;
    if (touching) {
      const flow = (s.t[s.from - 1]! - inside[0]!) * s.g[s.from]!;
      face = s.t[s.from - 1]! - (flow * probe.thick) / probe.cells / (2 * probe.k);
    }
    moments.push({
      time: clock,
      use,
      touching,
      heat,
      probe: face - 273.15,
      foam: inside.map((v) => v - 273.15),
      molten: foam.latent ? [...s.q.subarray(s.from)].map((v) => v / foam.latent) : inside.map(() => 0),
    });
  };
  let kept: Stack | undefined;
  /** The same foam in its next stage: its heat, temperatures and melted wax go with it. */
  const carry = (to: Stack) => {
    if (kept) for (const k of ["energy", "t", "q"] as const) to[k].set(kept[k].subarray(kept.from, kept.from + cells), to.from);
    kept = to;
    return to;
  };
  for (let use = 0; use < (o.uses ?? 3); use++) {
    const pressed = carry(stack(foam, true));
    // The probe loses heat only through its face.
    const lost = () => -pressed.energy.subarray(0, pressed.from).reduce((a, b) => a + b, 0);
    if (every) note(pressed, use, true, 0);
    for (let i = 1; i * PROTOCOL.step <= contact; i++) {
      advance(pressed, foam, PROTOCOL.step, hot, room, o.freeze);
      clock += PROTOCOL.step;
      if (every && clock % every === 0) note(pressed, use, true, lost());
    }
    uses.push(lost());
    const resting = carry(stack(foam, false));
    const steps = Math.max(1, Math.ceil(o.rest / PROTOCOL.restStep));
    for (let i = 1; i <= steps; i++) {
      advance(resting, foam, o.rest / steps, room, room, o.freeze);
      clock += o.rest / steps;
      if (every && Math.round(clock) % every === 0) note(resting, use, false, uses[use]!);
    }
  }
  return { uses, moments };
}

/** Heat into the waxed foam less heat into the plain one, for each contact, in kJ/m². */
export function lead(o: { rest: number; freeze: number; uses?: number }) {
  const wax = contacts(FOAMS.wax, o).uses;
  const plain = contacts(FOAMS.plain, o).uses;
  return wax.map((v, i) => (v - plain[i]!) / 1000);
}
