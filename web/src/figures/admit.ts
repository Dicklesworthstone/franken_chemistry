/**
 * The admission gate: fchem-admit's K-VER, compiled to WebAssembly. The page submits a molar-mass claim for a formula;
 * the Rust recomputes the enclosure from the pinned atomic weights and admits the claim as Verified only if it states
 * exactly that interval, with no model behind it.
 */
import { loadEngineWithRetry, renderLoadError } from "./engine";
import { $, $$ } from "./lib";
import { admitHtml, admitText } from "./shared";

const RECEIPT_RE = /^fchem:admission-receipt:[0-9a-f]{64}$/;

export default async function admit(root: HTMLElement) {
  const form = $<HTMLFormElement>(root, "[data-ag-form]");
  const input = $<HTMLInputElement>(form, "input");
  const submitButton = $<HTMLButtonElement>(form, "button");
  const out = $(root, "[data-out]");
  const chips = $$<HTMLButtonElement>(root, "[data-formula]");
  const options = $$<HTMLButtonElement>(root, "[data-submit]");
  let submit = options.find((b) => b.getAttribute("aria-pressed") === "true")?.dataset.submit ?? "honest";

  let shownFormula = input.defaultValue;
  function invalidate() {
    // Only the submitted formula can carry its receipt. A restored value
    // can arrive while the input is disabled and no input event fires.
    shownFormula = input.value;
    for (const c of chips) c.setAttribute("aria-pressed", "false");
    out.classList.remove("stamp");
    root.removeAttribute("data-denied");
    if (root.dataset.state === "error" && out.querySelector("[data-retry]")) return;
    if (root.dataset.state === "loading") {
      out.textContent = "Loading the admission calculator…";
      return;
    }
    out.textContent = "Recompute to check this formula.";
    root.dataset.state = "pending";
  }
  input.addEventListener("input", invalidate);
  window.addEventListener("pageshow", () => {
    if (input.value !== shownFormula) invalidate();
  });

  const { engine: e, restoreFocus } = await loadEngineWithRetry({
    onLoading(retrying) {
      root.dataset.state = "loading";
      root.removeAttribute("data-denied");
      out.setAttribute("aria-busy", "true");
      if (retrying || input.value !== input.defaultValue) invalidate();
    },
    onError() {
      root.dataset.state = "error";
      root.removeAttribute("data-denied");
      out.removeAttribute("aria-busy");
      return renderLoadError(out, "The admission calculator could not load. Check your connection and try again.");
    },
  });
  out.removeAttribute("aria-busy");

  function run() {
    const formula = input.value;
    shownFormula = formula;
    try {
      const a = e.admit(admitText(formula, submit));
      const admitted =
        a.status === 0 &&
        a.json?.ok === true &&
        a.json?.colour === "Verified" &&
        typeof a.json?.receipt === "string" &&
        RECEIPT_RE.test(a.json.receipt);
      const refused = a.status !== 0 && a.json?.ok === false && typeof a.json?.code === "string" && a.json.code.length > 0;
      if (!admitted && !refused) throw Error("Inconsistent admission response");
      out.innerHTML = admitHtml(a.json, e.lastMicros);
      root.toggleAttribute("data-denied", refused);
      root.dataset.state = admitted ? "admitted" : "denied";
      out.classList.remove("stamp");
      void out.offsetWidth;
      out.classList.add("stamp");
    } catch (error) {
      out.textContent = "This claim could not be checked. Reload the page to try again.";
      root.removeAttribute("data-denied");
      root.dataset.state = "error";
      out.classList.remove("stamp");
      console.error("Admission check unavailable", error);
    }
    for (const c of chips) c.setAttribute("aria-pressed", String(c.dataset.formula === formula));
    for (const b of options) b.setAttribute("aria-pressed", String(b.dataset.submit === submit));
  }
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
  run();
  for (const control of [input, submitButton, ...chips, ...options]) control.disabled = false;
  if (restoreFocus && (document.activeElement === document.body || document.activeElement === null)) {
    input.focus({ preventScroll: true });
  }
}
