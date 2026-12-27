import { editProbeReadings } from "./probe-fit";
import { setupPlate } from "./plate";
import { setupHeat } from "./joint-heat";
import { setupPull } from "./pull";

// The server renders a complete example. Change only the displayed case,
// using the same precomputed two-grid decisions as the downloaded report.
const panel = document.querySelector<HTMLElement>("#probe-plan")!;
const picker = panel.querySelector<HTMLSelectElement>("#probe-case")!;
const stages = panel.querySelectorAll<HTMLElement>("[data-stage]");
const bands = panel.querySelectorAll<HTMLElement>("[data-band]");

function showCase() {
  const selected = picker.selectedOptions[0]!;
  const views = JSON.parse(selected.dataset.stages!);
  stages.forEach((stage, index) => {
    const view = views[index];
    for (const node of stage.querySelectorAll<HTMLElement>("[data-field]"))
      node.textContent = String(view[node.dataset.field!]);
    stage.querySelector("meter")!.value = view.count;
  });
  const gains = JSON.parse(selected.dataset.bands!);
  bands.forEach((band, index) => {
    const [low, high, label, span] = gains[index];
    band.querySelector("[data-call]")!.textContent = label;
    band.querySelector("[data-span]")!.textContent = span;
    const line = band.querySelector("line")!;
    line.setAttribute("x1", String(low));
    line.setAttribute("x2", String(high));
  });
  for (const current of panel.querySelectorAll("[data-current]")) current.textContent = selected.value;
  panel.querySelector("[data-load]")!.textContent = "Load case " + selected.value;
}

picker.addEventListener("change", showCase);
window.addEventListener("pageshow", showCase);
for (const button of panel.querySelectorAll<HTMLButtonElement>("button[data-case]")) {
  button.addEventListener("click", () => {
    picker.value = button.dataset.case!;
    showCase();
  });
}
showCase();
for (const controls of panel.querySelectorAll<HTMLElement>(".rn-pick")) controls.hidden = false;
editProbeReadings(panel.querySelector<HTMLDetailsElement>("#probe-reader")!, picker);
setupPlate(document.querySelector<HTMLElement>("#wet-plate")!);
void setupHeat(document.querySelector<HTMLElement>("#joint-heat")!);
void setupPull(document.querySelector<HTMLElement>("#pull-off")!);
