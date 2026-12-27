/** Inputs shared by the build (which runs them once for the page's first paint) and the figures (which run them live). */
import { escape } from "../html";
import { receiptHtml } from "./receipt";
import { species, type Detected } from "./console-kind";
import type { Engine, ScaleBound } from "./engine";
import { explanation, isMilligrams, type Explanation } from "./weigh-evidence";

/** An exact fraction such as "87151535349/2098471270", as a number for display. */
export const frac = (s: string) => {
  const [a, b = "1"] = s.split("/");
  return Number(a) / Number(b);
};

/** The exact value of a double, or of a string holding an integer, a decimal or a fraction "a/b", as [num, den]
 * with den > 0. A double is a binary fraction, so nothing is lost. */
export function exactOf(v: number | string): [bigint, bigint] {
  if (typeof v === "number") {
    if (!Number.isFinite(v)) throw Error(`Not a finite number: ${v}`);
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, v);
    const bits = view.getBigUint64(0);
    const e = Number((bits >> 52n) & 0x7ffn);
    const m = (bits & 0xfffffffffffffn) | (e ? 1n << 52n : 0n);
    const shift = (e || 1) - 1075;
    if (shift >= 0) return [(bits >> 63n ? -m : m) << BigInt(shift), 1n];
    let [num, twos] = [m, -shift];
    while (twos > 0 && num !== 0n && !(num & 1n)) [num, twos] = [num >> 1n, twos - 1];
    return [bits >> 63n ? -num : num, num === 0n ? 1n : 1n << BigInt(twos)];
  }
  const s = v.trim();
  const slash = s.indexOf("/");
  if (slash >= 0) {
    const num = BigInt(s.slice(0, slash).trim());
    const den = BigInt(s.slice(slash + 1).trim());
    if (den === 0n) throw Error(`Zero denominator: ${v}`);
    return den < 0n ? [-num, -den] : [num, den];
  }
  const m = /^([+-]?)(\d+)(?:\.(\d+))?(?:[eE]([+-]?\d+))?$/.exec(s);
  if (!m) throw Error(`Not a number: ${v}`);
  let num = BigInt(m[2]! + (m[3] ?? ""));
  let den = 10n ** BigInt((m[3] ?? "").length);
  const ex = Number(m[4] ?? 0);
  if (ex > 0) num *= 10n ** BigInt(ex);
  else if (ex < 0) den *= 10n ** BigInt(-ex);
  return [m[1] === "-" ? -num : num, den];
}

/** `v` rounded down (toward minus infinity) or up to `d` decimals in exact arithmetic, written out in full. */
export function roundedText(v: number | string, d: number, up: boolean, group = false) {
  const [n, q] = exactOf(v);
  const scaled = n * 10n ** BigInt(d);
  let k = scaled / q;
  if (scaled % q !== 0n && scaled < 0n) k -= 1n;
  if (up && k * q !== scaled) k += 1n;
  const digits = (k < 0n ? -k : k).toString().padStart(d + 1, "0");
  let whole = digits.slice(0, digits.length - d);
  if (group) whole = whole.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  return (k < 0n ? "-" : "") + whole + (d ? "." + digits.slice(digits.length - d) : "");
}

const trimZeros = (s: string) => (s.includes(".") ? s.replace(/\.?0+$/, "") : s);

/** An interval rounded outward to `d` decimals: the lower end down, the upper end up, in exact arithmetic, so the
 * printed range always encloses the exact one (FW-69.01). It prints one number only when both ends are that exact
 * number. Every interval the site shows goes through here; `display.test.ts` fails on ranges built any other way. */
export function outward(lo: number | string, hi: number | string, d: number, o: { group?: boolean; trim?: boolean } = {}) {
  let a = roundedText(lo, d, false, o.group);
  let b = roundedText(hi, d, true, o.group);
  if (o.trim) [a, b] = [trimZeros(a), trimZeros(b)];
  return a === b ? a : `${a}–${b}`;
}

/** The hero's foam: 100 g of a flexible-foam triol (OH 54–58), the water and index from the controls, one isocyanate. */
export const FOAM = {
  polyol: ["triol", "100", "54", "58"],
  iso: { tdi: ["48.0", "48.6"], mdi: ["31.0", "32.0"] } as Record<string, [string, string]>,
  water: 3.5,
  index: 105,
};
export const foamArgs = (water: number | null, index: number, iso: string) => [
  "--polyol",
  ...FOAM.polyol,
  ...(water === null ? [] : ["--water", String(water)]),
  "--nco",
  ...FOAM.iso[iso]!,
  "--index",
  String(index),
];

type Q = { lo: string; hi: string; unit?: string };
/** What the hero shows, read from one `pu` answer: masses, equivalents, what they make, and the four receipts. */
export function foamView(json: unknown, index: number) {
  const j = json as { quantities: Record<string, Q>; receipts: { operation: string; output: Q }[] };
  const q = j.quantities;
  const r = (k: string) => [frac(q[k]!.lo), frac(q[k]!.hi)] as [number, number];
  /** The engine's exact endpoints, which every display rounds from (FW-69.02). */
  const x = (k: string) => [q[k]!.lo, q[k]!.hi] as [string, string];
  const oh = r("hydroxyl_equivalents");
  const water = r("water_equivalents")[0];
  const nco = r("required_nco_equivalents");
  const active = r("total_active_h_equivalents");
  const waterX = q["water_equivalents"]!.lo;
  return {
    iso: r("required_isocyanate_mass"),
    /** Exact endpoints for display: the dose, the hydroxyl equivalents, and half the water equivalents. */
    exact: { iso: x("required_isocyanate_mass"), oh: x("hydroxyl_equivalents"), half: halve(waterX) },
    oh,
    water,
    nco,
    ew: r("nco_equivalent_weight"),
    // One mole of water takes two NCO groups and gives one urea link and one CO2.
    urea: water / 2,
    co2: water / 2,
    // Above index 100 some NCO is left over; below it, some active hydrogen goes unreacted.
    spare: ((active[0] + active[1]) / 2) * Math.abs(index / 100 - 1),
    share: water / (water + (oh[0] + oh[1]) / 2),
    receipts: j.receipts.map((x) => {
      // A trailing "; note" or "(note)" is shown under the formula.
      const m = x.operation.match(/^(.*?)(?:;\s*(.+)|\s+\(([a-z][^()=*/+]*)\))$/);
      const op = m ? m[1]! : x.operation;
      const note = m ? (m[2] ?? m[3] ?? "") : "";
      return { op, note, lo: frac(x.output.lo), hi: frac(x.output.hi), x: [x.output.lo, x.output.hi] as Iv, unit: x.output.unit ?? "" };
    }),
  };
}
export type FoamView = ReturnType<typeof foamView>;
/** A displayed value: an interval's two endpoints, or one value; a string is the engine's exact decimal or fraction. */
export type Iv = [number | string, number | string] | number | string;
/** A single value at this precision (rounded to nearest), or a range rounded outward (see `outward`). */
export const span = (v: Iv, d = 1) =>
  Array.isArray(v)
    ? outward(v[0], v[1], d, { group: true })
    : (typeof v === "string" ? frac(v) : v).toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });

