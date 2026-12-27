import { checkJointHeat, heatView, type JointHeat } from "../joint-heat";

export async function setupHeat(section: HTMLElement) {
  let data: JointHeat;
  try {
    const raw = section.dataset.heat ?? "";
    const bytes = new TextEncoder().encode(raw);
    const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
    data = checkJointHeat(JSON.parse(raw), Array.from(hash, b => b.toString(16).padStart(2, "0")).join(""));
  } catch {
    section.querySelector<HTMLElement>("[data-heat-error]")!.hidden = false;
    return;
  }
  const limit = section.querySelector<HTMLInputElement>("#heat-limit")!;
  const presets = section.querySelectorAll<HTMLButtonElement>("button[data-heat-t]");
  const shape = section.querySelector<SVGPolygonElement>("[data-heat-shape]")!;
  const marker = section.querySelector<SVGCircleElement>("[data-heat-marker]")!;
  const cells = section.querySelectorAll<HTMLTableCellElement>("[data-heat-cell]");
  function write(selector: string, text: string) {
    section.querySelector(selector)!.textContent = text;
  }
  function update() {
    const view = heatView(data, limit.valueAsNumber);
    const label = view.tolerance + " J/m²";
    limit.setAttribute("aria-valuetext", label);
    for (const button of presets) button.setAttribute("aria-pressed", String(button.dataset.heatT === limit.value));
    write("[data-heat-limit]", label);
    write("#heat-summary", view.caption);
    shape.setAttribute("points", view.points);
    marker.setAttribute("cx", String(view.cx));
    marker.setAttribute("cy", String(view.cy));
    write("[data-heat-outcome]", view.conclusion);
    write("[data-heat-pair]", view.pair + " J/m²");
    write("[data-heat-reason]", view.reason);
    write("[data-heat-command]", view.command);
    cells.forEach((cell, i) => { cell.textContent = view.readings[i % 2]![Math.floor(i / 2)]!; });
  }
  limit.addEventListener("input", update);
  for (const button of presets) {
    button.addEventListener("click", () => {
      limit.value = button.dataset.heatT!;
      update();
    });
  }
  window.addEventListener("pageshow", update);
  update();
  section.querySelector<HTMLElement>("[data-heat-static]")!.hidden = true;
  section.querySelector<HTMLElement>("[data-heat-controls]")!.hidden = false;
}
