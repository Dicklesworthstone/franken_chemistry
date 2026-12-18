/**
 * A flat skeletal drawing of the molecular graph that FrankenChemistry's SMILES reader returns. The atoms, the Kekulé
 * bond orders, the charges, the isotope labels and the tri-state of every stereo element are the engine's. Only the
 * coordinates are made here, for display: a stress layout with regular ring polygons, run when the page is built.
 * They are a drawing, not a conformer, and a stereo element is shown by its state, never by a wedge.
 */
import { escape } from "./html";
import { colourOf } from "./figures/shared";

export interface Graph {
  atoms: { el: string; h: number; q: number; iso: number | null; ring: boolean }[];
  bonds: { a: number; b: number; o: number; aromatic: boolean; ring: boolean }[];
  stereo: { kind: string; atoms: number[]; state: "specified" | "unspecified" }[];
}
export type Point = [number, number];

// Only for resolving ties in the drawing, well below the SVG's 0.1 px precision.
const layoutTolerance = 1e-12;

/** The ideal distance between two atoms `d` bonds apart on a 120° zigzag with unit bonds. */
const zig = (d: number) => (d % 2 ? Math.hypot((d * Math.sqrt(3)) / 2, 0.5) : (d * Math.sqrt(3)) / 2);
/** The distance between ring members `k` places apart on a regular `n`-gon with unit sides. */
const chord = (k: number, n: number) => Math.sin((Math.PI * k) / n) / Math.sin(Math.PI / n);

function neighbours(g: Graph) {
  const adj: number[][] = g.atoms.map(() => []);
  for (const b of g.bonds) {
    adj[b.a]!.push(b.b);
    adj[b.b]!.push(b.a);
  }
  return adj;
}

/** Breadth-first distances from every atom, Infinity across disconnected fragments. */
function hops(adj: number[][]) {
  return adj.map((_, s) => {
    const d = adj.map(() => Infinity);
    d[s] = 0;
    const queue = [s];
    for (let i = 0; i < queue.length; i++) {
      const v = queue[i]!;
      for (const w of adj[v]!) if (d[w] === Infinity) (d[w] = d[v]! + 1), queue.push(w);
    }
    return d;
  });
}

/** The shortest cycle through each ring bond, as an ordered atom list, each cycle once. */
export function rings(g: Graph, adj = neighbours(g)) {
  const seen = new Set<string>();
  const out: number[][] = [];
  for (const b of g.bonds) {
    if (!b.ring) continue;
    const prev = new Map<number, number>([[b.a, -1]]);
    const queue = [b.a];
    for (let i = 0; i < queue.length && !prev.has(b.b); i++) {
      const v = queue[i]!;
      for (const w of adj[v]!) {
        if (prev.has(w) || (v === b.a && w === b.b) || !g.atoms[w]!.ring) continue;
        prev.set(w, v);
        queue.push(w);
      }
    }
    if (!prev.has(b.b)) continue;
    const cycle: number[] = [];
    for (let v = b.b; v !== -1; v = prev.get(v)!) cycle.push(v);
    const key = [...cycle].sort((x, y) => x - y).join(",");
    if (!seen.has(key)) seen.add(key), out.push(cycle);
  }
  return out;
}

/** A small deterministic generator, so that a build draws the same picture every time. */
function lcg(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
}

/** Classical multidimensional scaling of the target distances: a good global start for the stress iterations. */
function mds(t: number[][]): Point[] {
  const n = t.length;
  const sq = t.map((r) => r.map((v) => v * v));
  const row = sq.map((r) => r.reduce((a, v) => a + v, 0) / n);
  const all = row.reduce((a, v) => a + v, 0) / n;
  const b = sq.map((r, i) => r.map((v, j) => -0.5 * (v - row[i]! - row[j]! + all)));
  const vecs: number[][] = [];
  const vals: number[] = [];
  const rand = lcg(7);
  for (let k = 0; k < 2; k++) {
    let v = Array.from({ length: n }, () => rand() - 0.5);
    let lambda = 0;
    for (let it = 0; it < 200; it++) {
      const w = b.map((r) => r.reduce((a, x, j) => a + x * v[j]!, 0));
      for (let p = 0; p < k; p++) {
        const dot = w.reduce((a, x, j) => a + x * vecs[p]![j]!, 0);
        for (let j = 0; j < n; j++) w[j] = w[j]! - dot * vecs[p]![j]!;
      }
      const norm = Math.hypot(...w) || 1;
      lambda = norm;
      v = w.map((x) => x / norm);
    }
    vecs.push(v);
    vals.push(lambda);
  }
  return Array.from({ length: n }, (_, i) => [vecs[0]![i]! * Math.sqrt(vals[0]!), vecs[1]![i]! * Math.sqrt(vals[1]!)] as Point);
}

