/**
 * The reaction balancer: FrankenChemistry's exact stoichiometry (fchem-formula), compiled to WebAssembly. The page
 * asks Rust to solve for whole-number coefficients or check the ones supplied.
 * The ledger counts each element with the same formula parser.
 */
import { engine } from "./engine";
import { $, $$ } from "./lib";
import { REACTIONS, balanceHtml } from "./shared";
import { highlight } from "../highlight";
import { reactionTerms, species } from "./console-kind";
import { chargeChoice } from "./charge-choice";

const split = (s: string) => s.split(",").flatMap(part => part.trim() ? species(part) : [""]);

export default async function balance(root: HTMLElement) {
  const e = await engine();
  const form = $<HTMLFormElement>(root, "[data-bal-form]");
  const lhs = $<HTMLInputElement>(form, '[name="lhs"]');
  const rhs = $<HTMLInputElement>(form, '[name="rhs"]');
  const action = $(form, "[data-action]");
  const out = $(root, "[data-out]");
  const raw = $(root, "[data-raw]");
  const presets = $$<HTMLButtonElement>(root, "[data-reaction]");

  function run(reactants: string[], products: string[], pressed?: number) {
    const terms = reactionTerms(reactants, products);
    if (terms.note) {
      invalidate();
      out.textContent = terms.note;
      chargeChoice(out, terms, lhs, rhs);
      return;
    }
    const r = balanceHtml(e, terms.reactants, terms.products, true, terms.coefficients);
    action.textContent = terms.coefficients ? "Check" : "Balance";
    out.innerHTML = r.html;
    out.classList.toggle("refused", !r.ok);
    raw.innerHTML = highlight(r.line, "json");
    presets.forEach((b, i) => b.setAttribute("aria-pressed", String(i === pressed)));
    // Let the bars grow in from zero.
    out.classList.add("fresh");
    requestAnimationFrame(() => requestAnimationFrame(() => out.classList.remove("fresh")));
  }
  presets.forEach((b, i) =>
    b.addEventListener("click", () => {
      const p = REACTIONS[i]!;
      lhs.value = p.reactants.join(" + ");
      rhs.value = p.products.join(" + ");
      run(p.reactants, p.products, i);
    }),
  );
  function invalidate() {
    const terms = reactionTerms(split(lhs.value), split(rhs.value));
    action.textContent = terms.coefficients || (terms.note && !terms.charge) ? "Check" : "Balance";
    out.textContent = "Submit the edited reaction to solve or check its coefficients.";
    out.classList.remove("refused");
    raw.textContent = "";
    for (const b of presets) b.setAttribute("aria-pressed", "false");
  }
  form.addEventListener("input", invalidate);
  if (lhs.value !== lhs.defaultValue || rhs.value !== rhs.defaultValue) invalidate();
  form.addEventListener("submit", (ev) => {
    ev.preventDefault();
    const reactants = split(lhs.value);
    const products = split(rhs.value);
    const i = REACTIONS.findIndex((p) => p.reactants.join() === reactants.join() && p.products.join() === products.join());
    run(reactants, products, i < 0 ? undefined : i);
  });
  // The rendered result belongs to the initial example. Keep its inputs
  // locked until both the module and the edit handlers are ready.
  for (const control of [lhs, rhs, $<HTMLButtonElement>(form, "button"), ...presets]) control.disabled = false;
}
