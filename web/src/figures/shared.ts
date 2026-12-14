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