/** Weighted stress of a layout against its targets. */
function stress(x: Point[], t: number[][], w: number[][]) {
  let s = 0;
  for (let i = 0; i < x.length; i++)
    for (let j = i + 1; j < x.length; j++) {
      const d = Math.hypot(x[i]![0] - x[j]![0], x[i]![1] - x[j]![1]);
      s += w[i]![j]! * (d - t[i]![j]!) ** 2;
    }
  return s;
}

/** Stress majorization, one atom at a time. */
function relax(x: Point[], t: number[][], w: number[][], sweeps: number) {
  const n = x.length;
  for (let it = 0; it < sweeps; it++)
    for (let i = 0; i < n; i++) {
      let sx = 0;
      let sy = 0;
      let sw = 0;
      for (let j = 0; j < n; j++) {
        if (i === j) continue;
        const dx = x[i]![0] - x[j]![0];
        const dy = x[i]![1] - x[j]![1];
        const d = Math.hypot(dx, dy) || 1e-9;
        const wij = w[i]![j]!;
        sx += wij * (x[j]![0] + (t[i]![j]! * dx) / d);
        sy += wij * (x[j]![1] + (t[i]![j]! * dy) / d);
        sw += wij;
      }
      x[i] = [sx / sw, sy / sw];
    }
  return x;
}

/** Non-bonded atom pairs drawn closer than `limit` bond lengths. */
export function clashes(x: Point[], adj: number[][], limit = 0.62) {
  let n = 0;
  for (let i = 0; i < x.length; i++)
    for (let j = i + 1; j < x.length; j++)
      if (!adj[i]!.includes(j) && Math.hypot(x[i]![0] - x[j]![0], x[i]![1] - x[j]![1]) < limit) n++;
  return n;
}

/** Lay out one connected fragment, given as atom indices; returns coordinates in that order. */
function fragment(atoms: number[], adj: number[][], d: number[][], cycles: number[][], linear: (a: number) => boolean): Point[] {
  const n = atoms.length;
  if (n === 1) return [[0, 0]];
  const at = new Map(atoms.map((a, i) => [a, i]));
  const t = atoms.map((a) => atoms.map((b) => zig(d[a]![b]!)));
  // Bond angles (atoms two bonds apart) weigh three times their share, so chains keep their zigzag.
  const w = atoms.map((a) => atoms.map((b) => (a === b ? 0 : (d[a]![b] === 2 ? 3 : 1) / d[a]![b]! ** 2)));
  for (const c of cycles) {
    if (!at.has(c[0]!)) continue;
    const m = c.length;
    for (let p = 0; p < m; p++)
      for (let q = p + 1; q < m; q++) {
        const i = at.get(c[p]!)!;
        const j = at.get(c[q]!)!;
        const k = Math.min(q - p, m - (q - p));
        t[i]![j] = t[j]![i] = chord(k, m);
        w[i]![j] = w[j]![i] = 4 / chord(k, m) ** 2;
      }
  }
  // An atom with two double bonds, or with a triple bond, holds its two neighbours in a straight line.
  for (const a of atoms) {
    if (!linear(a) || adj[a]!.length !== 2) continue;
    const [i, j] = adj[a]!.map((b) => at.get(b)!) as [number, number];
    t[i]![j] = t[j]![i] = 2;
    w[i]![j] = w[j]![i] = 1;
  }
  const local = atoms.map((a) => adj[a]!.map((b) => at.get(b)!));
  let best: Point[] = [];
  let score = Infinity;
  const starts: Point[][] = [mds(t)];
  for (let s = 1; s <= 8; s++) {
    const rand = lcg(s * 97);
    starts.push(atoms.map(() => [rand() * n, rand() * n] as Point));
  }
  for (const start of starts) {
    const x = relax(start, t, w, 300);
    const value = stress(x, t, w) + 50 * clashes(x, local);
    // Reflected drawings can differ by just a few rounding bits across math
    // libraries. Keep the earlier start on a tie: swapping it can flip OH to HO.
    if (value < score - layoutTolerance * Math.max(1, value)) {
      score = value;
      best = x;
    }
  }
  return best;
}

