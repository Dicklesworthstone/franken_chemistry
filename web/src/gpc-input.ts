/** The two editable GPC inputs use the installed fchem-polymer bridge. */
import { decodeDocument, fileLimit } from "./batch-input";
import { cmp, minus, over, plus, reduced, text, times, type Fraction } from "./batch-math";
import type { Answer, Engine } from "./figures/engine";
import { exactOf } from "./figures/shared";

function invalid(reason: string, next: string, code = "FCHEM-IO-MWD-INVALID"): Answer {
  const json = { schema: "fchem.refusal.v1", ok: false, code, reason, next_actions: [next] };
  return { status: 2, line: JSON.stringify(json), json };
}

// The bridge reads unsigned decimals with at most 12 places. A common scale
// keeps a cutoff on a slice exact, including values that round to one double.
const scale = 10n ** 12n;
const maxU128 = (1n << 128n) - 1n;
const maxI128 = (1n << 127n) - 1n;
function scaled(word: string): bigint {
  const [whole, fraction = ""] = word.split(".");
  return BigInt(whole + fraction.padEnd(12, "0"));
}

/** Match native `fchem polymer mwd --below-g-mol` (`polymer.rs` + `exact.rs`):
 * enforce at most 12 decimal places and 256 bytes, then trim trailing fractional
 * zeros before checking the u128 decimal accumulator and reduced i128 bounds. */
function parseCutoff(word: string): bigint | null {
  if (word.length > 256 || !/^\d+(?:\.\d{0,12})?$/.test(word)) return null;
  const [whole = "", rawFraction = ""] = word.split(".");
  const fraction = rawFraction.replace(/0+$/, "");
  const digits = BigInt(whole + fraction);
  if (!fraction) {
    if (digits > maxI128) return null;
  } else {
    if (digits > maxU128) return null;
    const [num, den] = reduced([digits, 10n ** BigInt(fraction.length)]);
    if (num > maxI128 || den > maxI128) return null;
  }
  const value = scaled(word);
  return value < 10n * scale ? null : value;
}

export function gpcCutoff(word: string): bigint | Answer {
  return parseCutoff(word) ?? invalid("Enter a cutoff of at least 10 g/mol as a decimal with up to 12 places.",
    "Enter cutoffs in g/mol even for a trace in kDa. For 2 kDa use 2000.");
}

function mn(answer: Answer): Fraction {
  const q = answer.json.mn as { lo: string; hi: string };
  if (answer.json.unit !== "g/mol" || q.lo !== q.hi || typeof q.lo !== "string")
    throw Error("Expected a single exact Mn in g/mol.");
  const mass = exactOf(q.lo);
  if (mass[0] <= 0n) throw Error("Expected a positive Mn.");
  return mass;
}

// The pinned bridge takes g/mol. Change only declared slice masses before
// it validates the trace. The original text remains available for export.
function header(source: string) {
  return source.split("\n", 1)[0]!.match(/\P{White_Space}+/gu) ?? [];
}

/** Shown beside a successful result, including when the legacy unit was implicit. */
export function gpcInputUnit(source: string) {
  return header(source)[1] ?? "g/mol (default)";
}

function inGrams(source: string): string | Answer {
  const [basis, unit, extra] = header(source);
  if (unit === undefined) return source;
  if ((basis !== "number" && basis !== "weight") || extra !== undefined ||
      (unit !== "g/mol" && unit !== "kg/mol" && unit !== "kDa"))
    return invalid("Unrecognized GPC header.", "Use number or weight followed by one slice unit (g/mol, kDa or kg/mol).");
  const lines = source.split("\n");
  lines[0] = basis;
  if (unit !== "g/mol") {
    for (let i = 2; i < lines.length; i++) {
      const fields = lines[i]!.match(/\P{White_Space}+/gu);
      if (!fields) continue;
      const [mass, amount] = fields;
      if (fields.length !== 2 || !mass || !amount || mass.length > 256 || !/^\d+(?:\.\d{0,12})?$/.test(mass))
        return invalid("Expected one molar mass and amount on line " + (i + 1) + ".",
          "Use ordinary decimals with at most 12 places. Put the slice unit on line 1 only.");
      const grams = scaled(mass) * 1000n;
      if (grams > maxI128 && reduced([grams, scale])[0] > maxI128)
        return invalid(`The converted mass on line ${i + 1} exceeds the exact arithmetic limit.`,
          "Check the declared unit and slice mass.", "FCHEM-NUM-OVERFLOW");
      lines[i] = decimalAt(grams) + " " + amount;
    }
  }
  return lines.join("\n");
}

