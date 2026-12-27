/**
 * The engine console on the home page: one text box whose SMILES, formula or reaction goes to the Rust compiled to
 * WebAssembly. The build runs the first example through the same module, so the section shows a real answer before
 * any script loads; src/figures/console.ts takes over once the section nears the window or is used.
 * The text box has no name, so a form sent before the script runs carries nothing of what was typed.
 */
import { escape } from "../html";
import { rustAtBuild } from "../facts";
import { icon, title } from "../parts";
import { detect, hintHtml } from "./console-kind";
import { ask, PRESETS, timing } from "./console-view";

export function consoleSection() {
  const start = PRESETS[0]!;
  const r = ask(rustAtBuild(), start.input);
  if (!r.ok) throw Error(`The console's opening example is refused: ${r.say}`);
  const chips = PRESETS.map(
    (p, i) =>
      `<button type="button" class="tag${p.refuses ? " refuses" : ""}" data-input="${escape(p.input)}" aria-pressed="${i === 0}">${escape(p.label)}</button>`,
  ).join("");
  return `<section class="sec cx" id="try" aria-labelledby="try-title" data-console><div class="wrap">
<div class="sec-head wide"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>Live engine console</p><h2 class="d2" id="try-title">${title("Type chemistry. *The Rust answers.*")}</h2>
<p class="lede">Paste a SMILES string, a formula or a reaction. FrankenChemistry’s own Rust, compiled to WebAssembly, answers right here in your browser: a canonical MoleculeId, molar-mass bounds written as fractions, whole-number coefficients with a BLAKE3 certificate, or a typed refusal instead of a guess. Nothing you type leaves this tab.</p></div></div>
<figure class="fig cx-fig" id="fig-try"><header class="fig-head"><p class="todo">Type an input, or pick an example</p><span class="tagged engine">Runs FrankenChemistry’s Rust in your browser</span></header>
<div class="fig-body"><div class="cx-grid"><div class="cx-in">
<form class="cx-form" data-cx-form><label class="cx-label" for="cx-input">SMILES, formula or reaction</label><div class="cx-line"><input id="cx-input" value="${escape(start.input)}" aria-describedby="cx-kind" autocomplete="off" autocapitalize="off" autocorrect="off" spellcheck="false" enterkeyhint="go" maxlength="400"><button type="submit" class="btn go sm">Run${icon("right")}</button></div><p class="cx-kind" id="cx-kind" data-kind>${hintHtml(detect(start.input))}</p></form>
<p class="cx-label" id="cx-examples">Examples</p><div class="presets cx-presets" role="group" aria-labelledby="cx-examples">${chips}</div></div>
<div class="cx-out"><p class="cx-meta" aria-live="polite" aria-atomic="true"><span class="sr" data-say>${escape(r.say)}</span> <span data-time>${timing(null)}</span></p><div class="cx-card" data-card>${r.html}</div>
<details class="raw cx-raw" data-raw-box><summary>Engine response (JSON)</summary><div data-raw>${r.raw}</div></details></div>
<div class="cx-how"><p class="cx-label">How it picks the operation</p><ul class="cx-rules"><li>Enter a reaction with <code>-&gt;</code> or a spaced <code>=</code>. Separate species with a spaced plus, as in <code>Zn + H+ -&gt; Zn+2 + H2</code>. Leave out coefficients to solve for them.</li><li>Give any coefficient to check your equation. Fractions such as <code>1/2 O2</code> are exact. Omitted coefficients count as one.</li><li>A middle dot, an H outside brackets or a trailing charge such as <code>Fe+2</code> marks a formula. The console reads <code>C2NO-2</code> as a SMILES ring. Write <code>(C2NO)-2</code> for the ion.</li><li>Bond symbols, aromatic atoms and bracket atoms such as <code>[NH4+]</code> select SMILES. A salt such as <code>[NH4]2SO4</code> uses a formula group.</li><li>Symbols such as <code>Cu</code>, coordination groups such as <code>K4[Fe(CN)6]</code> or <code>Na[BH4]</code>, lone counts as in <code>CO2</code>, group counts such as <code>N(CF3)3</code> and paired counts on adjacent atoms as in <code>C6F6</code> give a formula.</li><li>When each symbol appears once and the only digits are 2 through 9, we read plain text such as <code>C2NO2</code> as a formula. For the ring, write <code>C2-NO2</code> or <code>C1NO1</code>.</li><li>Write a hydrate with a middle dot, and a charge with its sign before the number, as in <code>CuSO4·5H2O</code> or <code>SO4-2</code>. Typed as <code>Fe2+</code>, iron(II) reads as two iron atoms with a charge of +1.</li></ul></div></div></div>
<figcaption class="fig-foot">Molar masses use the CIAAW atomic-weight intervals, so each is a range with fractional bounds. The timing is measured with performance.now() around the engine calls in your tab.</figcaption></figure></div></section>`;
}
