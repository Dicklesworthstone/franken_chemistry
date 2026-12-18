/**
 * The admission gate: fchem-admit's K-VER, compiled to WebAssembly. The page submits a molar-mass claim for a formula;
 * the Rust recomputes the enclosure from the pinned atomic weights and admits the claim as Verified only if it states
 * exactly that interval, with no model behind it.
 */
import { engine } from "./engine";
import { $, $$ } from "./lib";
import { admitHtml, admitText } from "./shared";

export default async function admit(root: HTMLElement) {
  const e = await engine();
  const form = $<HTMLFormElement>(root, "[data-ag-form]");
  const input = $<HTMLInputElement>(form, "input");
  const out = $(root, "[data-out]");
  const chips = $$<HTMLButtonElement>(root, "[data-formula]");
  const options = $$<HTMLButtonElement>(root, "[data-submit]");
  let submit = options.find((b) => b.getAttribute("aria-pressed") === "true")?.dataset.submit ?? "honest";

  function run() {
    const formula = input.value;
    const a = e.admit(admitText(formula, submit));
    out.innerHTML = admitHtml(a.json, e.lastMicros);
    root.toggleAttribute("data-denied", a.status !== 0);
    for (const c of chips) c.setAttribute("aria-pressed", String(c.dataset.formula === formula));
    for (const b of options) b.setAttribute("aria-pressed", String(b.dataset.submit === submit));
    out.classList.remove("stamp");
    void out.offsetWidth;
    out.classList.add("stamp");
  }
  input.addEventListener("input", () => {
    // A receipt belongs only to the formula that was submitted.
    out.textContent = "Recompute to check this formula.";
    root.removeAttribute("data-denied");
    for (const c of chips) c.setAttribute("aria-pressed", "false");
  });
  for (const c of chips)
    c.addEventListener("click", () => {
      input.value = c.dataset.formula!;
      run();
    });
  for (const b of options)
    b.addEventListener("click", () => {
      submit = b.dataset.submit!;
      run();
    });
  form.addEventListener("submit", (ev) => {
    ev.preventDefault();
    run();
  });
  // Keep the static receipt bound to its example until all the controls work.
  if (input.value !== input.defaultValue) run();
  for (const control of [input, $<HTMLButtonElement>(form, "button"), ...chips, ...options]) control.disabled = false;
}
