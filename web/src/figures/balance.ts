/**
 * The reaction balancer: FrankenChemistry's exact stoichiometry (fchem-formula), compiled to WebAssembly. The page
 * asks Rust to solve for whole-number coefficients or check the ones supplied.
 * The ledger counts each element with the same formula parser.
 */
import { loadEngineWithRetry, renderLoadError } from "./engine";
import { $, $$ } from "./lib";
import { REACTIONS, balanceHtml } from "./shared";
import { highlight } from "../highlight";
import { reactionTerms, species } from "./console-kind";
import { chargeChoice } from "./charge-choice";

const split = (s: string) => s.split(",").flatMap(part => part.trim() ? species(part) : [""]);

export default async function balance(root: HTMLElement) {
  const form = $<HTMLFormElement>(root, "[data-bal-form]");
  const lhs = $<HTMLInputElement>(form, '[name="lhs"]');
  const rhs = $<HTMLInputElement>(form, '[name="rhs"]');
  const submitButton = $<HTMLButtonElement>(form, "button");
  const action = $(form, "[data-action]");
  const out = $(root, "[data-out]");
  const raw = $(root, "[data-raw]");
  const presets = $$<HTMLButtonElement>(root, "[data-reaction]");
  const edited = () => lhs.value !== lhs.defaultValue || rhs.value !== rhs.defaultValue;
  let shownLeft = lhs.defaultValue;
  let shownRight = rhs.defaultValue;
  let cleared = false;
  function rememberInputs() {
    shownLeft = lhs.value;
    shownRight = rhs.value;
  }
  // Browsers can restore disabled inputs while the module is loading.
  // Keep the retry button (and its focus) if the download already failed.
  function invalidate() {
    rememberInputs();
    cleared = true;
    const terms = reactionTerms(split(lhs.value), split(rhs.value));
    action.textContent = terms.coefficients || (terms.note && !terms.charge) ? "Check" : "Balance";
    out.classList.remove("refused");
    raw.textContent = "";
    for (const b of presets) b.setAttribute("aria-pressed", "false");
    if (root.dataset.state !== "error") {
      out.textContent = root.dataset.state === "loading"
        ? "Loading the reaction balancer…"
        : "Submit the edited reaction to solve or check its coefficients.";
    }
  }
  form.addEventListener("input", invalidate);
  window.addEventListener("pageshow", () => {
    if (lhs.value !== shownLeft || rhs.value !== shownRight) invalidate();
  });

  const { engine: e, recovered, restoreFocus } = await loadEngineWithRetry({
    onLoading(retrying) {
      root.dataset.state = "loading";
      out.setAttribute("aria-busy", "true");
      if (retrying || edited()) invalidate();
    },
    onError() {
      root.dataset.state = "error";
      out.removeAttribute("aria-busy");
      invalidate();
      return renderLoadError(out, "The reaction balancer could not load. Check your connection and try again.");
    },
  });
  out.removeAttribute("aria-busy");
  delete root.dataset.state;

  function run(reactants: string[], products: string[], pressed?: number) {
    rememberInputs();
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
  if (edited()) invalidate();
  else if (cleared || recovered) run(REACTIONS[0]!.reactants, REACTIONS[0]!.products, 0);
  form.addEventListener("submit", (ev) => {
    ev.preventDefault();
    const reactants = split(lhs.value);
    const products = split(rhs.value);
    const i = REACTIONS.findIndex((p) => p.reactants.join() === reactants.join() && p.products.join() === products.join());
    run(reactants, products, i < 0 ? undefined : i);
  });
  // The rendered result belongs to the initial example. Keep its inputs
  // locked until both the module and the edit handlers are ready.
  for (const control of [lhs, rhs, submitButton, ...presets]) control.disabled = false;
  if (restoreFocus && (document.activeElement === document.body || document.activeElement === null)) {
    lhs.focus({ preventScroll: true });
  }
}
