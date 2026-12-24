/**
 * What the engine console was given: a SMILES string, a molecular formula or a reaction. The console names the
 * operation from the text alone, before any Rust runs, so the choice is visible while typing and costs nothing.
 *
 * The rules, in order (the page lists the same ones under the examples):
 * - A reaction has "->", "→", "⟶", "=>", "⇒", "⇌", "⇄", "↔", "⇔" (so also "<->" and "<=>"), or an "=" with a space beside it or with a "+"
 *   outside square brackets (SMILES has neither, so "O=C=O" stays a molecule).
 * - A formula has something SMILES cannot: a middle dot (CuSO4·5H2O), an isotope label such as [2], an H outside
 *   brackets, or a trailing charge (Fe+2, MnO4-).
 * - SMILES has any of = # @ / \ % . * : ~ $, a single-atom bracket atom, or an aromatic atom.
 * - A coordination-complex bracket group ([Fe(CN)6], [Pt(NH3)2Cl2], [PtCl4], [PF6]), a symbol SMILES writes only in
 *   brackets (Na, Cu, Na[BH4]), a group multiplier after ) (N(CF3)3, (NO2)2), or a digit with no partner (the 2 of
 *   CO2) makes a formula.
 * - On a plain chain, a ring cannot close on the same atom or its neighbour. For ambiguous counts such as C2NO2,
 *   prefer a formula when each symbol occurs once and the digits exclude 0 and 1. An explicit bond selects SMILES.
 *
 * Never rewrite a species. Ask for explicit charges before solving an ambiguous equation.
 * Shared by the page's script, the build and the tests; it touches neither the DOM nor the process.
 */

export type Kind = "smiles" | "formula" | "reaction" | "empty";

