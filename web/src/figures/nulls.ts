/** Browse the published comparisons. Hiding the display cannot re-seal the data. */
import { $, $$, seg } from "./lib";

export default function nulls(root: HTMLElement) {
  const button = $<HTMLButtonElement>(root, "[data-reveal]");
  const panels = $$(root, "[data-condition]");
  const set = (open: boolean) => {
    root.toggleAttribute("data-open", open);
    button.setAttribute("aria-expanded", String(open));
    button.firstChild!.textContent = open ? "Hide scores" : "Show scores";
    $(root, "#contact-scores").setAttribute("aria-hidden", String(!open));
  };
  for (const panel of panels) panel.hidden = panel.dataset.condition !== "all";
  root.dataset.armed = "";
  set(false);
  button.addEventListener("click", () => set(!root.hasAttribute("data-open")));
  seg(root, "contacts", condition => {
    for (const panel of panels) panel.hidden = panel.dataset.condition !== condition;
    set(true);
  });
}