/** Half of an exact value, exactly: one mole of water gives half a mole each of CO2 and urea links. */
export function halve(v: number | string) {
  const [n, q] = exactOf(v);
  return `${n}/${q * 2n}`;
}

/** The exact endpoints behind a displayed value, for `data-iv` (FW-69.02): "lo hi" for an interval, one value
 * otherwise. Strings pass through as the engine wrote them; `String` of a double round-trips it exactly. */
export const ivData = (v: Iv) => (Array.isArray(v) ? `${ivEnd(v[0])} ${ivEnd(v[1])}` : ivEnd(v));
/** One endpoint as exact text: the engine's string as written, or a double's exact value as a fraction. */
export function ivEnd(v: number | string) {
  if (typeof v === "string") return v;
  const [n, q] = exactOf(v);
  return q === 1n ? String(n) : `${n}/${q}`;
}
/** `outward(lo, hi, d, o)` as HTML that carries the exact endpoints it was rounded from (FW-69.02). */
export const ivRange = (lo: number | string, hi: number | string, d: number, o: { group?: boolean; trim?: boolean } = {}) =>
  `<span data-iv="${escape(ivData([lo, hi]))}" data-iv-d="${d}"${o.trim ? " data-iv-trim" : ""}>${outward(lo, hi, d, o)}</span>`;
/** `span(v, d)` as HTML that carries the exact endpoints it was rounded from. */
export const ivHtml = (v: Iv, d = 1) => `<span data-iv="${escape(ivData(v))}" data-iv-d="${d}">${span(v, d)}</span>`;
/** Write `span(v, d)` into `el` with its exact endpoints; `null` removes them, so a refusal leaves none behind. */
export function setIv(el: Element, v: Iv | null, d = 1) {
  if (v === null) {
    el.removeAttribute("data-iv");
    el.removeAttribute("data-iv-d");
    return;
  }
  el.textContent = span(v, d);
  el.setAttribute("data-iv", ivData(v));
  el.setAttribute("data-iv-d", String(d));
}

const cmp = (a: [bigint, bigint], b: [bigint, bigint]) => {
  const l = a[0] * b[1];
  const r = b[0] * a[1];
  return l < r ? -1 : l > r ? 1 : 0;
};
const sub = (a: [bigint, bigint], b: [bigint, bigint]): [bigint, bigint] => [a[0] * b[1] - b[0] * a[1], a[1] * b[1]];

/** Why the text of a `data-iv` element does not stand for its exact endpoints, or null when it does (FW-69.02).
 * Checked in exact arithmetic, independently of `outward`:
 * - an interval's shown range contains the exact one, and each shown end is within one unit in the last place of
 *   its exact end, so a stale or borrowed range fails even when it happens to be wider;
 * - a single value is within half a unit in the last place;
 * - the text shows exactly `d` decimals, or at most `d` when trailing zeros are trimmed. */
export function ivProblem(text: string, iv: string, d: number, trim = false): string | null {
  const t = text.replace(/[\u2060,\s]/g, "");
  const m = /^(-?\d+(?:\.\d+)?)(?:–(-?\d+(?:\.\d+)?))?$/.exec(t);
  if (!m) return `"${text}" is not a number or a range`;
  const shown = [m[1]!, m[2] ?? m[1]!];
  const places = (s: string) => (s.split(".")[1] ?? "").length;
  if (shown.some((s) => (trim ? places(s) > d : places(s) !== d))) return `"${text}" does not show ${trim ? "at most " : ""}${d} decimals`;
  const ends = iv.trim().split(/\s+/);
  let exact: [bigint, bigint][];
  try {
    exact = ends.map(exactOf);
  } catch (e) {
    return `endpoints "${iv}": ${(e as Error).message}`;
  }
  const [a, b] = shown.map(exactOf) as [[bigint, bigint], [bigint, bigint]];
  const ulp: [bigint, bigint] = [1n, 10n ** BigInt(d)];
  if (exact.length === 2) {
    const [lo, hi] = exact as [[bigint, bigint], [bigint, bigint]];
    if (cmp(a, lo) > 0) return `"${text}" starts above the exact lower end ${ends[0]}`;
    if (cmp(b, hi) < 0) return `"${text}" ends below the exact upper end ${ends[1]}`;
    if (cmp(sub(lo, a), ulp) >= 0 || cmp(sub(b, hi), ulp) >= 0) return `"${text}" is wider than rounding ${iv} outward`;
    return null;
  }
  if (exact.length !== 1 || m[2]) return `"${text}" against endpoints "${iv}"`;
  const off = sub(a, exact[0]!);
  const half: [bigint, bigint] = [1n, 2n * 10n ** BigInt(d)];
  return cmp(off[0] < 0n ? [-off[0], off[1]] : off, half) > 0 ? `"${text}" is not ${iv} rounded to ${d} decimals` : null;
}
/** A formula from a receipt, coloured: names, numbers and operators. Escapes its input. */
export const paintOp = (s: string) =>
  s.replace(/([A-Za-z_][A-Za-z0-9_]*)|(\d+(?:\.\d+)?)|([=*/+()-])|([&<>"])/g, (m, id, num, op, bad) =>
    id
      ? `<i class="t-id">${id}</i>`
      : num
        ? `<i class="t-num">${num}</i>`
        : op
          ? `<i class="t-op">${op === "*" ? "×" : op}</i>`
          : `&${{ "&": "amp", "<": "lt", ">": "gt", '"': "quot" }[bad as "&"]};`,
  );

/** The decimals each receipt shows: equivalents to four places, weights and masses to one. */
export const receiptDigits = (i: number) => [4, 4, 1, 1][i] ?? 2;
/** A receipt's value as the hero shows it, rounded from the engine's exact endpoints when it has them. */
export const receiptValue = (r: { lo: number; hi: number; x?: Iv }, i: number) => span(r.x ?? [r.lo, r.hi], receiptDigits(i));

export interface BenchPreset {
  label: string;
  input: string;
  refuses?: boolean;
}
export type BenchMode = "formula" | "balance" | "smiles";
export const BENCH: Record<BenchMode, { hint: string; presets: BenchPreset[] }> = {
  formula: {
    hint: "A formula, with groups, hydrates, charges or isotopes",
    presets: [
      { label: "Copper sulfate pentahydrate", input: "CuSO4·5H2O" },
      { label: "Sulfate ion", input: "SO4-2" },
      { label: "Heavy water", input: "[2]H2O" },
      { label: "Unclosed group", input: "Ca(OH", refuses: true },
      { label: "Made-up element", input: "Xx2O", refuses: true },
    ],
  },
  balance: {
    hint: "Reactants → products, separated by +",
    presets: [
      { label: "Propane burning", input: "C3H8 + O2 → CO2 + H2O" },
      { label: "Permanganate and acid", input: "KMnO4 + HCl → KCl + MnCl2 + Cl2 + H2O" },
      { label: "Isocyanate and water", input: "C8H12N2O2 + H2O → C6H16N2 + CO2" },
      { label: "Two answers at once", input: "H2 + O2 → H2O + H2O2", refuses: true },
      { label: "Atoms from nowhere", input: "H2 → H2O", refuses: true },
    ],
  },
  smiles: {
    hint: "A molecule in SMILES",
    presets: [
      { label: "Ethylene glycol", input: "OCCO" },
      { label: "HDI, a diisocyanate", input: "O=C=NCCCCCCN=C=O" },
      { label: "Butyl acetate", input: "CCCCOC(C)=O" },
      { label: "Five bonds on carbon", input: "C(C)(C)(C)(C)C", refuses: true },
      { label: "Ring never closed", input: "C1CC", refuses: true },
    ],
  },
};
/** A reaction typed as "A + B → C + D" split into its two sides. */
export const sides = (input: string) => {
  const parts = input.split(/<=>|<->|->|=>|→|⟶|⇌|⇄|↔|⇒|⇔|=/);
  if (parts.length !== 2) return [species(input), [] as string[]] as const;
  return [species(parts[0]!), species(parts[1]!)] as const;
};
/** The bench's mode and input as the CLI arguments the engine takes. */
export function benchArgs(mode: BenchMode, input: string): string[] {
  if (mode !== "balance") return [input];
  const [left, right] = sides(input);
  return ["--balance", ...left, "--to", ...right];
}

/** What the agent figure types, in order. */
export const AGENT_SCRIPT: [verb: "formula" | "pu" | "smiles", args: string[], say: string][] = [
  ["formula", ["--balance", "C8H12N2O2", "H2O", "--to", "C6H16N2", "CO2"], "Balance the isocyanate and water reaction that makes foam rise."],
  ["pu", ["--polyol", "triol", "100", "54", "58", "--water", "3.5", "--nco", "48.0", "48.6", "--index", "105"], "Isocyanate for a flexible-foam recipe, as an exact interval."],
  ["pu", ["--polyol", "triol", "100", "54", "58", "--nco", "48.0", "48.6", "--index", "105"], "The same call with the water forgotten."],
  ["smiles", ["O=C=NCCCCCCN=C=O"], "Canonical identity of HDI."],
];

/** Digits in a formula as subscripts, an isotope label as a superscript: [2]H2O → ²H₂O. */
export function chem(s: string) {
  const SUB = "₀₁₂₃₄₅₆₇₈₉";
  const SUP = "⁰¹²³⁴⁵⁶⁷⁸⁹";
  return s
    .replace(/\[(\d+)\]/g, (_, d: string) => [...d].map((c) => SUP[Number(c)]).join(""))
    .replace(/([A-Za-z)\]])(\d+)/g, (_, a: string, d: string) => a + [...d].map((c) => SUB[Number(c)]).join(""));
}