export interface Detected {
  kind: Kind;
  /** Formula spellings on each side. Coefficients are kept as exact input strings. */
  reactants: string[];
  products: string[];
  coefficients?: { left: string[]; right: string[] };
  /** A hint for the line under the input. Set for a reaction, it means the text cannot be sent as it stands. */
  note?: string;
  /** The first term still needing a decision. Repeated terms can mean different things. */
  charge?: ReturnType<typeof chargeChoices>;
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
const ARROW = /\s*(?:<=>|<->|->|=>|→|⟶|⇌|⇄|↔|⇒|⇔)\s*/;
/** OpenSMILES bracket atom: at most one symbol with optional isotope, chirality, H count, charge and atom class. */
const SMILES_BRACKET = /^(?:\d{1,3})?(?:\*|(?:se|as|[bcnops]|[A-Z][a-z]?)(?:@(?:@|TH[12]|AL[12]|SP[1-3]|TB\d\d?|OH\d\d?)?)?(?:H\d?)?(?:[+-]\d*|\+\++|--+)?(?::\d+)?)$/;

function isFormulaBracket(b: string): boolean {
  // Coordination groups like [Fe(CN)6], [Fe(CO)5], [Pt(NH3)2Cl2], [PtCl4], [PF6] contain only formula characters,
  // start with an uppercase element or '(', and cannot be a single OpenSMILES bracket atom.
  return /^[A-Z(][A-Za-z0-9()]*$/.test(b) && !SMILES_BRACKET.test(b);
}

function isPlainElementBracket(b: string): boolean {
  // A bracket such as [BH4] or [NH3] that matches SMILES_BRACKET without any SMILES-only marks.
  const m = /^([A-Z][a-z]?)(?:H\d?)?$/.exec(b);
  return !!m && ELEMENTS.has(m[1]!);
}

/** A spaced plus or one before the next formula separates terms. Keep a charge like Fe+2 intact.
 * Empty terms must reach the parser. Dropping one can certify a different reaction. */
export function species(side: string): string[] {
  if (!side.trim()) return [];
  return side.split(/\s+\+\s*|\+\s*(?=(?:\d+(?:\/\d+)?\s*)?[A-Z([])/).map(s => s.trim());
}

const NONE = (): Pick<Detected, "reactants" | "products"> => ({ reactants: [], products: [] });

/** §13.2 is sign first. Fe2+ is two Fe with charge +1, but readers may mean Fe+2.
 * Leave common polyatomic ions such as NH4+ and NO3- alone. This is a prompt,
 * never a rule for inferring valence or changing a formula before parsing it. */
function chargeChoices(word: string) {
  if (!/[2-9][+-]$/.test(word) || !/^[A-Z([][A-Za-z0-9[\]()·•]*[+-]$/.test(word)) return;
  const stem = word.slice(0, -2), sign = word.slice(-1), magnitude = word.at(-2)!;
  let i = stem.length;
  while (i && /[0-9]/.test(stem[i - 1]!)) i--;
  if (i < stem.length) {
    // SO42- can mean SO4-2. Splitting C6H12+ would leave a count of just 1.
    if (stem[i] === "0" || stem.slice(i) === "1") return;
  } else {
    const atom = stem.replace(/^\[\d+\]/, "");
    if (!ELEMENTS.has(atom) && !/^\[.+\]$/.test(stem)) return;
  }
  return { word, ion: stem + sign + magnitude, literal: word + "1", sign, magnitude };
}

const SUB = "₀₁₂₃₄₅₆₇₈₉", SUP = "⁰¹²³⁴⁵⁶⁷⁸⁹";
const ascii = (digits: string, from: string) => [...digits].map(c => from.indexOf(c)).join("");
/** ²⁻ and 2- both mean -2. A charge of one needs no number. */
const signFirst = (sign: string, n: string) => (/[⁺+]/.test(sign) ? "+" : "-") + (n === "1" ? "" : n);

/** Chemistry pasted from a page or a paper, in the characters the engine reads: plain digits, the charge sign first,
 * a middle dot before the water of a hydrate, no state labels. Undefined when that changes nothing.
 * This is an offer for the reader to accept. It never replaces the text that was typed. */
export function plainSpelling(input: string): string | undefined {
  const typed = input.trim();
  const marked = typed
    .replace(/[\u00ad\u200b-\u200d\u2060\ufeff]/g, "")
    .replace(/[\u00a0\u2000-\u200a\u202f]/g, " ")
    .replace(/\u2212/g, "-")
    .replace(/\s*\((?:s|l|g|aq)\)(?=$|[\s+=→⟶⇌⇄↔⇒⇔<-])/g, "")
    // An isotope label comes before its element, a charge after the group.
    .replace(/([⁰¹²³⁴-⁹]+)(?=[A-Z])/g, (_, n: string) => `[${ascii(n, SUP)}]`)
    .replace(/\^\{(\d+)\}(?=[A-Z])/g, "[$1]")
    .replace(/([⁰¹²³⁴-⁹]*)([⁺⁻])/g, (_, n: string, sign: string) => signFirst(sign, ascii(n, SUP)))
    .replace(/([⁰¹²³⁴-⁹]+)([+-])(?=$|[\s=→⟶⇌⇄↔⇒⇔<-]|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([]))/g, (_, n: string, sign: string) => signFirst(sign, ascii(n, SUP)))
    // SO₄2- lost only its superscript. The two kinds of digit keep the count and the charge apart.
    .replace(/([₀-₉])(\d)([+-])(?=$|[\s=→⟶⇌⇄↔⇒⇔<-]|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([]))/g, (_, count: string, n: string, sign: string) => count + signFirst(sign, n));
  // Joining the two kinds anywhere else would make a new count, such as 44 from SO₄42-.
  if (/[₀-₉]\d|\d[₀-₉]/.test(marked)) return;
  const plain = marked
    .replace(/[₀-₉]+/g, n => ascii(n, SUB))
    .replace(/_(?:(\d)|\{(\d+)\})/g, "$1$2")
    .replace(/\^(?:(\d*)([+-])|\{(\d*)([+-])\})(?=$|[\s=→⟶⇌⇄↔⇒⇔<-]|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([]))/g, (_, a: string, s: string, b: string, t: string) => signFirst(s ?? t, a ?? b))
    // "O2--->" may be a long arrow, so a run of minus signs before "->" is not read as a charge.
    .replace(/(?<=[A-Za-z\d)\]])([+-])\1+(?=$|[\s=→⟶⇌⇄↔⇒⇔<]|(?<!-)->)/g, (run, sign: string) => signFirst(sign, String(run.length)))
    .replace(/(?<=[A-Za-z\d)\]]) (\d)([+-])(?=$|[\s=→⟶⇌⇄↔⇒⇔<-]|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([]))/g, (_, n: string, sign: string) => signFirst(sign, n))
    .replace(/\s*[·•⋅∙]\s*(?:(\d+)\s+(?=[A-Z(]))?/g, (_, n?: string) => `·${n ?? ""}`)
    // A full stop, a star or a space can mean other things, so read them as the dot only before water.
    .replace(/(?<=[A-Za-z\d)\]])(?:\s*[.*]\s*(?=\d*H2O(?:$|\s))|\s+(?=\d+H2O(?:$|\s)))/g, "·");
  return plain && plain !== typed ? plain : undefined;
}

export function formulaReading(word: string) {
  const c = chargeChoices(word);
  if (c) return `${word} is read as ${c.literal} (charge ${c.sign}1). For charge ${c.sign}${c.magnitude}, write ${c.ion}.`;
}

function checkCharges(terms: Detected): Detected {
  const choices: string[] = [];
  let charge: Detected["charge"];
  for (const word of new Set([...terms.reactants, ...terms.products])) {
    const c = chargeChoices(word);
    if (!c) continue;
    charge ??= c;
    choices.push(`For ${word} use ${c.ion} or ${c.literal}.`);
  }
  if (!charge) return terms;
  return { ...terms, charge,
    note: "Write the charge sign first. Use +1 or -1 to keep the atom or group count. " + choices.join(" ") };
}

export function reactionTerms(reactants: string[], products: string[]): Detected {
  if (![...reactants, ...products].some(s => /^\d/.test(s)))
    return checkCharges({ kind: "reaction", reactants, products });
  // Once any coefficient is given, an omitted coefficient means exactly one.
  // A zero would silently drop a term in the net conservation calculation.
  const parse = (term: string) => /^([1-9]\d*(?:\/[1-9]\d*)?)?\s*([A-Z([]\S*)$/.exec(term);
  const left = reactants.map(parse), right = products.map(parse);
  if ([...left, ...right].some(t => !t)) return {
    kind: "reaction", reactants, products,
    note: "Give each term a formula and an optional positive whole number or fraction, such as 1/2 O2.",
  };
  return checkCharges({
    kind: "reaction", reactants: left.map(t => t![2]!), products: right.map(t => t![2]!),
    coefficients: { left: left.map(t => t![1] ?? "1"), right: right.map(t => t![1] ?? "1") },
  });
}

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
            : undefined;
    if (note) return { kind: "reaction", reactants, products, note };
    return reactionTerms(reactants, products);
  }

  // Species added up with no arrow are sent as one string, and refused; the hint says how to balance them. A word
  // such as "aspirin" (no formula looks like it, and SMILES has no bare a, e, i or u) is sent and refused too; the hint
  // says why first. Neither hint changes where the text goes.
  const note = /\s\+\s/.test(text)
    ? "Add -> and the products to balance this."
    : /^[A-Za-z][a-z' -]{3,}$/.test(text) && /[aeiu]/.test(text)
      ? "Names are not looked up. Paste a SMILES string or pick an example."
      : /^(?=.*h)(?=.*\d)[a-z\d]+$/.test(text)
        ? "Element symbols start with a capital letter, as in H2O."
        : undefined;
  const formula = (): Detected => ({ kind: "formula", ...NONE(), note });
  const smiles = (): Detected => ({ kind: "smiles", ...NONE(), note });
  const brackets = [...text.matchAll(/\[([^\[\]]*)\]/g)].map((m) => m[1]!);
  // [Cu(NH3)4]+2 has an outer charge. Leave a SMILES ring closure such as C1CC[CH2]-1 alone.
  const chargedComplex = /^\[[A-Z][A-Za-z0-9()[\]]*\][+-]\d*$/.test(text);
  if (/[·•]/.test(text) || /H/.test(outside) || brackets.some((b) => /^\d+$/.test(b)) ||
      /[^\]\s][+-]\d*$/.test(text) || chargedComplex)
    return formula();

  let aromatic = false;
  let inorganic = false;
  let groupCount = false;
  const symbols = new Set<string>();
  const open = new Map<string, number>();
  let atoms = 0, shortRing = false;
  for (let i = 0; i < outside.length; i++) {
    const c = outside[i]!;
    if (c >= "A" && c <= "Z") {
      const pair = c + (outside[i + 1] ?? "");
      const symbol = ELEMENTS.has(pair) ? pair : c;
      if (!ORGANIC.has(symbol)) inorganic = true;
      symbols.add(symbol);
      atoms++;
      i += symbol.length - 1;
    } else if (c >= "0" && c <= "9") {
      if (outside[i - 1] === ")" && (c >= "2" || (c === "1" && (outside[i + 1] ?? "") >= "0" && (outside[i + 1] ?? "") <= "9"))) {
        // OpenSMILES forbids a ring bond after ')'; a count >= 2 is a formula group multiplier.
        groupCount = true;
        while (i + 1 < outside.length && outside[i + 1]! >= "0" && outside[i + 1]! <= "9") i++;
        continue;
      }
      const start = open.get(c);
      if (start === undefined) open.set(c, atoms);
      else {
        if (atoms - start < 2) shortRing = true;
        open.delete(c); // A later ring can reuse the same number.
      }
    } else if (AROMATIC.has(c)) aromatic = true;
  }
  const hasFormulaBracket = brackets.some(isFormulaBracket);
  const hasSmilesBracket = brackets.some((b) => /[A-Za-z*]/.test(b) && !isFormulaBracket(b) && !isPlainElementBracket(b));
  const hasPlainBracket = brackets.some(isPlainElementBracket);
  // Bond and stereo marks, ring numbers past 9, dots between parts, SMILES-only bracket atoms and aromatic atoms stay SMILES.
  if (/[=#@/\\%.*:~$]/.test(outside) || hasSmilesBracket || aromatic) return smiles();
  if (hasFormulaBracket || inorganic) return formula();
  if (hasPlainBracket) return smiles();
  if (open.size || groupCount) return formula();
  // Only on a plain chain does token order establish adjacency. Keep explicit bonds and branches with SMILES.
  if (!/\d/.test(outside) || !/^(?:[A-Z][a-z]?\d*)+$/.test(outside)) return smiles();
  if (shortRing) return formula();
  if (symbols.size === atoms && !/[01]/.test(outside))
    return { ...formula(), note: "Reading the digits as counts. For a SMILES ring, show a bond as in C2-NO2." };
  return smiles();
}

/** The operation each kind is sent to, as the module exports it. */
export const OPERATION: Record<Exclude<Kind, "empty">, string> = {
  smiles: "fc_smiles",
  formula: "fc_formula + fc_admit",
  reaction: "fc_formula --balance",
};
const NAME: Record<Exclude<Kind, "empty">, string> = { smiles: "SMILES", formula: "a formula", reaction: "a reaction" };
export const CHECK_REACTION = "fc_formula --reaction";

/** The line under the input: what the text reads as, where it goes, and a hint when one helps. Fixed strings only. */
export function hintHtml(d: Detected) {
  if (d.kind === "empty") return "Type a SMILES string, a formula or a reaction.";
  if (d.charge) return "Reaction · choose explicit ion charges before checking the equation.";
  if (d.coefficients) return `Check supplied coefficients · <code>${CHECK_REACTION}</code> · omitted coefficients count as 1`;
  const line = `Reads as <b>${NAME[d.kind]}</b> · sent to <code>${OPERATION[d.kind]}</code>`;
  return d.note ? `${line}<span class="cx-note">${d.note}</span>` : line;
}
