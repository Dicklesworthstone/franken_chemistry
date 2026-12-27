/**
 * The engine console's answers: the input goes to the operation its kind names, and the JSON the Rust returns becomes
 * a card in the molecule and balance figures' style. The same code runs at build time (for the page's first paint)
 * and in the browser, where only the engine call itself is timed.
 */
import { highlight } from "../highlight";
import { escape } from "../html";
import { CHECK_REACTION, detect, formulaReading, OPERATION, plainSpelling, type Kind } from "./console-kind";
import type { Answer, Engine } from "./engine";
import { receiptHtml } from "./receipt";
import { balanceHtml, enclosureText, formulaHtml, hill as plain, hillHtml, hydrogenCount, ivRange, MOLECULES, shortId, verdictOpen } from "./shared";

type Json = Record<string, any>;
type Calls = Pick<Engine, "smiles" | "formula" | "admit" | "lastMicros">;

const smilesOf = (id: string) => MOLECULES.find((m) => m.id === id)!.smiles;
/** The examples, in the order they are offered. `refuses` marks the ones the engine is meant to turn down. */
export const PRESETS: { label: string; input: string; refuses?: boolean }[] = [
  { label: "Aspirin", input: "CC(=O)Oc1ccccc1C(=O)O" },
  { label: "Caffeine", input: smilesOf("caffeine") },
  { label: "Ibuprofen", input: "CC(C)Cc1ccc(cc1)C(C)C(=O)O" },
  { label: "2,4-TDI", input: smilesOf("tdi") },
  { label: "HDI", input: "O=C=NCCCCCCN=C=O" },
  { label: "Copper sulfate pentahydrate", input: "CuSO4·5H2O" },
  { label: "Octane combustion", input: "C8H18 + O2 -> CO2 + H2O" },
  { label: "Permanganate and iron(II)", input: "MnO4- + Fe+2 + H+ -> Mn+2 + Fe+3 + H2O" },
  { label: "Glucose fermentation", input: "C6H12O6 = C2H5OH + CO2" },
  { label: "Aspirin with a stray !", input: "CC(=O)Oc1ccccc1C(=O)O!", refuses: true },
  { label: "Two reactions in one", input: "H2 + O2 -> H2O + H2O2", refuses: true },
  { label: "Check a fractional balance", input: "H2 + 1/2 O2 -> H2O" },
];

export interface Reply {
  kind: Kind;
  ok: boolean;
  /** The result card. */
  html: string;
  /** The JSON lines the Rust returned, coloured, each under the call that returned it. */
  raw: string;
  /** One sentence for screen readers. */
  say: string;
  /** Milliseconds spent in the engine calls, or null when none was made. */
  ms: number | null;
  calls: number;
  /** The main answer, parsed. */
  json?: Json;
  /** For a refused input: the same chemistry in characters the engine reads. The reader decides whether to use it. */
  offer?: string;
}

const row = (dt: string, dd: string, cls = "") => `<div><dt>${dt}</dt><dd${cls ? ` class="${cls}"` : ""}>${dd}</dd></div>`;
const head = (chip: string, cls: "verified" | "refused", j: Json) => `${verdictOpen(j)}<span class="cs ${cls}">${chip}</span></div>`;
const block = (call: string, line: string) => `<p class="cx-call"><code>${escape(call)}</code></p><pre>${highlight(line, "json")}</pre>`;
const fractions = (lo: string, hi: string) => `<code>${escape(lo)}</code> <span class="cx-to">to</span> <code>${escape(hi)}</code>`;

/** The text with the byte the engine pointed at picked out. */
function pointAt(text: string, byte: number) {
  const bytes = new TextEncoder().encode(text);
  const decode = (b: Uint8Array) => new TextDecoder().decode(b);
  const before = decode(bytes.slice(0, byte));
  const rest = decode(bytes.slice(byte));
  const at = [...rest][0] ?? " ";
  return `<p class="cx-at"><code>${escape(before)}<mark>${escape(at)}</mark>${escape(rest.slice(at.length))}</code><span>byte ${byte}</span></p>`;
}

function refusal(j: Json, text: string, byte?: number) {
  const next = (j.next_actions as string[] | undefined)?.[0];
  return `${head("Refused, not repaired", "refused", j)}${byte !== undefined ? pointAt(text, byte) : ""}<div class="refusal-card"><code class="rc">${escape(String(j.code ?? "refused"))}</code><p>${escape(String(j.reason ?? ""))}</p>${next ? `<p class="next"><b>Next:</b> ${escape(next)}</p>` : ""}</div>`;
}

