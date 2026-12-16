/**
 * What the home share card prints: answers from the shipped engine (web/wasm/pkg/engine.wasm, run through facts.ts) and
 * counts read from the repository, all taken when the card is drawn. Nothing here is typed in by hand: change the
 * presets in figures/shared.ts or the Rust, and the card follows. Its numbers carry the exact endpoints they were
 * rounded from, and `checkCard` holds them to the same rule as the pages before the card is drawn (FW-69.03).
 */
import { codes, crates, lines, recipeToml, rustAtBuild, safe, tests, weighingToml } from "./facts";
import {
  admitText,
  balanceArgs,
  FOAM,
  foamArgs,
  foamView,
  formulaHtml,
  hillHtml,
  ivHtml,
  ivRange,
  MOLECULES,
  REACTIONS,
  shortId,
  WEIGH,
  WEIGH_SLOTS,
  weighOutcome,
  weighText,
} from "./figures/shared";
import { escape } from "./html";
import { checkPage } from "./page-check";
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

  /* The hero's dose: isocyanate per 100 g polyol at the hero's water and index, rounded outward from the engine's
   * exact endpoints rather than from doubles near them. */
  const dose = ivHtml(foamView(e.pu(foamArgs(FOAM.water, FOAM.index, "tdi")).json, FOAM.index).exact.iso, 1);

  return {
    balance: { label: r.label, equation, algorithm: String(bj.certificate.algorithm), hash: String(bj.certificate.hash) },
    molecule: { label: m.label, formula: hillHtml(String(mj.formula)), id: shortId(String(mj.molecule_id)), same, spellings: spellings.length },
    mass: {
      range: ivRange(Number(aj.admitted.lo), Number(aj.admitted.hi), 4),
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

/** A share card's numbers pass the pages' check (FW-69.03): each displayed interval is its exact one rounded
 * outward, and each verdict matches its engine answer. A card that should show `floor` checked numbers and shows
 * fewer fails too, so a number that loses its endpoints cannot slip past unchecked. */
export function checkCard(html: string, where: string, floor = 0) {
  const report = checkPage(html, `share card ${where}`);
  if (report.problems.length) throw Error(report.problems.join("\n"));
  if (report.intervals < floor) throw Error(`share card ${where}: ${report.intervals} checked numbers, expected at least ${floor}`);
  return report;
}

/** The home card's art: the hero's dose over its photo, and four receipts. */
export const homeArt = (r: HomeReceipts, photo: string) => `<div class="hc">${photo ? `<div class="hc-photo"><img src="${photo}" alt=""></div>` : ""}<div class="hc-dose"><b>${r.dose} g</b><span>TDI to weigh per 100 g polyol, computed</span></div>
<div class="hc-stack">
<div class="hc-r" style="--k:#5cc8ff"><span class="cs">Balanced · exact integers</span><p class="hc-h"><span>${escape(r.balance.label)}</span></p><p class="hc-eq"><span>${r.balance.equation[0]}</span><span><i class="to">→</i>${r.balance.equation[1]}</span></p><p class="hc-f">${escape(r.balance.algorithm)} certificate<code>${escape(r.balance.hash.slice(0, 16))}…</code></p></div>
<div class="hc-r" style="--k:#6ee7b7"><p class="hc-h"><span>MoleculeId · ${escape(r.molecule.label)}</span></p><p class="hc-v"><i>fchem:molecule:</i>${escape(r.molecule.id.slice(r.molecule.id.lastIndexOf(":") + 1))}</p><p class="hc-txt">${r.molecule.same === r.molecule.spellings ? `<b>${r.molecule.spellings} SMILES spellings</b>, one ID` : `<b>${r.molecule.same} of ${r.molecule.spellings}</b> SMILES spellings read as this ID`}</p></div>
<div class="hc-r" style="--k:#c4a7ff"><span class="cs">${escape(r.mass.colour)} · admitted</span><p class="hc-h"><span>Molar mass · ${r.molecule.formula}</span></p><p class="hc-big">${r.mass.range}<small>${escape(r.mass.unit)}</small></p><p class="hc-f">${escape(r.mass.table)}</p></div>
<div class="hc-r" style="--k:#ff8f70"><span class="cs">Consistent</span><p class="hc-h"><span>${escape(r.weighing.origin)} batch</span></p><p class="hc-dots">${r.weighing.slots.map((k) => `<i style="--d:${k}"></i>`).join("")}</p><p class="hc-txt">One calibration explains all ${r.weighing.slots.length} readings</p></div>
</div></div>`;
