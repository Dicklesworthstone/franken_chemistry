/** Four quiet failures: each card draws its picture the first time it scrolls into view. */
import { $$, seen } from "./lib";

export default function losses(root: HTMLElement) {
  for (const card of $$(root, "[data-loss]")) {
    card.dataset.armed = "";
    seen(card, () => delete card.dataset.armed);
  }
}
