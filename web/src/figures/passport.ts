/** The claim passport: one card at a time, and the request for Validated that every model output is denied. */
import { $$, tallest } from "./lib";

export default function passport(root: HTMLElement) {
  const buttons = $$<HTMLButtonElement>(root, "[data-pp], [data-ask]");
  const cards = $$(root, "[data-card]");
  const box = root.querySelector<HTMLElement>(".pp-cards")!;
  const key = (b: HTMLButtonElement) => b.dataset.pp ?? "ask";
  const show = (id: string) => {
    for (const b of buttons) b.setAttribute("aria-pressed", String(key(b) === id));
    for (const c of cards) c.hidden = c.dataset.card !== id;
  };
  for (const b of buttons) b.addEventListener("click", () => show(key(b)));
  const ids = buttons.map(key);
  tallest(
    [box],
    ids.length,
    () => {
      const current = buttons.find((b) => b.getAttribute("aria-pressed") === "true");
      const id = current ? key(current) : ids[1]!;
      return () => show(id);
    },
    (i) => show(ids[i]!),
    matchMedia("(min-width: 900px)"),
  );
}