/* ---------- Molecule identity ---------- */
/** Element colours for the molecule view, and its key. */
export const COLOUR: Record<string, string> = {
  C: "#97a0c8",
  H: "#eef1fb",
  N: "#5cc8ff",
  O: "#ff6b81",
  S: "#fbbf24",
  P: "#fb923c",
  F: "#86efac",
  Cl: "#4ade80",
  Br: "#e0703a",
  I: "#a78bfa",
  Si: "#e2c08d",
  B: "#fca5a5",
  "*": "#f0abfc",
};
export const colourOf = (el: string) => COLOUR[el] ?? "#c4a7ff";
export const colourKey = () =>
  '<ul class="mol-key" aria-hidden="true">' +
  ["C", "H", "N", "O"].map((el) => `<li style="--k:${COLOUR[el]}">${el}</li>`).join("") +
  '<li class="ring" style="--k:#fbbf24">Stereo unstated</li><li class="ring" style="--k:#6ee7b7">Stereo stated</li></ul>';
/** Presets for the molecule figure: a structure, and other ways to write it. `differs` marks a spelling that is meant to read as a different molecule. */
export interface MoleculePreset {
  id: string;
  label: string;
  smiles: string;
  spellings: { text: string; note: string; differs?: boolean }[];
  refuses?: boolean;
}
export const MOLECULES: MoleculePreset[] = [
  {
    id: "tdi",
    label: "2,4-TDI",
    smiles: "Cc1ccc(N=C=O)cc1N=C=O",
    spellings: [
      { text: "O=C=Nc1ccc(C)c(N=C=O)c1", note: "atoms in another order" },
      { text: "C1=CC(=C(C=C1N=C=O)N=C=O)C", note: "Kekulé, not aromatic" },
      { text: "c1(N=C=O)ccc(C)c(N=C=O)c1", note: "starting from the ring" },
    ],
  },
  {
    id: "mdi",
    label: "4,4′-MDI",
    smiles: "O=C=Nc1ccc(Cc2ccc(N=C=O)cc2)cc1",
    spellings: [
      { text: "C(c1ccc(N=C=O)cc1)c1ccc(N=C=O)cc1", note: "from the bridging carbon" },
      { text: "c1cc(ccc1Cc1ccc(cc1)N=C=O)N=C=O", note: "ring numbers reused" },
    ],
  },
  {
    id: "glycerol",
    label: "Glycerol",
    smiles: "OCC(O)CO",
    spellings: [
      { text: "C(C(CO)O)O", note: "branch first" },
      { text: "OC(CO)CO", note: "from the middle" },
    ],
  },
  {
    id: "furfuryl",
    label: "Furfuryl alcohol",
    smiles: "OCc1ccco1",
    spellings: [
      { text: "c1cc(oc1)CO", note: "ring first" },
      { text: "C1=COC(=C1)CO", note: "Kekulé, not aromatic" },
    ],
  },
  {
    id: "pmi",
    label: "N-Phenylmaleimide",
    smiles: "O=C1C=CC(=O)N1c1ccccc1",
    spellings: [
      { text: "c1ccc(cc1)N1C(=O)C=CC1=O", note: "from the phenyl ring" },
      { text: "C1=CC(=O)N(C1=O)C1=CC=CC=C1", note: "Kekulé, not aromatic" },
    ],
  },
  {
    id: "caffeine",
    label: "Caffeine",
    smiles: "Cn1cnc2c1c(=O)n(C)c(=O)n2C",
    spellings: [
      { text: "CN1C=NC2=C1C(=O)N(C(=O)N2C)C", note: "Kekulé, not aromatic" },
      { text: "O=c1n(C)c(=O)c2n(C)cnc2n1C", note: "from a carbonyl" },
    ],
  },
  {
    id: "lala",
    label: "L-Alanine",
    smiles: "C[C@@H](C(=O)O)N",
    spellings: [
      { text: "N[C@@H](C)C(=O)O", note: "same centre, read from N" },
      { text: "OC(=O)[C@H](C)N", note: "same centre, read from the acid" },
      { text: "C[C@H](C(=O)O)N", note: "the mirror image, D-alanine", differs: true },
    ],
  },
  {
    id: "ala",
    label: "Alanine, stereo unstated",
    smiles: "CC(N)C(=O)O",
    spellings: [{ text: "C[C@@H](C(=O)O)N", note: "with the centre stated", differs: true }],
  },
  { id: "valence", label: "Five-bonded carbon", smiles: "C(C)(C)(C)(C)C", spellings: [], refuses: true },
];