type Slice = { mass: bigint; amount: bigint };

function read(engine: Pick<Engine, "mwd">, source: string, cutoff?: string, points?: Slice[]): Answer {
  try {
    if (source.length > fileLimit || decodeDocument(new TextEncoder().encode(source)) !== source)
      throw Error("Invalid GPC document.");
  } catch {
    return invalid("Expected nonempty UTF-8 text up to 256 KiB.", "Use plain text without NUL or field separators.");
  }
  const grams = inGrams(source);
  if (typeof grams !== "string") return grams;
  const answer = engine.mwd(grams);
  // Keep the bridge's decision and normalized mass. Its unit guess is for raw g/mol input only.
  if (answer.status !== 0 && answer.json.code === "FCHEM-IO-MWD-INVALID") {
    const guess = " (likely kDa entered for g/mol)";
    const { reason } = answer.json;
    const unit = header(source)[1];
    if ((unit === "kDa" || unit === "kg/mol") && typeof reason === "string" && reason.endsWith(guess))
      return invalid(reason.slice(0, -guess.length),
        "Check the source trace. The declared slice unit has already been converted to g/mol.");
  }
  // The pinned engine checks calibration, the mass floor and slice validity.
  // Read the rows again only when a cutoff or a comparison needs them.
  if (answer.status !== 0 || (!points && cutoff === undefined)) return answer;
  const { calibration, basis } = answer.json;
  if (typeof calibration !== "string" || !calibration || (basis !== "weight" && basis !== "number"))
    throw Error("The GPC response omitted its calibration or basis.");

  const threshold = cutoff === undefined ? undefined : gpcCutoff(cutoff);
  if (typeof threshold === "object") return threshold;
  const lines = grams.split(/\r?\n/);
  let slices = 0, end = 2;
  let total = 0n, lower = 0n;
  for (let i = 2; i < lines.length; i++) {
    // Match Rust split_whitespace (including U+0085). The module has checked
    // each decimal and the strict mass ordering, including zero amounts.
    const fields = lines[i]!.match(/\P{White_Space}+/gu);
    if (!fields) continue;
    const [mass, amount] = fields;
    if (fields.length !== 2 || !mass || !amount) throw Error("Cannot locate the GPC slice.");
    slices++;
    const m = scaled(mass);
    const a = scaled(amount);
    if (a) points?.push({ mass: m, amount: a });
    if (threshold === undefined) continue;
    total += a;
    if (m < threshold) {
      lower += a;
      end = i + 1;
    }
  }
  if (slices !== answer.json.slices) throw Error("Slice count differs from the engine response.");
  if (threshold === undefined) return answer;
  if (total <= 0n) throw Error("Missing positive amount in a successful GPC response.");

  // Mn = mass / number of chains. One more call on the positive prefix gives
  // the other fraction without fitting a distribution or rounding a mass.
  let number: Fraction = [lower, total], mass = number;
  if (lower > 0n && lower < total) {
    const prefix = engine.mwd(lines.slice(0, end).join("\n"));
    if (prefix.status !== 0) return prefix;
    const ratio = over(mn(prefix), mn(answer));
    if (basis === "number") mass = times(number, ratio);
    else number = over(mass, ratio);
  }
  const below = { cutoff_g_mol: text([threshold, scale]), number_fraction: text(number), mass_fraction: text(mass) };
  const json = { ...answer.json, below };
  return { status: 0, json, line: JSON.stringify(json) };
}

/** Keep the engine-checked slices for the comparison. The Answer stays usable on its own. */
export function inspectGpc(engine: Pick<Engine, "mwd">, source: string, cutoff?: string) {
  const points: Slice[] = [];
  const answer = read(engine, source, cutoff, points);
  // A cutoff can fail after all the rows were collected. Only publish points for a usable trace.
  return { answer, points: answer.status === 0 ? points : [] };
}

type Trace = ReturnType<typeof inspectGpc>;
type Shares = { number: Fraction; mass: Fraction };
export type GpcStep = { cutoff: string; number: Fraction; mass: Fraction };
export type GpcLead = { cutoff_g_mol: string; first_fraction: string; second_fraction: string; gap: string };
export type GpcOrder = {
  order: "equal" | "first_never_lower" | "second_never_lower" | "crosses";
  first_leads?: GpcLead;
  second_leads?: GpcLead;
};

