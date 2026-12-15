/** Inputs shared by the build (which runs them once for the page's first paint) and the figures (which run them live). */

/** An exact fraction such as "87151535349/2098471270", as a number for display. */
export const frac = (s: string) => {
  const [a, b = "1"] = s.split("/");
  return Number(a) / Number(b);
};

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
  const oh = r("hydroxyl_equivalents");
  const water = r("water_equivalents")[0];
  const nco = r("required_nco_equivalents");
  const active = r("total_active_h_equivalents");
  return {
    iso: r("required_isocyanate_mass"),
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
      return { op, note, lo: frac(x.output.lo), hi: frac(x.output.hi), unit: x.output.unit ?? "" };
    }),
  };
}
export type FoamView = ReturnType<typeof foamView>;
/** A range of two numbers, or one when they agree at this precision. */
export const span = (v: [number, number] | number, d = 1) => {
  const f = (x: number) => x.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });
  if (typeof v === "number") return f(v);
  return f(v[0]) === f(v[1]) ? f(v[0]) : `${f(v[0])}–${f(v[1])}`;
};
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

/** A receipt's value as the hero shows it: equivalents to four places, weights and masses to one. */
export const receiptValue = (r: { lo: number; hi: number }, i: number) => span([r.lo, r.hi], [4, 4, 1, 1][i] ?? 2);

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
  const [left = "", right = ""] = input.split(/→|->|=>|=/);
  const side = (s: string) => s.split(/\s\+\s|\s*\+\s*(?=[A-Z(\[0-9])/).map((t) => t.trim()).filter(Boolean);
  return [side(left), side(right)] as const;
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