// Only reorder whole canonical atom tokens. Isotope prefixes, integer counts and
// the trailing net charge must survive the trip to the visual and spoken views.
function hillOrder(labels: string[]) {
  const element = (label: string) => label.match(/[A-Z][a-z]?/)![0];
  const carbon = labels.some(label => element(label) === "C");
  const rank = (symbol: string) => carbon ? (symbol === "C" ? "0" : symbol === "H" ? "1" : "2" + symbol) : symbol;
  const isotope = (label: string) => Number(/^\[(\d+)\]/.exec(label)?.[1] ?? 0);
  // Element symbols have a fixed order, independent of browser language.
  return labels.sort((a, b) => {
    const x = rank(element(a)), y = rank(element(b));
    return x < y ? -1 : x > y ? 1 : isotope(a) - isotope(b);
  });
}

export function hill(formula: string | null): string {
  if (formula === null) return "Formula unavailable";
  const charge = formula.match(/[+-]\d*$/)?.[0] ?? "";
  const body = formula.slice(0, formula.length - charge.length);
  const terms = body.match(/(?:\[\d+\])?[A-Z][a-z]?\d*/g);
  if (!terms || terms.join("") !== body) return formula;
  return hillOrder(terms).join("") + charge;
}
export const hillHtml = (formula: string | null) => formulaHtml(hill(formula));

export function hydrogenCount(atoms: { el: string; h: number }[]) {
  // Plain terminal H can be folded into a neighbour. Isotopic H and H2 retain vertices.
  return atoms.reduce((s, atom) => s + atom.h + Number(atom.el === "H"), 0);
}

/* ---------- Reaction balancing ---------- */
export interface ReactionPreset {
  label: string;
  reactants: string[];
  products: string[];
  refuses?: boolean;
}
export const REACTIONS: ReactionPreset[] = [
  { label: "Foam blowing: TDI + water", reactants: ["C9H6N2O2", "H2O"], products: ["C7H10N2", "CO2"] },
  { label: "Urethane link: MDI + glycol", reactants: ["C15H10N2O2", "C2H6O2"], products: ["C17H16N2O4"] },
  { label: "Permanganate, with charges", reactants: ["MnO4-1", "Fe+2", "H+1"], products: ["Mn+2", "Fe+3", "H2O"] },
  { label: "Glucose burns", reactants: ["C6H12O6", "O2"], products: ["CO2", "H2O"] },
  { label: "Dichromate volcano", reactants: ["(NH4)2Cr2O7"], products: ["Cr2O3", "N2", "H2O"] },
  { label: "Blue vitriol dries out", reactants: ["CuSO4·5H2O"], products: ["CuSO4", "H2O"] },
  { label: "Two reactions at once", reactants: ["H2", "O2"], products: ["H2O", "H2O2"], refuses: true },
  { label: "CO₂ left out", reactants: ["C9H6N2O2", "H2O"], products: ["C7H10N2"], refuses: true },
];
export const balanceArgs = (reactants: string[], products: string[]) => ["--balance", ...reactants, "--to", ...products];
/** A formula as typed, with counts as subscripts and a trailing charge as a superscript. */
export const formulaHtml = (f: string) => {
  const charge = f.match(/([+-])(\d*)$/);
  const body = charge ? f.slice(0, -charge[0].length) : f;
  const html = body
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/(?<=[A-Za-z)\]])(\d+)/g, "<sub>$1</sub>");
  return charge ? `${html}<sup>${charge[2] && charge[2] !== "1" ? charge[2] : ""}${charge[1] === "-" ? "−" : "+"}</sup>` : html;
};

/* ---------- Molar-mass distributions ---------- */
export const GPC = {
  /** log10 of the lightest and heaviest slice, g/mol. */
  lo: 2.6,
  hi: 6.1,
  peak: 4.35,
  breadth: 0.24,
  shoulder: 0.3,
  calibrations: [
    ["polystyrene", "Polystyrene standards"],
    ["MALS", "Light scattering"],
    ["", "Not stated"],
  ] as [string, string][],
};
/**
 * The slice masses: ten round numbers a decade (1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6 and 8). Their only prime factors are
 * 2, 3 and 5, so the exact sums the Rust forms over 1/M keep small denominators on either basis.
 */
export const GPC_MASSES = (() => {
  const out: number[] = [];
  for (let d = 2; d <= 6; d++)
    for (const n of [1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8]) {
      const m = Math.round(n * 10 ** d);
      const x = Math.log10(m);
      if (x >= GPC.lo - 1e-9 && x <= GPC.hi + 1e-9) out.push(m);
    }
  return out;
})();
/** A synthetic trace: a main peak and a high-mass shoulder, as integer molar masses and integer amounts. */
export function gpcTrace(o: { peak: number; breadth: number; shoulder: number }) {
  return GPC_MASSES.map((m): [number, number] => {
    const x = Math.log10(m);
    const main = Math.exp(-0.5 * ((x - o.peak) / o.breadth) ** 2);
    const tail = o.shoulder * Math.exp(-0.5 * ((x - (o.peak + 0.8)) / (o.breadth * 0.85)) ** 2);
    return [m, Math.round(1000 * (main + tail))];
  });
}
export const gpcText = (basis: string, calibration: string, trace: [number, number][]) =>
  [basis, calibration, ...trace.map(([m, a]) => `${m} ${a}`)].join("\n");
/** An exact fraction "p/q" as a rounded decimal, computed with integers so nothing is lost before the last digit. */
export function decimal(s: string, digits: number) {
  const [p, q = "1"] = s.split("/");
  const P = BigInt(p!);
  const Q = BigInt(q);
  const scale = 10n ** BigInt(digits);
  const v = (P * scale * 2n + Q) / (2n * Q);
  const whole = (v / scale).toLocaleString("en-US");
  return digits ? `${whole}.${(v % scale).toString().padStart(digits, "0")}` : whole;
}

