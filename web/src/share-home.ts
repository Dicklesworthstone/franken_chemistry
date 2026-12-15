/**
 * What the home share card prints: answers from the shipped engine (web/wasm/pkg/engine.wasm, run through facts.ts) and
 * counts read from the repository, all taken when the card is drawn. Nothing here is typed in by hand: change the
 * presets in figures/shared.ts or the Rust, and the card follows.
 */
import { codes, crates, lines, recipeToml, rustAtBuild, safe, tests, weighingToml } from "./facts";
import {
  admitText,
  balanceArgs,
  enclosureText,
  FOAM,
  foamArgs,
  foamView,
  formulaHtml,
  hillHtml,
  MOLECULES,
  REACTIONS,
  shortId,
  span,
  WEIGH,
  WEIGH_SLOTS,
  weighOutcome,
  weighText,
} from "./figures/shared";
import { escape } from "./html";
import { cards } from "./notebook";

type Json = Record<string, any>;
const n = (v: number) => v.toLocaleString("en-US");

export function homeReceipts() {
  const e = rustAtBuild();

  /* The hero's reaction, balanced, with the certificate the balancer returns. */
  const r = REACTIONS[0]!;
  const bal = e.formula(balanceArgs(r.reactants, r.products));
  const bj = bal.json as Json;
  if (bal.status !== 0 || !bj.ok || !bj.certificate?.hash) throw Error(`The balancer refused ${r.label}: ${bal.line.slice(0, 200)}`);
  const side = (list: string[], terms: Json[]) =>
    list
      .map((f, i) => {
        const c = String(terms[i]?.coefficient ?? "?");
        return `<span class="t">${c === "1" ? "" : `<b>${escape(c)}</b>`}${formulaHtml(f)}</span>`;
      })
      .join('<i class="op">+</i>');
  const equation = [side(r.reactants, bj.reactants), side(r.products, bj.products)] as const;

  /* The first molecule preset: its MoleculeId, and how many of its spellings the reader maps to that one ID. */
  const m = MOLECULES[0]!;
  const mj = e.smiles(m.smiles).json as Json;
  if (!mj.ok) throw Error(`The SMILES reader refused ${m.label}`);
  const spellings = [m.smiles, ...m.spellings.map((s) => s.text)];
  const same = spellings.filter((s) => (e.smiles(s).json as Json).molecule_id === mj.molecule_id).length;

  /* K-VER admits the same formula's molar mass as Verified, or the build stops. */
  const a = e.admit(admitText(String(mj.formula), "honest"));
  const aj = a.json as Json;
  if (a.status !== 0 || aj.colour !== "Verified") throw Error(`K-VER did not admit ${mj.formula}: ${a.line.slice(0, 200)}`);

  /* The repository's weighing record, checked against its recipe. */
  const w = e.weighed(weighText(recipeToml, weighingToml, WEIGH.record));
  const wj = w.json as Json;
  if (w.status !== 0 || weighOutcome(wj) !== "ok") throw Error(`The weighing record no longer passes: ${w.line.slice(0, 200)}`);
  const slots = (wj.slots as Json[]).map((s) => WEIGH_SLOTS.find(([id]) => id === s.slot)?.[2] ?? "#9ba1be");

  /* The hero's dose: isocyanate per 100 g polyol at the hero's water and index. */
  const dose = span(foamView(e.pu(foamArgs(FOAM.water, FOAM.index, "tdi")).json, FOAM.index).iso);

  return {
    balance: { label: r.label, equation, algorithm: String(bj.certificate.algorithm), hash: String(bj.certificate.hash) },
    molecule: { label: m.label, formula: hillHtml(String(mj.formula)), id: shortId(String(mj.molecule_id)), same, spellings: spellings.length },
    mass: {
      range: enclosureText(Number(aj.admitted.lo), Number(aj.admitted.hi)),
      unit: String(aj.unit ?? "g/mol"),
      table: String(aj.table ?? "").split("@")[0]!,
      colour: String(aj.colour),
    },
    weighing: { slots, origin: String(wj.origin), hash: String(wj.weighing_record_blake3) },
    dose,
    stats: [
      [String(crates.length), safe === crates.length ? "Rust crates, unsafe forbidden" : "Rust crates"],
      [`${Math.round(lines / 1000)}k`, "lines of Rust"],
      [n(tests), "#[test] functions"],
      [String(codes.size), "refusal codes"],
      [String(cards.length), "notebook studies"],
    ] as [string, string][],
  };
}
export type HomeReceipts = ReturnType<typeof homeReceipts>;