function cursor({ answer, points }: Trace) {
  const mean = mn(answer);
  const total = points.reduce((sum, p) => sum + p.amount, 0n);
  const shares: Shares = { number: [0n, 1n], mass: [0n, 1n] };
  let i = 0;
  function advance(limit: bigint) {
    const p = points[i];
    if (!p || p.mass !== limit) return;
    // A number fraction f carries mass fraction f M / Mn. For weight
    // input invert that identity. Neither basis needs a fitted curve.
    const f: Fraction = [p.amount, total];
    const ratio = over([p.mass, scale], mean);
    const byNumber = answer.json.basis === "number";
    shares.number = reduced(plus(shares.number, byNumber ? f : over(f, ratio)));
    shares.mass = reduced(plus(shares.mass, byNumber ? times(f, ratio) : f));
    i++;
    if (i === points.length && (cmp(shares.number, [1n, 1n]) || cmp(shares.mass, [1n, 1n])))
      throw Error("GPC amounts disagree with the engine's Mn.");
  }
  return { shares, next: () => points[i]?.mass, advance };
}

function ranking() {
  type Lead = { cutoff: bigint; a: Fraction; b: Fraction; gap: Fraction };
  let first: Lead | undefined, second: Lead | undefined;
  function visit(cutoff: bigint, a: Fraction, b: Fraction): Fraction {
    const delta = minus(a, b);
    if (delta[0] > 0n && (!first || cmp(delta, first.gap) > 0n)) first = { cutoff, a, b, gap: delta };
    if (delta[0] < 0n) {
      const gap = minus(b, a);
      if (!second || cmp(gap, second.gap) > 0n) second = { cutoff, a, b, gap };
    }
    return delta;
  }
  function lead({ cutoff, a, b, gap }: Lead): GpcLead {
    return { cutoff_g_mol: text([cutoff, scale]), first_fraction: text(a), second_fraction: text(b), gap: text(gap) };
  }
  function result(): GpcOrder {
    const order = first && second ? "crosses" : first ? "first_never_lower" : second ? "second_never_lower" : "equal";
    return { order, ...(first && { first_leads: lead(first) }), ...(second && { second_leads: lead(second) }) };
  }
  return { result, visit };
}

/** The browser needs decimal cutoffs it can put back in the input verbatim. */
export function cutoffText(ratio: string) {
  const [n, d] = exactOf(ratio);
  if (n * scale % d) throw Error("Expected a decimal slice mass.");
  return decimalAt(n * scale / d);
}

function decimalAt(m: bigint) {
  const tail = String(m % scale).padStart(12, "0").replace(/0+$/, "");
  return String(m / scale) + (tail ? "." + tail : "");
}

type Pair = { answer: Answer; sweep?: { number: GpcOrder; mass: GpcOrder; steps: GpcStep[] } };
export function compareGpc(a: Trace, b: Trace): Pair {
  if (a.answer.status) return { answer: a.answer };
  if (b.answer.status) {
    const json = { ...b.answer.json, reason: "Second trace: " + b.answer.json.reason };
    return { answer: { status: b.answer.status, json, line: JSON.stringify(json) } };
  }
  if (a.answer.json.calibration !== b.answer.json.calibration)
    return { answer: invalid("Cannot compare traces with different calibration standards.", "Check the two names and sources.") };
  const first = cursor(a), second = cursor(b);
  const number = ranking(), mass = ranking(), steps: GpcStep[] = [];
  // On (u,v] the strict shares are constant. Visit v before adding
  // either slice at v. Keep earlier witnesses when the largest gaps tie.
  for (;;) {
    const x = first.next(), y = second.next();
    const v = x === undefined ? y : y === undefined || x < y ? x : y;
    if (v === undefined) break;
    steps.push({
      cutoff: decimalAt(v),
      number: number.visit(v, first.shares.number, second.shares.number),
      mass: mass.visit(v, first.shares.mass, second.shares.mass),
    });
    first.advance(v);
    second.advance(v);
  }
  const { basis, calibration, slices, mn, mw, dispersity, unit, below } = b.answer.json;
  const other = { basis, calibration, slices, mn, mw, dispersity, unit, ...(below ? { below } : {}) };
  const ranks = { number: number.result(), mass: mass.result() };
  const comparison = { second: other, ...ranks };
  const json = { ...a.answer.json, comparison };
  return { answer: { status: 0, json, line: JSON.stringify(json) }, sweep: { ...ranks, steps } };
}

export function readGpc(engine: Pick<Engine, "mwd">, source: string, cutoff?: string, against?: string): Answer {
  if (against === undefined) return read(engine, source, cutoff);
  const a = inspectGpc(engine, source, cutoff);
  if (a.answer.status) return a.answer;
  return compareGpc(a, inspectGpc(engine, against, cutoff)).answer;
}