/* ---------- What the figures print, the same at build time and live ---------- */
type Json = Record<string, any>;
const time = (micros?: number) =>
  micros === undefined
    ? `<span class="mol-time">computed when this page was built</span>`
    : `<span class="mol-time">${micros < 1000 ? `${micros} µs` : `${(micros / 1000).toFixed(1)} ms`} in your browser</span>`;
const refusalHtml = (j: Json) =>
  `<div class="refusal-card"><code class="rc">${escape(String(j.code ?? "refused"))}</code><p>${escape(String(j.reason ?? ""))}</p>${j.next_actions?.[0] ? `<p class="next"><b>Next:</b> ${escape(j.next_actions[0])}</p>` : ""}</div>`;
/** The opening of a verdict, carrying the engine's own `ok`, refusal code and (for a weighing) match status.
 * The page check (FW-69.02) maps these to the badge it must show, independently of the code that chose the badge. */
export const verdictOpen = (j: Json, cls = "mol-verdict") =>
  `<div class="${cls}" data-ok="${j.ok ? 1 : 0}"${j.ok ? "" : ` data-code="${escape(String(j.code ?? ""))}"`}${
    j.ok && j.command_match?.status ? ` data-match="${escape(String(j.command_match.status))}"` : ""
  }>`;
/** "fchem:molecule:cc3507be…3cc0". */
export const shortId = (id: string) => {
  const cut = id.lastIndexOf(":");
  const hash = id.slice(cut + 1);
  return `${id.slice(0, cut)}:${hash.slice(0, 8)}…${hash.slice(-4)}`;
};

/** A molar-mass enclosure rounded outward to four decimals (see `outward`). */
export const enclosureText = (lo: number | string, hi: number | string) => outward(lo, hi, 4);
export function moleculeCard(j: Json, micros?: number) {
  if (!j.ok) return `${verdictOpen(j)}<span class="cs refused">Refused, not repaired</span>${time(micros)}</div>${refusalHtml(j)}`;
  const hydrogens = hydrogenCount(j.atoms);
  const aromatic = (j.bonds as Json[]).some((b) => b.aromatic);
  const sizes = j.ring_sizes as number[];
  const rings = sizes.length
    ? `${sizes.length} · ${[...new Set(sizes)].sort((a, b) => a - b).join(", ")}-membered${aromatic ? ", aromatic" : ""}`
    : "none";
  const st = j.stereo as Json[];
  const open = st.filter((s) => s.state === "unspecified").length;
  const stated = st.length - open;
  const stereo = !st.length ? "none" : [stated ? `${stated} stated` : "", open ? `${open} left unstated, flagged` : ""].filter(Boolean).join(" · ");
  const mm = j.molar_mass ? ivRange(j.molar_mass.lo, j.molar_mass.hi, 4) : "";
  return `${verdictOpen(j)}<span class="cs verified">Exact identity</span>${time(micros)}</div><p class="mol-formula">${hillHtml(j.formula)}</p><dl class="mol-facts"><div><dt>MoleculeId</dt><dd><code class="mol-id" title="${escape(j.molecule_id)}">${escape(shortId(j.molecule_id))}</code></dd></div><div><dt>Canonical SMILES</dt><dd><code>${escape(j.canonical)}</code></dd></div>${mm ? `<div><dt>Molar mass</dt><dd class="mol-mm">${mm}<span> g/mol, exact enclosure</span></dd></div>` : ""}<div><dt>Atoms</dt><dd>${j.heavy_atoms} heavy · ${hydrogens} hydrogen</dd></div><div><dt>Rings</dt><dd>${rings}</dd></div><div><dt>Stereo</dt><dd${open ? ' class="warn"' : ""}>${stereo}</dd></div></dl>`;
}

/** The spellings list: each string, what is different about it, the ID it reads as, and whether that matches. */
export function spellHtml(rows: { text: string; note: string; j: Json }[]) {
  const base = rows[0]?.j.molecule_id as string | undefined;
  return rows
    .map((r, i) => {
      const id = r.j.ok ? (r.j.molecule_id as string) : "";
      const same = i > 0 && id === base;
      const mark = i === 0 ? "As typed" : same ? "Same ID" : "Different ID";
      const hash = id.slice(id.lastIndexOf(":") + 1, id.lastIndexOf(":") + 9);
      return `<li class="${i === 0 ? "first" : same ? "same" : "diff"}"><code class="in">${escape(r.text)}</code><span class="note">${escape(r.note)}</span><code class="id">${id ? escape(hash) : "refused"}</code><span class="mark">${mark}</span></li>`;
    })
    .join("");
}

