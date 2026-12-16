/**
 * What the engine console was given: a SMILES string, a molecular formula or a reaction. The console names the
 * operation from the text alone, before any Rust runs, so the choice is visible while typing and costs nothing.
 *
 * The rules, in order (the page lists the same ones under the examples):
 * - A reaction has "->", "→", "=>" or "⇌" (so also "<->" and "<=>"), or an "=" with a space beside it or with a "+"
 *   outside square brackets (SMILES has neither, so "O=C=O" stays a molecule).
 * - A formula has something SMILES cannot: a middle dot (CuSO4·5H2O), an isotope label such as [2], an H outside
 *   brackets, or a trailing charge (Fe+2, MnO4-).
 * - SMILES has any of = # @ / \ % . * : ~ $, a bracket atom, or an aromatic atom.
 * - Of the rest, a symbol SMILES writes only in brackets (Na, Cu) or a digit with no partner (the 2 of CO2; SMILES ring
 *   numbers come in pairs) makes a formula, and everything else goes to the SMILES reader, whose refusal says why.
 *
 * Nothing here repairs the input: the species are passed on exactly as typed, and a mistake is the engine's to refuse.
 * Shared by the page's script, the build and the tests; it touches neither the DOM nor the process.
 */

export type Kind = "smiles" | "formula" | "reaction" | "empty";

export interface Detected {
  kind: Kind;
  /** For a reaction: the species on each side, as typed. */
  reactants: string[];
  products: string[];
  /** A hint for the line under the input. Set for a reaction, it means the text cannot be sent as it stands. */
  note?: string;
}

const ELEMENTS = new Set(
  (
    "H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Ge As Se Br Kr Rb Sr Y Zr Nb " +
    "Mo Tc Ru Rh Pd Ag Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm Yb Lu Hf Ta W Re Os Ir Pt Au " +
    "Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa U Np Pu Am Cm Bk Cf Es Fm Md No Lr Rf Db Sg Bh Hs Mt Ds Rg Cn Nh Fl Mc Lv Ts Og"
  ).split(" "),
);
/** The atoms SMILES writes without brackets, and their aromatic forms. */
const ORGANIC = new Set(["B", "C", "N", "O", "P", "S", "F", "Cl", "Br", "I"]);
const AROMATIC = new Set(["b", "c", "n", "o", "p", "s"]);
const ARROW = /\s*(?:<=>|<->|->|→|=>|⇌)\s*/;

/** A spaced plus or one before the next formula separates terms. Keep a charge like Fe+2 intact.
 * Empty terms must reach the parser. Dropping one can certify a different reaction. */
export function species(side: string): string[] {
  if (!side.trim()) return [];
  return side.split(/\s+\+\s*|\+\s*(?=[A-Z([])/).map(s => s.trim());
}

const NONE = (): Pick<Detected, "reactants" | "products"> => ({ reactants: [], products: [] });

export function detect(input: string): Detected {
  const text = input.trim();
  if (!text) return { kind: "empty", ...NONE() };
  const outside = text.replace(/\[[^\]]*\]/g, " ");

  const sides = ARROW.test(text)
    ? text.split(ARROW)
    : text.includes("=") && (/\s=|=\s/.test(text) || outside.includes("+"))
      ? text.split(/\s*=\s*/)
      : undefined;
  if (sides) {
    const reactants = species(sides[0]!);
    const products = species(sides[1] ?? "");
    const note =
      sides.length > 2
        ? "Use one arrow: reactants, then products."
        : !reactants.length
          ? "Add the reactants before the arrow."
          : !products.length
            ? "Add the products after the arrow."
            : [...reactants, ...products].some((s) => /^\d/.test(s))
              ? "Leave the coefficients out. The balancer finds them."
              : undefined;
    return { kind: "reaction", reactants, products, note };
  }

  // Species added up with no arrow are sent as one string, and refused; the hint says how to balance them. A word
  // such as "aspirin" (no formula looks like it, and SMILES has no bare a, e, i or u) is sent and refused too; the hint
  // says why first. Neither hint changes where the text goes.
  const note = /\s\+\s/.test(text)
    ? "Add -> and the products to balance this."
    : /^[A-Za-z][a-z' -]{3,}$/.test(text) && /[aeiu]/.test(text)
      ? "Names are not looked up. Paste a SMILES string or pick an example."
      : undefined;
  const formula = (): Detected => ({ kind: "formula", ...NONE(), note });
  const smiles = (): Detected => ({ kind: "smiles", ...NONE(), note });
  const brackets = [...text.matchAll(/\[([^\]]*)\]/g)].map((m) => m[1]!);
  if (/[·•]/.test(text) || /H/.test(outside) || brackets.some((b) => /^\d+$/.test(b)) || /[^\]\s][+-]\d*$/.test(text))
    return formula();

  let aromatic = false;
  let inorganic = false;
  for (let i = 0; i < outside.length; i++) {
    const c = outside[i]!;
    if (c >= "A" && c <= "Z") {
      const pair = c + (outside[i + 1] ?? "");
      const symbol = ELEMENTS.has(pair) ? pair : c;
      if (!ORGANIC.has(symbol)) inorganic = true;
      i += symbol.length - 1;
    } else if (AROMATIC.has(c)) aromatic = true;
  }
  // Bond and stereo marks, ring numbers past 9, dots between parts, bracket atoms and aromatic atoms are SMILES's own.
  if (/[=#@/\\%.*:~$]/.test(outside) || brackets.some((b) => /[A-Za-z*]/.test(b)) || aromatic) return smiles();
  if (inorganic) return formula();
  // Organic-subset atoms and digits only: SMILES opens and closes each ring number, a formula's counts stand alone.
  const digits = outside.match(/\d/g) ?? [];
  return digits.every((d) => digits.filter((x) => x === d).length % 2 === 0) ? smiles() : formula();
}

/** The operation each kind is sent to, as the module exports it. */
export const OPERATION: Record<Exclude<Kind, "empty">, string> = {
  smiles: "fc_smiles",
  formula: "fc_formula + fc_admit",
  reaction: "fc_formula --balance",
};
const NAME: Record<Exclude<Kind, "empty">, string> = { smiles: "SMILES", formula: "a formula", reaction: "a reaction" };

/** The line under the input: what the text reads as, where it goes, and a hint when one helps. Fixed strings only. */
export function hintHtml(d: Detected) {
  if (d.kind === "empty") return "Type a SMILES string, a formula or a reaction.";
  const line = `Reads as <b>${NAME[d.kind]}</b> · sent to <code>${OPERATION[d.kind]}</code>`;
  return d.note ? `${line}<span class="cx-note">${d.note}</span>` : line;
}
