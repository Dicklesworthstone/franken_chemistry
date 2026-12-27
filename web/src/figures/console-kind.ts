/**
 * What the engine console was given: a SMILES string, a molecular formula or a reaction. The console names the
 * operation from the text alone, before any Rust runs, so the choice is visible while typing and costs nothing.
 *
 * The rules, in order (the page lists the same ones under the examples):
 * - A reaction has "->", "→", "⟶", "=>", "⇒", "⇌", "⇄", "↔", "⇔" (so also "<->" and "<=>"), or an "=" with a space beside it or with a "+"
 *   outside square brackets (SMILES has neither, so "O=C=O" stays a molecule).
 * - A formula has something SMILES cannot: a middle dot (CuSO4·5H2O), an isotope label such as [2], an H outside
 *   brackets, a trailing charge (Fe+2, MnO4-), or a trailing state label on a formula stem (CO(g), NO(g), C(s)).
 * - SMILES has any of = # @ / \ % . * : ~ $, a single-atom bracket atom, or an aromatic atom.
 * - A coordination-complex bracket group ([Fe(CN)6], [Pt(NH3)2Cl2], [PtCl4], [PF6]), a symbol SMILES writes only in
 *   brackets (Na, Cu, Na[BH4]), a group multiplier after ) (N(CF3)3, (NO2)2), or a digit with no partner (the 2 of
 *   CO2) makes a formula.
 * - On a plain chain, a ring cannot close on the same atom or its neighbour. For ambiguous counts such as C2NO2,
 *   prefer a formula when each symbol occurs once and the digits exclude 0 and 1. An explicit bond selects SMILES,
 *   including a ring-closing single bond (C1CC-1, C2CCC-2, [CH2]1[CH2][CH2]-1), with a note naming the ion spelling
 *   whenever a valid formula overlaps it.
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
  charge?: {
    word: string;
    ion: string;
    literal: string;
    sign: string;
    magnitude: string;
    /** One-based position in a dot-separated adduct, including the first component. */
    part?: number;
  };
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
const ARROW = /(?:<=>|<->|->|=>|→|⟶|⇌|⇄|↔|⇒|⇔)/;
/** A phase-state label at the end of a single species, or before a reaction separator. */
const STATE_LABEL = /(?<!\s)\s*\((?:s|l|g|aq)\)$/;
const STATE_LABEL_RE = /(?<!\s)\s*\((?:s|l|g|aq)\)(?=$|\s*(?:[=→⟶⇌⇄↔⇒⇔]|<[-=]>|->|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([⁰¹²³⁴-⁹^])))/g;
/** Formula-only scripts that OpenSMILES never uses: Unicode sub/superscripts and LaTeX count/charge/isotope scripts. */
const FORMULA_SCRIPT = /[₀-₉⁰¹²³⁴-⁹⁺⁻]|_(?:\d|\{\d+\})|\^\{(?:\d+|\d*[+-]|[+-]\d+)\}|\^(?:\d*[+-]|[+-]\d+)/;
/** OpenSMILES bracket atom: at most one symbol with optional isotope, chirality, H count, charge and atom class. */
const SMILES_BRACKET = /^(?:\d{1,3})?(?:\*|(?:se|as|[bcnops]|[A-Z][a-z]?)(?:@(?:@|TH[12]|AL[12]|SP[1-3]|TB\d\d?|OH\d\d?)?)?(?:H\d?)?(?:[+-]\d*|\+\++|--+)?(?::\d+)?)$/;