/** Solve for coefficients or verify those supplied. Recount at the submitted scale. */
export function balanceHtml(e: Pick<Engine, "formula" | "lastMicros">, reactants: string[], products: string[],
  live = false, given?: Detected["coefficients"]) {
  const args = given ? [
    "--reaction",
    ...reactants.flatMap((f, i) => ["-" + given.left[i], f]),
    ...products.flatMap((f, i) => [given.right[i]!, f]),
  ] : balanceArgs(reactants, products);
  const a = e.formula(args);
  // Read before the ledger's own formula calls overwrite it.
  const took = live ? e.lastMicros : undefined;
  const j = a.json as Json;
  const side = (list: string[], coefs: string[]) =>
    list
      .map((f, i) => `<span class="bt"><b class="coef">${coefs[i] === "1" ? "" : escape(coefs[i] ?? "?")}</b><span class="f">${formulaHtml(f)}</span></span>`)
      .join('<span class="plus">+</span>');
  const eq = (cr: string[], cp: string[]) => `<p class="bal-eq">${side(reactants, cr)}<span class="arrow" aria-label="gives">→</span>${side(products, cp)}</p>`;
  if (!j.ok)
    return {
      ok: false,
      line: a.line,
      html: `${eq(given?.left ?? reactants.map(() => "?"), given?.right ?? products.map(() => "?"))}${verdictOpen(j)}<span class="cs refused">Refused, not guessed</span>${time(took)}</div>${refusalHtml(j)}`,
    };
  const cr = given?.left ?? (j.reactants as Json[]).map((t) => String(t.coefficient));
  const cp = given?.right ?? (j.products as Json[]).map((t) => String(t.coefficient));
  // The certificate normalizes the net reaction. The user sees the equation
  // they entered, including fractions and species on both sides.
  const gcd = (x: bigint, y: bigint) => {
    while (y) [x, y] = [y, x % y];
    return x < 0n ? -x : x;
  };
  const scale = [...cr, ...cp].reduce((n, coefficient) => {
    const [, d] = exactOf(coefficient);
    return n / gcd(n, d) * d;
  }, 1n);
  const display = (n: bigint) => {
    const factor = gcd(n, scale);
    return factor === scale ? String(n / scale) : `${n / factor}/${scale / factor}`;
  };
  type Totals = [bigint, bigint];
  const tally = new Map<string, Totals>();
  const charge: Totals = [0n, 0n];
  const count = (list: string[], coefs: string[], k: 0 | 1) =>
    list.forEach((f, i) => {
      const fj = e.formula([f]).json as Json;
      const [p, q] = exactOf(coefs[i]!);
      const c = p * (scale / q);
      for (const at of fj.atoms as Json[]) {
        const label = at.isotope == null ? at.symbol : `[${at.isotope}]${at.symbol}`;
        const t = tally.get(label) ?? [0n, 0n];
        t[k] += BigInt(at.count) * c;
        tally.set(label, t);
      }
      charge[k] += BigInt(fj.charge) * c;
    });
  count(reactants, cr, 0);
  count(products, cp, 1);
  const els = hillOrder([...tally.keys()]);
  // Round only the CSS bar widths, never the totals or the equality check.
  const abs = (n: bigint) => n < 0n ? -n : n;
  const max = [...tally.values(), charge].flat().reduce((m, n) => abs(n) > m ? abs(n) : m, 1n);
  const width = (n: bigint) => (Number((abs(n) * 1000n + max / 2n) / max) / 1000).toFixed(3);
  const row = (label: string, [l, r]: Totals, cls = "") =>
    `<li class="${cls}"><span class="el">${escape(label)}</span><span class="lg l"><i style="--w:${width(l)}"></i></span><b>${display(l)}</b><span class="eqs">${l === r ? "=" : "≠"}</span><b>${display(r)}</b><span class="lg r"><i style="--w:${width(r)}"></i></span></li>`;
  const ledger = els.map(el => row(el, tally.get(el)!)).join("") + (charge[0] || charge[1] ? row("charge", charge, "charge") : "");
  const hash = (j.certificate?.hash as string) ?? "";
  const verdict = given ? "Atoms and net charge conserved" : "Balanced · exact integers";
  const scope = given ? '<p class="cx-note">The certificate covers the net reaction. It makes no prediction about feasibility or yield.</p>' : "";
  return {
    ok: true,
    line: a.line,
    html: `${eq(cr, cp)}${verdictOpen(j)}<span class="cs verified">${verdict}</span>${time(took)}</div><ol class="ledger" aria-label="Atoms on each side">${ledger}</ol><p class="bal-cert"><span>BLAKE3 certificate</span><code title="${escape(hash)}">${escape(hash.slice(0, 24))}…</code></p>${scope}`,
  };
}

/** The moments of a trace on both bases, from the Rust: what the GPC figure prints. */
export function gpcAnswers(e: Pick<Engine, "mwd">, trace: [number, number][], calibration: string) {
  const measure = (basis: "number" | "weight") => {
    const j = e.mwd(gpcText(basis, calibration, trace)).json as Json;
    if (j.ok === false) return j;
    const exact = (k: string) => typeof j[k]?.lo === "string" && j[k].lo === j[k].hi && /^[1-9]\d*(?:\/[1-9]\d*)?$/.test(j[k].lo);
    if (j.ok !== true || j.unit !== "g/mol" || j.basis !== basis || !["mn", "mw", "dispersity"].every(exact))
      throw Error("Expected exact GPC moments on the requested basis in g/mol.");
    return j;
  };
  return { number: measure("number"), weight: measure("weight") };
}
export function gpcHtml(n: Json, w: Json, basis: "number" | "weight", micros?: number) {
  const j = basis === "number" ? n : w;
  const other = basis === "number" ? w : n;
  if (!j.ok) return `${verdictOpen(j)}<span class="cs refused">Refused</span>${time(micros)}</div>${refusalHtml(j)}`;
  const read = (k: string, label: string, unit: string, digits: number) =>
    `<div class="gpc-read" data-m="${k}"><small>${label}</small><b>${decimal(j[k].lo, digits)}<i>${unit}</i></b><code title="The exact value FrankenChemistry computed">= ${escape(j[k].lo)}</code></div>`;
  const opposite = basis === "number" ? "weight" : "number";
  const comparison = other.ok
    ? `<p class="gpc-other">Read as <b>${opposite} fractions</b> instead, the same trace gives Mn <b>${decimal(other.mn.lo, 0)}</b> and Mw <b>${decimal(other.mw.lo, 0)}</b> g/mol.</p>`
    : `<p>The ${opposite} basis was refused.</p>${refusalHtml(other)}`;
  return `${verdictOpen(j)}<span class="cs verified">Exact · ${basis} basis</span>${time(micros)}</div><div class="gpc-reads">${read("mn", "Mn", " g/mol", 0)}${read("mw", "Mw", " g/mol", 0)}${read("dispersity", "Đ = Mw/Mn", "", 3)}</div>${comparison}`;
}