function stereo(list: Json[]) {
  const open = list.filter((s) => s.state === "unspecified");
  const stated = list.filter((s) => s.state === "specified");
  const one = (s: Json[]) => s.length === 1;
  const name = (s: Json[]) =>
    s.every((x) => x.kind === "tetrahedral")
      ? `stereocentre${one(s) ? "" : "s"}`
      : s.every((x) => x.kind === "double-bond")
        ? `double bond${one(s) ? "" : "s"}`
        : "stereo elements";
  if (!list.length) return { text: "none in this structure", warn: false };
  const parts = [stated.length ? `${stated.length} ${name(stated)} stated` : "", open.length ? `${open.length} ${name(open)} left unstated, flagged and not guessed` : ""];
  return { text: parts.filter(Boolean).join(" · "), warn: open.length > 0 };
}

function smilesCard(j: Json) {
  const hydrogens = hydrogenCount(j.atoms);
  const sizes = j.ring_sizes as number[];
  const rings = sizes.length ? `${sizes.length} ring${sizes.length === 1 ? "" : "s"} (${sizes.join(", ")}-membered)` : "no rings";
  const st = stereo(j.stereo as Json[]);
  const mm = j.molar_mass as Json | null;
  return `${head("Canonical identity", "verified", j)}<p class="mol-formula">${hillHtml(j.formula)}</p><dl class="mol-facts">${row(
    "MoleculeId",
    `<code class="mol-id cx-id">${escape(j.molecule_id)}</code>`,
  )}${row("Canonical SMILES", `<code>${escape(j.canonical)}</code>`)}${
    mm ? row("Molar mass", `<span class="mol-mm">${ivRange(mm.lo, mm.hi, 4)}<span> g/mol</span></span>`) + row("Bounds as fractions", fractions(mm.lo, mm.hi), "cx-frac") : ""
  }${row("Stereo", st.text, st.warn ? "warn" : "")}${row("Atoms", `${j.heavy_atoms} heavy, ${hydrogens} hydrogen, ${rings}`)}</dl>`;
}

function formulaCard(text: string, f: Json, m: Answer | undefined) {
  const atoms = (f.atoms as Json[]).map((a) => `${a.isotope ? `<sup>${escape(String(a.isotope))}</sup>` : ""}${escape(a.symbol)}&thinsp;${escape(a.count)}`).join(" · ");
  const mj = m?.json as Json | undefined;
  let mass = "";
  if (mj?.ok) {
    const [table, hash = ""] = String(mj.table ?? "").split("@");
    mass =
      row("Molar mass", `<span class="mol-mm">${ivRange(mj.recomputed.exact_lo, mj.recomputed.exact_hi, 4)}<span> g/mol</span></span>`) +
      row("Bounds as fractions", fractions(mj.recomputed.exact_lo, mj.recomputed.exact_hi), "cx-frac") +
      row("Atomic weights", `${escape(table!)} <code class="mol-id">@${escape(hash.slice(0, 12))}…</code>`) +
      row("K-VER admission", `<span class="cs verified">${escape(String(mj.colour))}</span> <code class="mol-id" title="${escape(mj.receipt)}">${escape(shortId(mj.receipt))}</code>`);
  } else if (mj) {
    mass = row("Molar mass", `<code class="rc">${escape(String(mj.code))}</code> ${escape(String(mj.reason ?? ""))}`, "warn");
  }
  return `${head("Composition", "verified", f)}<p class="mol-formula">${formulaHtml(text)}</p><dl class="mol-facts">${row(
    "Canonical",
    `<code>${escape(f.canonical)}</code>`,
  )}${row("Atoms", atoms)}${row("Charge", escape(/^[1-9]/.test(String(f.charge)) ? "+" + f.charge : String(f.charge)))}${mass}</dl>${mj ? receiptHtml(mj) : ""}`;
}

/**
 * Sends the text to the operation its kind names and renders what comes back. `clock` times the engine calls and
 * nothing else: not the detection, not the rendering, and not the ledger's recount of each species.
 */
export function ask(e: Calls, input: string, clock: () => number = () => performance.now()): Reply {
  const reply = answer(e, input, clock);
  const offer = reply.ok || reply.kind === "empty" ? undefined : plainSpelling(input);
  if (!offer) return reply;
  // Offer only what the engine can read, without crossing from a formula or reaction into SMILES.
  // It may still refuse the chemistry, and then the reader sees that reason.
  const offered = detect(offer);
  if ((reply.kind === "formula" || reply.kind === "reaction") && offered.kind !== reply.kind) return reply;
  if (offered.kind === "reaction" && offered.charge) {
    // Parse every stripped species token without running --balance or --reaction.
    if ([...new Set([...offered.reactants, ...offered.products])].some((w) => e.formula([w]).status !== 0)) return reply;
    return { ...reply, offer, say: `${reply.say} You can use the plain spelling ${offer}.` };
  }
  const next = answer(e, offer, clock);
  if (!next.ok && (!next.json || /-SYNTAX$/.test(String(next.json.code)) || next.json.code === "FCHEM-ID-UNKNOWN-ELEMENT")) return reply;
  return { ...reply, offer, say: `${reply.say} You can use the plain spelling ${offer}.` };
}