/** Turn a point set so its longest extent runs left to right, centred on the origin. */
function level(x: Point[]): Point[] {
  const n = x.length;
  const cx = x.reduce((a, p) => a + p[0], 0) / n;
  const cy = x.reduce((a, p) => a + p[1], 0) / n;
  let sxx = 0;
  let sxy = 0;
  let syy = 0;
  for (const [px, py] of x) {
    sxx += (px - cx) ** 2;
    sxy += (px - cx) * (py - cy);
    syy += (py - cy) ** 2;
  }
  // A symmetric fragment (e.g. urea) has no preferred principal axis. Orient
  // its first off-centre atom to the left instead of amplifying roundoff.
  const tolerance = layoutTolerance * (sxx + syy);
  let angle: number;
  if (Math.hypot(sxx - syy, 2 * sxy) <= tolerance) {
    const first = x.find(([px, py]) => (px - cx) ** 2 + (py - cy) ** 2 > tolerance);
    angle = first ? Math.atan2(cy - first[1], cx - first[0]) : 0;
  } else {
    // Resolve the signed-zero discontinuity at the vertical axis consistently.
    angle = 0.5 * Math.atan2(Math.abs(2 * sxy) <= tolerance ? 0 : 2 * sxy, sxx - syy);
  }
  const c = Math.cos(-angle);
  const s = Math.sin(-angle);
  return x.map(([px, py]) => [(px - cx) * c - (py - cy) * s, (px - cx) * s + (py - cy) * c] as Point);
}

/** An atom whose bonds run straight through it: two double bonds, as in N=C=O, or a triple bond. */
const straight = (g: Graph, i: number) => {
  const orders = g.bonds.filter((b) => b.a === i || b.b === i).map((b) => b.o);
  return orders.includes(3) || orders.filter((o) => o === 2).length === 2;
};

/** Coordinates for every atom, in bond-length units, fragments side by side. */
export function layout(g: Graph): Point[] {
  const adj = neighbours(g);
  const d = hops(adj);
  const cycles = rings(g, adj);
  const out: Point[] = g.atoms.map(() => [0, 0]);
  const done = new Set<number>();
  let offset = 0;
  for (let a = 0; a < g.atoms.length; a++) {
    if (done.has(a)) continue;
    const members = d[a]!.flatMap((v, i) => (v < Infinity ? [i] : []));
    for (const m of members) done.add(m);
    const x = level(fragment(members, adj, d, cycles, (i) => straight(g, i)));
    const minX = Math.min(...x.map((p) => p[0]));
    const maxX = Math.max(...x.map((p) => p[0]));
    members.forEach((m, i) => (out[m] = [x[i]![0] - minX + offset, x[i]![1]]));
    offset += maxX - minX + 1.6;
  }
  return out;
}

const HFIRST = new Set(["O", "S", "Se", "Te", "F", "Cl", "Br", "I"]);
const SUB = "₀₁₂₃₄₅₆₇₈₉";
const SUP = "⁰¹²³⁴⁵⁶⁷⁸⁹";
const digits = (n: number, set: string) => [...String(n)].map((c) => set[Number(c)]).join("");

/** Whether an atom gets a written label in a skeletal drawing. */
const labelled = (g: Graph, adj: number[][], i: number) => {
  const a = g.atoms[i]!;
  return a.el !== "C" || a.q !== 0 || a.iso !== null || adj[i]!.length === 0 || (adj[i]!.length === 2 && straight(g, i));
};