/* ---------- The admission gate ---------- */
export const ADMIT_SUBMIT: [id: string, label: string, note: string][] = [
  ["honest", "K-VER’s own interval", "Exactly the enclosure the gate recomputes"],
  ["wide", "One step wider", "The lower bound moved down by one floating-point step"],
  ["narrow", "One step narrower", "The lower bound moved up by one floating-point step"],
  ["shift", "Shifted by its width", "The same width, slid up the axis"],
  ["model", "Same interval, from a model", "Identical numbers, with a model card attached"],
];
export const admitText = (formula: string, submit: string) => `formula ${formula}\nunit g/mol\nsubmit ${submit}`;
const sci = (v: number) => {
  if (v === 0) return "0";
  const e = Math.floor(Math.log10(Math.abs(v)));
  const m = v / 10 ** e;
  const sup = String(e).replace(/-/g, "⁻").replace(/\d/g, (d) => "⁰¹²³⁴⁵⁶⁷⁸⁹"[Number(d)]!);
  return `${m.toFixed(2)} × 10${sup}`;
};
export function admitHtml(j: Json, micros?: number) {
  const unit = (j.unit as string) ?? "g/mol";
  const rec = j.recomputed as Json | undefined;
  const sub = j.submitted as Json | undefined;
  // Both intervals on one axis, padded so a one-step difference is visible as a label rather than a gap.
  let axis = "";
  if (rec && sub) {
    const lo = Math.min(rec.lo, sub.lo);
    const hi = Math.max(rec.hi, sub.hi);
    const pad = (hi - lo || 1) * 0.12;
    const x = (v: number) => (((v - lo + pad) / (hi - lo + 2 * pad)) * 100).toFixed(3);
    const bar = (cls: string, a: number, b: number, label: string) =>
      `<div class="ag-bar ${cls}"><span class="ag-label">${label}</span><span class="ag-track"><i style="left:${x(a)}%;width:${(Number(x(b)) - Number(x(a))).toFixed(3)}%"></i></span></div>`;
    const dlo = sub.lo - rec.lo;
    const dhi = sub.hi - rec.hi;
    const diff =
      dlo === 0 && dhi === 0
        ? (sub.model_cards as string[]).length
          ? `Same bounds, bit for bit. Only the origin differs: a model card, <code>${escape((sub.model_cards as string[])[0]!)}</code>.`
          : "Same bounds, bit for bit."
        : `Bounds differ by ${dlo !== 0 ? `${sci(Math.abs(dlo))} ${unit} at the bottom` : ""}${dlo !== 0 && dhi !== 0 ? " and " : ""}${dhi !== 0 ? `${sci(Math.abs(dhi))} ${unit} at the top` : ""}.`;
    axis = `<div class="ag-axis">${bar("rec", rec.lo, rec.hi, "Recomputed by K-VER")}${bar("sub", sub.lo, sub.hi, "Submitted")}<p class="ag-diff">${diff}</p></div>`;
  }
  // Rounded outward, so the printed range always contains the certified enclosure.
  const range = (a: number, b: number) => ivRange(a, b, 5);
  if (!j.ok)
    return `${verdictOpen(j)}<span class="cs refused">Denied</span>${time(micros)}</div>${axis}${refusalHtml(j)}`;
  return `${verdictOpen(j)}<span class="cs verified">Verified · admitted</span>${time(micros)}</div><p class="ag-value">${range(j.admitted.lo, j.admitted.hi)}<i> ${escape(unit)}</i></p>${axis}${receiptHtml(j)}<dl class="mol-facts"><div><dt>Receipt</dt><dd><code class="mol-id">${escape(shortId(j.receipt))}</code></dd></div><div><dt>Atomic weights</dt><dd>${escape(String(j.table ?? "").split("@")[0]!)} <code class="mol-id">@${escape(String(j.table ?? "").split("@")[1]?.slice(0, 12) ?? "")}…</code></dd></div><div><dt>Holds for</dt><dd>${escape(String(j.predicate ?? ""))}</dd></div><div><dt>Semantics</dt><dd>${escape(String(j.semantics ?? ""))} · ${j.inputs} input claim${j.inputs === 1 ? "" : "s"} on the receipt</dd></div></dl>`;
}

/* ---------- Exposure histories ---------- */
/** Segments: id, label, short label, tone, and the CLI line (kind, seconds, kelvin, RH fraction, medium, strain, W/m²). */
export const SEGMENTS: [id: string, label: string, short: string, tone: string, line: string][] = [
  ["damp", "Damp heat · 85 °C, 85 % RH, 7 days", "Damp heat", "#5cc8ff", "exposure 604800 358.15 0.85 air 0 0"],
  ["bake", "Dry bake · 80 °C, 2 h", "Dry bake", "#fbbf24", "exposure 7200 353.15 0 air 0 0"],
  ["uv", "UV-A · 60 W/m² at 60 °C, 24 h", "UV-A", "#c4a7ff", "exposure 86400 333.15 0.1 air 0 60"],
  ["sebum", "Skin oil · artificial sebum, 32 °C, 24 h", "Skin oil", "#ff8f70", "exposure 86400 305.15 0.5 artificial-sebum 0 0"],
  ["rest", "Recovery · 23 °C, 50 % RH, 24 h", "Recovery", "#6ee7b7", "recovery 86400 296.15 0.5 air 0 0"],
];
export const historyText = (ids: string[]) => ids.map((id) => SEGMENTS.find((s) => s[0] === id)![4]).join("\n");
const hours = (s: string) => {
  const [p, q = "1"] = s.split("/");
  const h = Number(p) / Number(q) / 3600;
  return `${Number.isInteger(h) ? h : h.toFixed(1)} h`;
};
export function historyHtml(order: string[], a: Json, b: Json, micros?: number) {
  const strip = (ids: string[], label: string, j: Json, cls: string) => {
    const total = ids.reduce((s, id) => s + Number(SEGMENTS.find((x) => x[0] === id)![4].split(" ")[1]), 0) || 1;
    return `<div class="hx-row ${cls}"><p class="hx-name">${label}</p><div class="hx-strip">${ids
      .map((id) => {
        const s = SEGMENTS.find((x) => x[0] === id)!;
        const secs = Number(s[4].split(" ")[1]);
        return `<span style="--k:${s[3]};flex-grow:${Math.max(0.12, Math.sqrt(secs / total)).toFixed(3)}" title="${escape(s[1])}">${escape(s[2])}</span>`;
      })
      .join("")}</div><code class="hx-id">${j.ok ? escape(String(j.id).slice(-16)) : "refused"}</code></div>`;
  };
  const reversed = [...order].reverse();
  const same = a.ok && b.ok && a.id === b.id;
  const verdict = !a.ok
    ? `<span class="cs refused">Refused</span>`
    : same
      ? `<span class="cs computed">Same identity</span>`
      : `<span class="cs verified">Two different specimens</span>`;
  const note = !order.length
    ? "Add a step to start a history. The empty history is the specimen as made."
    : same
      ? "Reversed, this sequence is unchanged, so it is the same history."
      : `Same steps, same total time${a.ok && a.total_duration_s ? ` (${hours(a.total_duration_s)})` : ""}, same dose. Different order, so a different identity, and a result measured on one is never filed under the other.`;
  return `${verdictOpen(a)}${verdict}${time(micros)}</div>${strip(order, "As built", a, "a")}${strip(reversed, "Reversed", b, "b")}<p class="hx-note">${note}</p>${a.ok ? "" : refusalHtml(a)}`;
}

/* ---------- Batch weighing ---------- */
/** Slots of the illustrative coating's weighing record: id, label, colour. */
export const WEIGH_SLOTS: [id: string, label: string, tone: string][] = [
  ["polyester_diol", "Polyester diol", "#fbbf24"],
  ["triol", "Triol", "#bef264"],
  ["solvent", "Solvent", "#9ba1be"],
  ["hdi_trimer", "HDI trimer", "#ff8f70"],
  ["catalyst", "Catalyst", "#c4a7ff"],
  ["water", "Water", "#5cc8ff"],
];
export const WEIGH = { min: 45, max: 80, record: 60 };
/** The water reading in grams for a reading in milligrams, written as the record writes it ("0.06", "0.061"). */
export const waterText = (mg: number) => String(Number((mg / 1000).toFixed(3)));
/** The weighed-mode input: the recipe, then the record with the chosen water reading, then the check to run. */
export function weighText(recipe: string, record: string, mg: number) {
  const line = 'water = "0.06"';
  if (!record.includes(line)) throw Error("the weighing record no longer has the water line the figure edits");
  return `${recipe}\n%%RECORD%%\n${record.replace(line, `water = "${waterText(mg)}"`)}\n%%ARGS%%\n--check-command`;
}
/** Outcome of one check: the batch is consistent, every reading passes alone but not together, or a reading fails alone. */
export function weighOutcome(j: Json): "ok" | "joint" | "alone" | "refused" {
  if (!j.ok) return "refused";
  const cm = j.command_match;
  if (cm.status === "compatible") return "ok";
  return cm.all_slots_individually_compatible ? "joint" : "alone";
}
/** Check every record the control can submit, including the printed witness and the cited constraints.
 * A rebuilt module must provide evidence on every negative answer. Never mix report formats. */
