/**
 * The reaction balancer: FrankenChemistry's exact stoichiometry (fchem-formula), compiled to WebAssembly. The page
 * sends the formulas as typed; the Rust returns whole-number coefficients and a certificate, or refuses a reaction
 * with no balance or more than one. The ledger counts each element with the same formula parser.
 */
import { engine } from "./engine";
import { $, $$ } from "./lib";
import { REACTIONS, balanceHtml } from "./shared";
import { highlight } from "../highlight";
import { species } from "./console-kind";

const split = (s: string) => s.split(",").flatMap(part => part.trim() ? species(part) : [""]);

export default async function balance(root: HTMLElement) {
  const e = await engine();
  const form = $<HTMLFormElement>(root, "[data-bal-form]");
  const lhs = $<HTMLInputElement>(form, '[name="lhs"]');
  const rhs = $<HTMLInputElement>(form, '[name="rhs"]');
  const out = $(root, "[data-out]");
  const raw = $(root, "[data-raw]");
  const presets = $$<HTMLButtonElement>(root, "[data-reaction]");

  function run(reactants: string[], products: string[], pressed?: number) {
    const r = balanceHtml(e, reactants, products, true);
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
    out.textContent = "Balance the edited reaction to see its coefficients.";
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
}
