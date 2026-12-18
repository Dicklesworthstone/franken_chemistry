// The server renders a complete example. Change only the displayed case,
// using the same precomputed two-grid decisions as the downloaded report.
const panel = document.querySelector<HTMLElement>("#probe-plan")!;
const picker = panel.querySelector<HTMLSelectElement>("#probe-case")!;
const stages = panel.querySelectorAll<HTMLElement>("[data-stage]");

function showCase() {
  const selected = picker.selectedOptions[0]!;
  const views = JSON.parse(selected.dataset.stages!);
  stages.forEach((stage, index) => {
    const view = views[index];
    for (const node of stage.querySelectorAll<HTMLElement>("[data-field]"))
      node.textContent = String(view[node.dataset.field!]);
    stage.querySelector("meter")!.value = view.count;
  });
  panel.querySelector("[data-current]")!.textContent = selected.value;
}

picker.addEventListener("change", showCase);
for (const button of panel.querySelectorAll<HTMLButtonElement>("button[data-case]")) {
  button.addEventListener("click", () => {
    picker.value = button.dataset.case!;
    showCase();
  });
}
showCase();
panel.querySelector<HTMLElement>(".rn-pick")!.hidden = false;