function answer(e: Calls, input: string, clock: () => number): Reply {
  const text = input.trim();
  const d = detect(text);
  if (d.kind === "empty")
    return { kind: "empty", ok: false, html: `<p class="cx-empty">Type a SMILES string, a formula or a reaction, or pick an example.</p>`, raw: "", say: "", ms: null, calls: 0 };

  if (d.kind === "reaction") {
    if (d.note)
      return { kind: "reaction", ok: false, html: `<p class="cx-empty">${escape(d.note)}</p>`, raw: "", say: d.note, ms: null, calls: 0 };
    let ms = 0;
    let balance: Answer | undefined;
    // balanceHtml asks for the balance, then recounts every species for its ledger; only the balance is timed.
    const timed = {
      formula(args: string[]) {
        if (balance) return e.formula(args);
        const t0 = clock();
        balance = e.formula(args);
        ms = clock() - t0;
        return balance;
      },
      get lastMicros() {
        return e.lastMicros;
      },
    };
    const r = balanceHtml(timed, d.reactants, d.products, true, d.coefficients);
    const j = balance!.json as Json;
    const terms = (names: string[], list: Json[] | undefined) =>
      names.map((n, i) => `${list?.[i]?.coefficient === "1" ? "" : `${list?.[i]?.coefficient} `}${n}`).join(" + ");
    return {
      kind: "reaction",
      ok: r.ok,
      html: r.html,
      raw: block(d.coefficients ? CHECK_REACTION : OPERATION.reaction, r.line),
      say: !r.ok ? `Refused with ${j.code ?? "no code"}.` : d.coefficients
        ? "The supplied coefficients conserve atoms and net charge."
        : `Balanced: ${terms(d.reactants, j.reactants)} → ${terms(d.products, j.products)}.`,
      ms,
      calls: 1,
      json: j,
    };
  }

  if (d.kind === "formula") {
    const t0 = clock();
    const f = e.formula([text]);
    const m = f.status === 0 && !/[\r\n]/.test(text) ? e.admit(`formula ${text}\nunit g/mol\nsubmit honest`) : undefined;
    const ms = clock() - t0;
    const fj = f.json as Json;
    const byte = Number(String(fj.reason ?? "").match(/byte (\d+)/)?.[1] ?? NaN);
    const mj = m?.json as Json | undefined;
    const reading = f.status === 0 ? formulaReading(text) : undefined;
    return {
      kind: "formula",
      ok: f.status === 0,
      html: f.status === 0 ? (reading ? `<p class="cx-note">${escape(reading)}</p>` : "") + formulaCard(text, fj, m)
        : refusal(fj, text, Number.isNaN(byte) ? undefined : byte),
      raw: block("fc_formula", f.line) + (m ? block("fc_admit", m.line) : ""),
      say: reading ?? (f.status !== 0
          ? `Refused with ${fj.code ?? "no code"}.`
          : mj?.ok
            ? `${text}: molar mass ${enclosureText(mj.recomputed.lo, mj.recomputed.hi)} g/mol.`
            : `${text}: composition ${fj.canonical}, molar mass refused with ${mj?.code ?? "no code"}.`),
      ms,
      calls: m ? 2 : 1,
      json: fj,
    };
  }

  const t0 = clock();
  const a = e.smiles(input);
  const ms = clock() - t0;
  const j = a.json as Json;
  return {
    kind: "smiles",
    ok: a.status === 0,
    html: a.status === 0 ? smilesCard(j) : refusal(j, input, typeof j.offset === "number" ? j.offset : undefined),
    raw: block(OPERATION.smiles, a.line),
    say: a.status === 0 ? `Read as SMILES: ${plain(j.formula)}, MoleculeId ${shortId(j.molecule_id)}.` : `Refused with ${j.code ?? "no code"}.`,
    ms,
    calls: 1,
    json: j,
  };
}

/** The timing line: the measured milliseconds, rounded up, never down; or where the card came from. */
export function timing(ms: number | null, calls = 1) {
  if (ms === null) return "Computed by this same engine when the page was built.";
  const n = calls > 1 ? ` (${calls} calls)` : "";
  if (ms <= 0) return `Answered by the Rust engine in this tab within one tick of this browser’s timer${n}.`;
  // The small allowance keeps float noise in a coarsened clock (0.1 read as 0.10000000001) from adding a digit.
  const v = ms < 10 ? String(Math.ceil(ms * 100 - 1e-6) / 100) : (Math.ceil(ms * 10 - 1e-6) / 10).toFixed(1);
  return `Answered in ${v} ms by the Rust engine in this tab${n}.`;
}
