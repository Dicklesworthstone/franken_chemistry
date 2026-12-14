/** Four quiet failures: one panel at a time, each held at the tallest panel's height so the page below never moves. */
import { $$, seg, tallest } from "./lib";

export default function losses(root: HTMLElement) {
  const panels = $$(root, "[data-loss]");
  const ids = panels.map((p) => p.dataset.loss!);
  const box = root.querySelector<HTMLElement>(".losses")!;
  const show = (id: string) => {
    for (const p of panels) p.toggleAttribute("data-off", p.dataset.loss !== id);
  };
  const picker = seg(root, "loss", show);
  tallest(
    [box],
    ids.length,
    () => {
      const current = picker.value;
      return () => show(current);
    },
    (i) => show(ids[i]!),
  );
}
