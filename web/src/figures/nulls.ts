/** Seal, then reveal: the calibrated model against the forecasts any careful person might have made instead. */
import { $, $$ } from "./lib";

export default function nulls(root: HTMLElement) {
  const button = $<HTMLButtonElement>(root, "[data-reveal]");
  const label = button.firstChild!;
  const steps = $$(root, "[data-nl]");
  const set = (open: boolean) => {
    root.toggleAttribute("data-open", open);
    steps[1]!.classList.toggle("on", open);
    label.textContent = open ? "Seal them again" : "Open the measurements";
  };
  root.dataset.armed = "";
  set(false);
  button.addEventListener("click", () => set(!root.hasAttribute("data-open")));
}
