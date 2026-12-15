/**
 * Exposure histories: fchem-specimen, compiled to WebAssembly. The page builds an ordered list of conditioning steps;
 * the Rust hashes it, in order, into an ExposureHistoryId, and the same steps reversed into another.
 */
import { engine } from "./engine";
import { $, $$ } from "./lib";
import { historyHtml, historyText } from "./shared";

export default async function history(root: HTMLElement) {
  const e = await engine();
  const out = $(root, "[data-out]");
  const order: string[] = (root.querySelector<HTMLElement>("[data-start]")?.dataset.start ?? "").split(",").filter(Boolean);

  function run() {
    const t0 = performance.now();
    const a = e.history(historyText(order));
    const b = e.history(historyText([...order].reverse()));
    const micros = Math.max(1, Math.round(((performance.now() - t0) * 1000) / 2));
    out.innerHTML = historyHtml(order, a.json, b.json, micros);
  }
  for (const btn of $$<HTMLButtonElement>(root, "[data-add]"))
    btn.addEventListener("click", () => {
      if (order.length >= 6) order.shift();
      order.push(btn.dataset.add!);
      run();
    });
  $(root, "[data-undo]").addEventListener("click", () => {
    order.pop();
    run();
  });
  $(root, "[data-clear]").addEventListener("click", () => {
    order.length = 0;
    run();
  });
  run();
}
