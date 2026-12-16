/** Formulas, reactions and molecules, checked by FrankenChemistry's own parsers running in the page. */
import { highlight } from "../highlight";
import { engine, type Answer } from "./engine";
import { $, seg } from "./lib";
import { BENCH, benchArgs, chem, sides, type BenchMode } from "./shared";

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => `&${{ "&": "amp", "<": "lt", ">": "gt", '"': "quot" }[c]};`);
const row = (k: string, v: string) => `<div><dt>${k}</dt><dd>${v}</dd></div>`;

export default async function bench(root: HTMLElement) {
  const e = await engine();
  const form = $<HTMLFormElement>(root, "[data-bench-form]");
  const input = $<HTMLInputElement>(form, "input");
  const label = $(form, "label");
  const presets = $(root, "[data-presets]");
  const chip = $(root, "[data-chip]");
  const time = $(root, "[data-time]");
  const facts = $(root, "[data-facts]");
  const raw = $(root, "[data-raw]");
  let mode: BenchMode = "formula";

  function drawPresets() {
    presets.innerHTML = BENCH[mode].presets
      .map((p, i) => `<button type="button" class="tag${p.refuses ? " refuses" : ""}" data-input="${esc(p.input)}" aria-pressed="${i === 0}">${esc(p.label)}</button>`)
      .join("");
    label.textContent = BENCH[mode].hint;
    input.placeholder = BENCH[mode].presets[0]!.input;
  }

  function show(a: Answer, text: string) {
    const j = a.json as Record<string, any>;
    const ms = e.lastMicros < 1000 ? `${e.lastMicros} µs` : `${(e.lastMicros / 1000).toFixed(1)} ms`;
    time.textContent = `${ms} in your browser`;
    raw.innerHTML = highlight(a.line, "json");
    if (a.status !== 0) {
      chip.className = "cs refused";
      chip.textContent = `Refused · ${j.code ?? "no answer"}`;
      facts.innerHTML =
        row("Code", `<code class="rc">${esc(String(j.code ?? ""))}</code>`) +
        row("Why", esc(String(j.reason ?? ""))) +
        row("Next", esc(String(j.next_actions?.[0] ?? "")));
      return;
    }
    chip.className = "cs verified";
    if (mode === "formula") {
      chip.textContent = `Exact · ${chem(j.canonical)}`;
      facts.innerHTML =
        row("Canonical", `<b class="chem">${esc(chem(j.canonical))}</b>`) +
        row("Atoms", (j.atoms as any[]).map((t) => `${t.isotope ? chem(`[${t.isotope}]`) : ""}${t.symbol}&thinsp;${t.count}`).join(" · ")) +
        row("Charge", esc(String(j.charge))) +
        row("Scope", esc(j.scope));
    } else if (mode === "balance") {
      const [left, right] = sides(text);
      const term = (names: string[], list: any[]) =>
        list.map((s, i) => `${s.coefficient === "1" ? "" : `<b>${esc(s.coefficient)}</b> `}${esc(chem(names[i] ?? s.canonical))}`).join(" + ");
      chip.textContent = "Balanced · exact integers";
      facts.innerHTML =
        row("Balanced", `<span class="chem">${term(left, j.reactants)} → ${term(right, j.products)}</span>`) +
        row("Certificate", `<code>${esc(String(j.certificate?.hash ?? "").slice(0, 24))}…</code>`) +
        row("Scope", esc(j.scope));
    } else {
      const formula = j.formula === null ? "Formula unavailable" : chem(j.formula);
      chip.textContent = j.formula === null ? formula : `Exact · ${formula}`;
      facts.innerHTML =
        row("Canonical", `<code>${esc(j.canonical)}</code>`) +
        row("Formula", `<b class="chem">${esc(formula)}</b>`) +
        row("Heavy atoms, rings", `${j.heavy_atoms}, ${j.rings}`) +
        row("Molecule ID", `<code>${esc(String(j.molecule_id).slice(0, 30))}…</code>`);
    }
  }

  function run(text: string) {
    const record = mode === "smiles" ? text : text.trim();
    const a = mode === "smiles" ? e.smiles(record) : e.formula(benchArgs(mode, record));
    show(a, record);
    for (const b of presets.querySelectorAll("button")) b.setAttribute("aria-pressed", String(b.dataset.input === record));
  }

  seg(root, "mode", (v) => {
    mode = v as BenchMode;
    drawPresets();
    input.value = BENCH[mode].presets[0]!.input;
    run(input.value);
  });
  presets.addEventListener("click", (event) => {
    const b = (event.target as Element).closest<HTMLButtonElement>("button[data-input]");
    if (!b) return;
    input.value = b.dataset.input!;
    run(input.value);
  });
  input.addEventListener("input", () => {
    chip.className = "cs";
    chip.textContent = "Input changed";
    facts.textContent = raw.textContent = time.textContent = "";
    for (const b of presets.querySelectorAll("button")) b.setAttribute("aria-pressed", "false");
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    run(input.value);
  });
  run(input.value);
}