/** The skeletal drawing as inline SVG, `px` pixels per bond. */
export function depict(g: Graph, o: { px?: number; label?: string } = {}) {
  const px = o.px ?? 26;
  const adj = neighbours(g);
  const x = layout(g).map(([a, b]) => [a * px, -b * px] as Point);
  const cycles = rings(g, adj);
  const shows = g.atoms.map((_, i) => labelled(g, adj, i));
  // Rotating a point onto an axis can leave a tiny residual of either sign.
  const f = (v: number) => v.toFixed(1).replace(/^-0\.0$/, "0.0");
  const parts: string[] = [];
  const line = (a: Point, b: Point, cls = "") => parts.push(`<line${cls ? ` class="${cls}"` : ""} x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}"/>`);
  const toward = (a: Point, b: Point, by: number): Point => {
    const len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    return [a[0] + ((b[0] - a[0]) * by) / len, a[1] + ((b[1] - a[1]) * by) / len];
  };
  const clear = px * 0.36;
  for (const b of g.bonds) {
    let p = x[b.a]!;
    let q = x[b.b]!;
    if (shows[b.a]) p = toward(p, q, clear);
    if (shows[b.b]) q = toward(q, p, clear);
    const len = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1;
    const nx = -(q[1] - p[1]) / len;
    const ny = (q[0] - p[0]) / len;
    const shift = (s: number, trim: number): [Point, Point] => {
      const a = toward(p, q, trim);
      const c = toward(q, p, trim);
      return [[a[0] + nx * s, a[1] + ny * s], [c[0] + nx * s, c[1] + ny * s]];
    };
    if (b.o === 1) line(p, q);
    else if (b.o === 3) {
      line(p, q);
      line(...shift(px * 0.15, 0));
      line(...shift(-px * 0.15, 0));
    } else {
      // A double bond: in a ring, a shorter second line inside it; at a chain end, two lines either side.
      const ring = b.ring ? cycles.find((c) => c.includes(b.a) && c.includes(b.b)) : undefined;
      if (ring) {
        const cx = ring.reduce((s, i) => s + x[i]![0], 0) / ring.length;
        const cy = ring.reduce((s, i) => s + x[i]![1], 0) / ring.length;
        const mx = (p[0] + q[0]) / 2;
        const my = (p[1] + q[1]) / 2;
        const side = (cx - mx) * nx + (cy - my) * ny > 0 ? 1 : -1;
        line(p, q);
        line(...shift(side * px * 0.2, px * 0.16));
      } else if (adj[b.a]!.length === 1 || adj[b.b]!.length === 1 || straight(g, b.a) || straight(g, b.b)) {
        line(...shift(px * 0.09, 0));
        line(...shift(-px * 0.09, 0));
      } else {
        let lean = 0;
        for (const end of [b.a, b.b])
          for (const n of adj[end]!) if (n !== b.a && n !== b.b) lean += (x[n]![0] - x[end]![0]) * nx + (x[n]![1] - x[end]![1]) * ny;
        line(p, q);
        line(...shift((lean >= 0 ? 1 : -1) * px * 0.2, px * 0.12));
      }
    }
  }
  const marks: string[] = [];
  for (const s of g.stereo) {
    const cls = s.state === "specified" ? "st-on" : "st-off";
    if (s.kind === "tetrahedral") {
      const [cx, cy] = x[s.atoms[0]!]!;
      marks.push(`<circle class="${cls}" cx="${f(cx)}" cy="${f(cy)}" r="${f(px * 0.42)}"/>`);
    } else if (s.atoms.length === 2) {
      const [a, b] = [x[s.atoms[0]!]!, x[s.atoms[1]!]!];
      marks.push(`<ellipse class="${cls}" cx="${f((a[0] + b[0]) / 2)}" cy="${f((a[1] + b[1]) / 2)}" rx="${f(px * 0.75)}" ry="${f(px * 0.38)}" transform="rotate(${f((Math.atan2(b[1] - a[1], b[0] - a[0]) * 180) / Math.PI)} ${f((a[0] + b[0]) / 2)} ${f((a[1] + b[1]) / 2)})"/>`);
    }
  }
  const labels: string[] = [];
  const size = px * 0.62;
  g.atoms.forEach((a, i) => {
    if (!shows[i]) return;
    const [cx, cy] = x[i]!;
    const iso = a.iso === null ? "" : digits(a.iso, SUP);
    const hs = a.h ? "H" + (a.h > 1 ? digits(a.h, SUB) : "") : "";
    const charge = a.q ? (Math.abs(a.q) > 1 ? digits(Math.abs(a.q), SUP) : "") + (a.q > 0 ? "⁺" : "⁻") : "";
    // Hydrogens go on the side away from the bonds, as a chemist writes HO– or –OH.
    const pull = adj[i]!.reduce((s, n) => s + (x[n]![0] - cx), 0);
    // A lone atom follows the usual order: H2O, HCl and H2S, but NH3 and CH4.
    const left = adj[i]!.length ? pull > 0.01 : HFIRST.has(a.el);
    const text = left ? hs + iso + a.el + charge : iso + a.el + hs + charge;
    // Keep the element itself over the atom: shift the label by the width of what comes before it.
    const w = size * 0.6;
    const before = left ? [...(hs + iso)].length : [...iso].length;
    const after = [...text].length - before - [...a.el].length;
    const dx = ((after - before) * w) / 2;
    labels.push(`<text x="${f(cx + dx)}" y="${f(cy + size * 0.36)}" fill="${colourOf(a.el)}">${escape(text)}</text>`);
  });
  const xs = x.map((p) => p[0]);
  const ys = x.map((p) => p[1]);
  const pad = px * 0.9;
  const vx = Math.min(...xs) - pad;
  const vy = Math.min(...ys) - pad;
  const vw = Math.max(...xs) - Math.min(...xs) + 2 * pad;
  const vh = Math.max(...ys) - Math.min(...ys) + 2 * pad;
  const label = o.label ? ` role="img" aria-label="${escape(o.label)}"` : ' aria-hidden="true"';
  return `<svg class="skel" viewBox="${f(vx)} ${f(vy)} ${f(vw)} ${f(vh)}" width="${f(vw)}" height="${f(vh)}" font-size="${f(size)}"${label}><g class="bonds">${parts.join("")}</g><g class="marks">${marks.join("")}</g><g class="labels">${labels.join("")}</g></svg>`;
}