export function weighingStrip(e: Pick<Engine, "weighed">, recipe: string, record: string, requireCertificate: boolean) {
  const map: string[] = [];
  let source: Explanation["source"] | undefined;
  for (let mg = WEIGH.min; mg <= WEIGH.max; mg++) {
    const answer = e.weighed(weighText(recipe, record, mg));
    if (answer.status !== 0 || answer.json.ok !== true) throw Error(`Weighing refused at ${mg} mg`);
    const proof = readingProof(answer.json, mg, requireCertificate);
    if (proof) {
      if (source && proof.source !== source) throw Error(`Mixed weighing evidence at ${mg} mg`);
      source = proof.source;
    }
    const outcome = weighOutcome(answer.json);
    if ((mg === WEIGH.record) !== (outcome === "ok")) throw Error(`Unexpected weighing verdict at ${mg} mg`);
    map.push(outcome);
  }
  if (!map.includes("joint") || !map.includes("alone")) throw Error("Missing weighing conflict case");
  return map;
}

function reasonHtml({ source, conflict: c }: Explanation) {
  const label = (id: string | null) => id === null ? "Offset limit" : WEIGH_SLOTS.find(([k]) => k === id)?.[1] ?? id;
  const bound = (b: ScaleBound, sign: string) => {
    const from = b.source === "calibration" ? "Balance" : [label(b.lower.slot), label(b.upper.slot)].join(" + ");
    return `<li><span>${escape(from)}</span><strong>scale ${sign} ${escape(b.scale)}</strong></li>`;
  };
  const message = c.kind === "parallel"
    ? `<p>${escape(label(c.lower.slot))} and ${escape(label(c.upper.slot))} have the same indication but different targets. Their lines never meet.</p>`
    : `<ul>${bound(c.floor, "≥")}${bound(c.ceiling, "≤")}</ul>`;
  return `<div class="wg-why" data-source="${source}"><div>${source === "engine" ? "Engine certificate" : "Geometry from the readings"}</div>${message}</div>`;
}

function readingProof(j: Json, mg: number, requireCertificate: boolean) {
  const proof = explanation(j, requireCertificate);
  if (j.ok) {
    const slots = new Map((j.slots as Json[]).map((slot) => [slot.slot, slot]));
    if (slots.size !== WEIGH_SLOTS.length || WEIGH_SLOTS.some(([id]) => !slots.has(id)))
      throw Error("The weighing record does not match the plotted ingredients");
    const water = slots.get("water")!.indicated;
    if (water.lo !== water.hi || !isMilligrams(water.lo, mg)) throw Error("The water reading does not match the slider");
  }
  return proof;
}

export function weighView(j: Json, mg: number, micros?: number, requireCertificate = false) {
  const proof = readingProof(j, mg, requireCertificate);
  return { html: renderWeighing(j, mg, micros, proof), cited: proof?.conflict.slots ?? [] };
}

export function weighHtml(j: Json, mg: number, micros?: number) {
  return weighView(j, mg, micros).html;
}

function renderWeighing(j: Json, mg: number, micros: number | undefined, proof: Explanation | undefined) {
  if (!j.ok) return `${verdictOpen(j)}<span class="cs refused">Refused</span>${time(micros)}</div>${refusalHtml(j)}`;
  const cm = j.command_match;
  const outcome = weighOutcome(j);
  const failing = (cm.projections as Json[]).filter((p) => !p.contains_programmed).map((p) => WEIGH_SLOTS.find((s) => s[0] === p.slot)?.[1] ?? p.slot);
  const head =
    outcome === "ok"
      ? `<span class="cs verified">Consistent</span><b>One calibration explains every reading.</b>`
      : outcome === "joint"
        ? `<span class="cs refused">Flagged</span><b>Each reading passes alone. No single calibration explains them all.</b>`
        : `<span class="cs refused">Flagged</span><b>${escape(failing.join(", "))} ${failing.length > 1 ? "fail" : "fails"} on ${failing.length > 1 ? "their" : "its"} own.</b>`;
  const witness = cm.witness
    ? `<div><dt>Shared calibration</dt><dd>scale ${escape(cm.witness.scale)}, offset ${escape(cm.witness.offset_g)} g</dd></div>`
    : `<div><dt>Shared calibration</dt><dd>none inside the balance’s spec</dd></div>`;
  const ai = j.pu?.achieved_index;
  const slots = (cm.projections as Json[])
    .map((p) => {
      const s = WEIGH_SLOTS.find((x) => x[0] === p.slot);
      const slot = (j.slots as Json[]).find((x) => x.slot === p.slot);
      const reading = slot ? ivRange(slot.indicated.lo, slot.indicated.hi, 4, { trim: true }) : "";
      const cited = proof?.conflict.slots.includes(p.slot) ? ' data-cited' : "";
      return `<li class="${p.contains_programmed ? "in" : "out"}${p.slot === "water" ? " live" : ""}"${cited} style="--k:${s?.[2] ?? "#9ba1be"}"><i aria-hidden="true"></i><span class="wg-name">${escape(s?.[1] ?? p.slot)}</span><span class="wg-read">${reading} g</span><span class="wg-alone">${p.contains_programmed ? "fits alone" : "fails alone"}</span></li>`;
    })
    .join("");
  return `${verdictOpen(j, "mol-verdict wg-verdict")}${head}${time(micros)}</div>${proof ? reasonHtml(proof) : ""}<ul class="wg-slots" aria-label="Each reading checked on its own">${slots}</ul><dl class="mol-facts">${witness}${
    ai ? `<div><dt>Achieved index</dt><dd>${ivRange(ai.lo, ai.hi, 2)}</dd></div>` : ""
  }<div><dt>Water reading</dt><dd>${waterText(mg)} g${mg === WEIGH.record ? " (as recorded)" : ""}</dd></div><div><dt>Record BLAKE3</dt><dd><code class="mol-id">${escape(String(j.weighing_record_blake3).slice(0, 16))}…</code></dd></div></dl>`;
}