function isFormulaBracket(b: string): boolean {
  // Coordination groups like [Fe(CN)6], [Fe(CO)5], [Pt(NH3)2Cl2], [PtCl4], [PF6], [Co[NH3]6] contain only formula
  // characters, start with an uppercase element or group opener, and cannot be a single OpenSMILES bracket atom.
  return /^[A-Z([]/.test(b) && /^(?:[A-Z][a-z]?|[0-9()[\]])+$/.test(b) && /[A-Z]/.test(b) && !SMILES_BRACKET.test(b);
}

function isPlainElementBracket(b: string): boolean {
  // A bracket such as [BH4] or [NH3] that matches SMILES_BRACKET without any SMILES-only marks.
  const m = /^([A-Z][a-z]?)(?:H\d?)?$/.exec(b);
  return !!m && ELEMENTS.has(m[1]!);
}

const ringEdge = (a: number, b: number) => a < b ? `${a}:${b}` : `${b}:${a}`;

/** Single lexical scan of a species stem (without a terminal `-<digit>`), shared by classification and ring checks. */
function scanStem(stem: string) {
  let outside = "";
  const brackets: string[] = [];
  let aromatic = false, inorganic = false, groupCount = false, shortRing = false;
  let canCloseRing = false, badParens = false, dot = false;
  const symbols = new Set<string>();
  const open = new Map<string, number>();
  const ringBonds = new Set<string>();
  const parents: number[] = [];
  let atoms = 0, prevAtom = 0, lastParent = 0;
  let junction = false;
  const pushAtom = (canJoin = true) => {
    junction = canJoin;
    lastParent = dot ? 0 : prevAtom;
    prevAtom = ++atoms;
    dot = false;
    canCloseRing = true;
  };
  for (let i = 0; i < stem.length; i++) {
    const c = stem[i]!;
    if (c === "[") {
      let depth = 1, end = i + 1;
      while (end < stem.length && depth > 0) {
        if (stem[end] === "[") depth++;
        else if (stem[end] === "]") depth--;
        end++;
      }
      if (depth !== 0) { outside += stem.slice(i); canCloseRing = false; break; }
      const raw = stem.slice(i, end);
      const inner = raw.slice(1, -1);
      if (inner.includes("[")) brackets.push(inner);
      for (const m of raw.matchAll(/\[([^\[\]]*)\]/g)) brackets.push(m[1]!);
      outside += " ";
      if (SMILES_BRACKET.test(inner)) pushAtom();
      else canCloseRing = false;
      i = end - 1;
    } else {
      outside += c;
      if (c >= "A" && c <= "Z") {
        const pair = c + (stem[i + 1] ?? "");
        const symbol = ELEMENTS.has(pair) ? pair : c;
        if (!ORGANIC.has(symbol)) inorganic = true;
        symbols.add(symbol);
        // Two closing bonds plus the incoming bond need a third neighbour.
        // A bare O or halogen cannot do that (e.g. the ion O3SC2SO3-2).
        pushAtom(!["O", "F", "Cl", "Br", "I"].includes(symbol));
        if (symbol.length === 2) outside += stem[++i]!;
      } else if ((c >= "0" && c <= "9") || (c === "%" && /^\d{2}$/.test(stem.slice(i + 1, i + 3)))) {
        canCloseRing = false;
        if (c !== "%" && outside[outside.length - 2] === ")" && (c >= "2" || (c === "1" && (stem[i + 1] ?? "") >= "0" && (stem[i + 1] ?? "") <= "9"))) {
          groupCount = true;
          while (i + 1 < stem.length && stem[i + 1]! >= "0" && stem[i + 1]! <= "9") outside += stem[++i]!;
          continue;
        }
        // %10 names one ring. %01 and 1 name the same ring.
        let label = c;
        if (c === "%") {
          const digits = stem.slice(i + 1, i + 3);
          label = String(Number(digits));
          outside += digits;
          i += 2;
        }
        const start = open.get(label);
        if (start === undefined) open.set(label, prevAtom);
        else {
          const edge = ringEdge(start, prevAtom);
          if (prevAtom === start || lastParent === start || ringBonds.has(edge)) shortRing = true;
          ringBonds.add(edge);
          open.delete(label);
          canCloseRing = junction;
        }
      } else if (AROMATIC.has(c)) {
        aromatic = true;
        pushAtom();
      } else {
        canCloseRing = false;
        if (c === "(") { if (!prevAtom) badParens = true; parents.push(prevAtom); }
        else if (c === ")") { const p = parents.pop(); if (p === undefined) badParens = true; prevAtom = p ?? 0; }
        else if (c === ".") dot = true;
      }
    }
  }
  const hasIsotopeBracket = brackets.some((b) => /^\d+$/.test(b));
  const hasFormulaBracket = brackets.some(isFormulaBracket);
  const hasSmilesBracket = brackets.some((b) => /[A-Za-z*]/.test(b) && !isFormulaBracket(b) && !isPlainElementBracket(b));
  const hasPlainBracket = brackets.some(isPlainElementBracket);
  return {
    outside, aromatic, inorganic, groupCount, shortRing, symbols, open, ringBonds, atoms, prevAtom, lastParent,
    canCloseRing, junction, badParens: badParens || parents.length > 0, hasClosedRing: ringBonds.size > 0,
    hasIsotopeBracket, hasFormulaBracket, hasSmilesBracket, hasPlainBracket,
  };
}

// After a single bond each digit closes a separate ring, as in C1CC2CC-12.
const ringTail = (s: string) => /(?<=[^-\s])-(\d+)$/.exec(s);
function closesRings(scan: ReturnType<typeof scanStem>, stem: string, digits: string): boolean {
  if (!scan.canCloseRing || scan.open.size !== digits.length || (digits.length > 1 && !scan.junction) ||
      scan.badParens || scan.groupCount || scan.shortRing || scan.inorganic || scan.hasFormulaBracket ||
      scan.hasIsotopeBracket || /[·•]/.test(stem) || /H/.test(scan.outside) || FORMULA_SCRIPT.test(scan.outside)) return false;
  const starts = new Set<number>();
  for (const digit of digits) {
    const start = scan.open.get(digit);
    if (!start || start === scan.prevAtom || start === scan.lastParent || starts.has(start) ||
        scan.ringBonds.has(ringEdge(start, scan.prevAtom))) return false;
    starts.add(start);
  }
  return true;
}

/** Group the original formula without re-counting its elements. The final minus now follows a group,
 * so it cannot close a ring. Keep explicit SMILES bonds, isotope atoms and aromatic marks out of the hint. */
function ringIonSpelling(stem: string, digits: string): string | undefined {
  if (digits === "0" || !/^(?:[A-Z][a-z]?|[0-9()[\]])+$/.test(stem) || /\[\d|(?:^|\D)0/.test(stem)) return;
  if ([...stem.matchAll(/[A-Z][a-z]?/g)].some(m => !ELEMENTS.has(m[0]))) return;
  return `(${stem})-${digits}`;
}

/** A digitless formula whose elements are all in the SMILES organic subset and each appears once (CO, NO, C, COS). */
function isUniqueOrganicFormula(text: string): boolean {
  if (!text) return false;
  const seen = new Set<string>();
  for (let i = 0; i < text.length; ) {
    const c = text[i]!;
    if (c < "A" || c > "Z") return false;
    const pair = c + (text[i + 1] ?? "");
    const symbol = ELEMENTS.has(pair) ? pair : c;
    if (!ORGANIC.has(symbol) || seen.has(symbol)) return false;
    seen.add(symbol);
    i += symbol.length;
  }
  return seen.size > 0;
}

/** A spaced plus or a tight unspaced plus before the next term separates terms. Keep charges like H+ and Zn+2 intact.
 * Empty terms must reach the parser. Dropping one can certify a different reaction. */
export function species(side: string): string[] {
  if (!side.trim()) return [];
  return side.split(/(?<!\s)\s+\+\s*|\+(?=(?:\d+(?:\/\d+)?)?(?:[A-Z[]|\([A-Z([]))/).map(s => s.trim());
}

const NONE = (): Pick<Detected, "reactants" | "products"> => ({ reactants: [], products: [] });

function isWrappedGroup(stem: string): boolean {
  if (stem.length < 3 || (stem[0] !== "[" && stem[0] !== "(")) return false;
  const stack: string[] = [];
  for (let j = 0; j < stem.length; j++) {
    const c = stem[j]!;
    if (c === "(" || c === "[") stack.push(c === "(" ? ")" : "]");
    else if (c === ")" || c === "]") {
      if (stack.pop() !== c) return false;
      if (stack.length === 0) return j === stem.length - 1;
    }
  }
  return false;
}

/** §13.2 is sign first. Fe2+ is two Fe with charge +1, but readers may mean Fe+2.
 * Leave common polyatomic ions such as NH4+ and NO3- alone. This is a prompt,
 * never a rule for inferring valence or changing a formula before parsing it. */
function partCharge(word: string) {
  if (!/^[A-Z([][A-Za-z0-9[\]()]*[2-9][+-]$/.test(word)) return;
  const stem = word.slice(0, -2), sign = word.slice(-1), magnitude = word.at(-2)!;
  let i = stem.length;
  while (i && /[0-9]/.test(stem[i - 1]!)) i--;
  if (i < stem.length) {
    // SO42- can mean SO4-2. Splitting C6H12+ would leave a count of just 1.
    if (stem[i] === "0" || stem.slice(i) === "1") return;
  } else {
    const atom = stem.replace(/^\[\d+\]/, "");
    if (!ELEMENTS.has(atom) && !isWrappedGroup(stem)) return;
  }
  return { ion: stem + sign + magnitude, literal: word + "1", sign, magnitude };
}

function chargeChoices(word: string) {
  if (!/[2-9][+-](?:·|$)/.test(word)) return;
  // Each adduct part has its own charge, before its multiplicity is applied.
  // Resolve one occurrence at a time, replacing the entire species in the input.
  const parts = word.split("·");
  let pending: Detected["charge"];
  let offset = 0;
  for (const [i, part] of parts.entries()) {
    const unit = i === 0 ? part : part.replace(/^[1-9]\d*/, "");
    // Leave malformed or pasted parts to the engine and spelling offer first.
    if (!/^(?=[A-Z([])(?:[A-Z][a-z]?|[0-9()[\]])+(?:[+-]\d*)?$/.test(unit) || /\[0+\]/.test(unit)) return;
    const end = offset + part.length;
    const choice = !pending && partCharge(unit);
    if (choice) {
      const before = word.slice(0, end - unit.length), after = word.slice(end);
      pending = { word, sign: choice.sign, magnitude: choice.magnitude,
        ion: before + choice.ion + after, literal: before + choice.literal + after,
        ...(parts.length > 1 ? { part: i + 1 } : {}) };
    }
    offset = end + 1;
  }
  return pending;
}

const SUB = "₀₁₂₃₄₅₆₇₈₉", SUP = "⁰¹²³⁴⁵⁶⁷⁸⁹";
const ascii = (digits: string, from: string) => [...digits].map(c => from.indexOf(c)).join("");
/** ²⁻ and 2- both mean -2. A charge of one needs no number. */
const signFirst = (sign: string, n: string) => (/[⁺+]/.test(sign) ? "+" : "-") + (n === "1" ? "" : n);

/** Chemistry pasted from a page or a paper, in the characters the engine reads: plain digits, the charge sign first,
 * a middle dot before the water of a hydrate, no state labels. Undefined when that changes nothing, or when a
 * formula-only rewrite would hand an ambiguous spelling to SMILES. When stripping a state label leaves an unambiguous
 * bare organic formula (CO, NO, C), an explicit unit count (CO1, NO1, C1) keeps it in formula mode.
 * This is an offer for the reader to accept. It never replaces the text that was typed. */
export function plainSpelling(input: string): string | undefined {
  const typed = input.trim();
  const cleaned = typed
    .replace(/[\u00ad\u200b-\u200d\u2060\ufeff]/g, "")
    .replace(/[\u00a0\u2000-\u200a\u202f]/g, " ")
    .replace(/\u2212/g, "-");
  const marked = cleaned
    // Run ASCII repeated charges before state labels and superscripts so a newly emitted "+"
    // charge cannot fuse with an adjacent "+" reaction operator into "+2".
    // "O2--->" may be a long arrow, so a run of minus signs before "->" is not read as a charge.
    .replace(/(?<=[A-Za-z\d₀-₉)\]])([+-])\1+(?=$|[\s=→⟶⇌⇄↔⇒⇔<·•⋅∙]|(?<!-)->|\((?:s|l|g|aq)\)(?=$|[\s=→⟶⇌⇄↔⇒⇔<+]|->))/g, (run, sign: string) => signFirst(sign, String(run.length)))
    .replace(STATE_LABEL_RE, "")
    // An isotope label comes before its element, a charge after the group.
    .replace(/(?<![⁰¹²³⁴-⁹])([¹²³⁴-⁹][⁰¹²³⁴-⁹]*)(?=[A-Z])/g, (_, n: string) => `[${ascii(n, SUP)}]`)
    .replace(/\^\{([1-9]\d*)\}(?=[A-Z])/g, "[$1]")
    .replace(/(?<![⁰¹²³⁴-⁹⁺⁻])(?:([¹²³⁴-⁹][⁰¹²³⁴-⁹]*)([⁺⁻])|([⁺⁻])\3+|([⁺⁻])([¹²³⁴-⁹][⁰¹²³⁴-⁹]*)?)(?=$|[\s=→⟶⇌⇄↔⇒⇔<·•⋅∙]|->|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([⁰¹²³⁴-⁹^]))/g, (m, a?: string, b?: string, c?: string, d?: string, e?: string) => c ? signFirst(c, String(m.length)) : signFirst(b ?? d ?? "", ascii(a ?? e ?? "", SUP)))
    .replace(/(?<![⁰¹²³⁴-⁹])([¹²³⁴-⁹][⁰¹²³⁴-⁹]*)([+-])(?=$|[\s=→⟶⇌⇄↔⇒⇔<·•⋅∙]|->|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([⁰¹²³⁴-⁹^]))/g, (_, n: string, sign: string) => signFirst(sign, ascii(n, SUP)))
    // SO₄2- lost only its superscript. The two kinds of digit keep the count and the charge apart.
    .replace(/([₀-₉])([1-9])([+-])(?=$|[\s=→⟶⇌⇄↔⇒⇔<·•⋅∙]|->|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([⁰¹²³⁴-⁹^]))/g, (_, count: string, n: string, sign: string) => count + signFirst(sign, n));
  // Joining adjacent Unicode or LaTeX subscripts with plain digits would invent a new count (SO₄42-, H_22O, SO_42-).
  if (/[₀-₉]\d|\d[₀-₉]|[\d₀-₉]_|_(?:\d|\{\d+\})[\d₀-₉_]/.test(marked)) return;
  const normalized = marked
    .replace(/[₀-₉]+/g, n => ascii(n, SUB))
    .replace(/_(?:(\d)|\{(\d+)\})/g, "$1$2")
    .replace(/\^(?:((?:[1-9]\d*)?)([+-])|([+-])([1-9]\d*)|\{(?:((?:[1-9]\d*)?)([+-])|([+-])([1-9]\d*))\})(?=$|[\s=→⟶⇌⇄↔⇒⇔<·•⋅∙]|->|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([⁰¹²³⁴-⁹^]))/g, (_, a?: string, b?: string, c?: string, d?: string, e?: string, f?: string, g?: string, h?: string) => signFirst(b ?? c ?? f ?? g ?? "", a ?? d ?? e ?? h ?? ""))
    .replace(/(?<=[A-Za-z\d)\]]) ([1-9])([+-])(?=$|[\s=→⟶⇌⇄↔⇒⇔<·•⋅∙]|->|\+(?=\s*(?:\d+(?:\/\d+)?\s*)?[A-Z([⁰¹²³⁴-⁹^]))/g, (_, n: string, sign: string) => signFirst(sign, n))
    .replace(/(?<!\s)\s*[·•⋅∙]\s*(?:([1-9]\d*)\s+(?=[A-Z([]))?/g, (_, n?: string) => `·${n ?? ""}`)
    // A full stop or star can mean other things, so read them as the hydrate dot only before water.
    .replace(/(?<=[A-Za-z\d)\]][+-]?)\s*[.*]\s*(?=(?:[1-9]\d*)?H2O(?:$|\s))/g, "·");
  // A bare space before water is a hydrate separator only on a single formula.
  // Even without an arrow, "Cu++ 5H2O" could mean a charge followed by a plus.
  const plain = ARROW.test(normalized) || normalized.includes("=") || hasOutsidePlus(normalized)
    ? normalized
    : normalized.replace(/(?<=[A-Za-z\d)\]])\s+(?=\d+H2O(?:$|\s))/g, "·");
  if (!plain || plain === typed) return;
  // Formula-only rewrites (state labels, scripts, hydrate dots) must not turn a formula into a SMILES string
  // whose implicit hydrogens change the composition (CO(g) -> CO -> H4CO). Keep an explicit unit count when
  // the stem is an unambiguous organic formula (CO1, NO1, C1), preserve an unambiguous anion spelling when a
  // pasted anion overlaps a ring-closing single bond (C₂NO²⁻ -> (C2NO)-2), and withhold an offer otherwise.
  if (plain !== cleaned && detect(plain).kind === "smiles") {
    const tail = ringTail(plain);
    if (FORMULA_SCRIPT.test(cleaned) && tail) {
      const ion = ringIonSpelling(plain.slice(0, tail.index), tail[1]!);
      return ion && ion !== typed ? ion : undefined;
    }
    if (!isUniqueOrganicFormula(plain)) return;
    const explicit = `${plain}1`;
    return explicit !== typed ? explicit : undefined;
  }
  return plain;
}

export function formulaReading(word: string) {
  const c = chargeChoices(word);
  if (c?.part) return `Part ${c.part} of ${word} is read with charge ${c.sign}1 per unit (${c.literal}). For ${c.sign}${c.magnitude} per unit, write ${c.ion}.`;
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

// Check for a reaction separator only when '=' is otherwise ambiguous.
// Consume each bracket once, even while a long pasted group is incomplete.
function hasOutsidePlus(text: string) {
  let depth = 0;
  for (const c of text) {
    if (c === "[") depth++;
    else if (c === "]" && depth > 0) depth--;
    else if (c === "+" && depth === 0) return true;
  }
  return false;
}

export function detect(input: string): Detected {
  const text = input.trim();
  if (!text) return { kind: "empty", ...NONE() };

  const sides = ARROW.test(text)
    ? text.split(ARROW).map(s => s.trim())
    : text.includes("=") && (/\s=|=\s/.test(text) || hasOutsidePlus(text))
      ? text.split("=").map(s => s.trim())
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
  const state = STATE_LABEL.exec(text);
  if (state) {
    const stem = text.slice(0, state.index);
    // A trailing phase-state label is formula context, not an aromatic "(s)" or SMILES branch.
    if (isUniqueOrganicFormula(stem) || (stem && classifySingle(stem, note).kind === "formula"))
      return { kind: "formula", ...NONE(), note };
  }
  return classifySingle(text, note);
}

function classifySingle(text: string, note: string | undefined): Detected {
  const formula = (): Detected => ({ kind: "formula", ...NONE(), note });
  const smiles = (): Detected => ({ kind: "smiles", ...NONE(), note });
  if (/\S(?:[+\u2212]\d*|-)$/.test(text)) return formula();
  const tail = ringTail(text);
  const stem = tail ? text.slice(0, tail.index) : text;
  const scan = scanStem(stem);
  if (tail) {
    const digits = tail[1]!;
    if (closesRings(scan, stem, digits)) {
      const ion = ringIonSpelling(stem, digits);
      const bonds = digits.length === 1 ? "a SMILES ring bond" : "SMILES ring bonds";
      return {
        ...smiles(),
        note: note ?? (ion ? `Reading -${digits} as ${bonds}. For the ion formula, write ${ion}.` : undefined),
      };
    }
    // Keep malformed bracket-atom rings such as [CH2]1[CH2]-1 or C1CC[CH2]-2 in SMILES, not formula ions.
    if (digits.length > 1 || !stem.endsWith("]") || !scan.open.size) return formula();
  }
  if (/[·•]/.test(text) || /H/.test(scan.outside) || scan.hasIsotopeBracket) return formula();
  const { outside, aromatic, inorganic, groupCount, shortRing, symbols, open, atoms } = scan;
  // Bond and stereo marks, ring numbers past 9, dots between parts, SMILES-only bracket atoms and aromatic atoms stay SMILES.
  if (/[=#@/\\%.*:~$]/.test(outside) || scan.hasSmilesBracket || aromatic) return smiles();
  if (scan.hasFormulaBracket || inorganic || groupCount || FORMULA_SCRIPT.test(outside)) return formula();
  // In a grouped salt [NH4] contributes four hydrogens. Reading [NH4]CN as a chain silently adds four more.
  // Keep explicit bonds, charges, dot-separated ions and closed SMILES rings such as [NH4]C1CC1 in SMILES.
  if (/^\[NH4\]\d*[A-Z(]/.test(text) && (open.size || shortRing || !scan.hasClosedRing)) return formula();
  // A phosphonium salt can have counts that cannot close a ring. A plain
  // chain such as [PH4]CN is also a real molecule with implicit hydrogens.
  if (/^\[PH4\]\d*(?:[A-Z][a-z]?\d*)+$/.test(text)) {
    if (open.size || shortRing) return formula();
    if (!scan.hasClosedRing)
      return { ...smiles(), note: note ?? "Reading [PH4] as a bonded atom. For the formula, write (PH4) in its place." };
  }
  if (scan.hasPlainBracket) return smiles();
  if (open.size) return formula();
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
