import { checkPlates, plateFile, selectPlate, type Plates } from "../plate";

export function setupPlate(section: HTMLElement) {
  let data: Plates;
  try {
    data = checkPlates(JSON.parse(section.dataset.plate ?? ""));
  } catch {
    section.querySelector<HTMLElement>("[data-plate-error]")!.hidden = false;
    return;
  }
  const reading = section.querySelector<HTMLInputElement>("#wet-reading")!;
  const limit = section.querySelector<HTMLInputElement>("#wet-limit")!;
  const wide = section.querySelector<HTMLInputElement>("#wet-uncertain")!;
  const presets = section.querySelectorAll<HTMLButtonElement>("button[data-wet]");
  const write = (selector: string, label: string) => { section.querySelector<HTMLElement>(selector)!.textContent = label; };

  function update() {
    const view = selectPlate(data, wide.checked, reading.valueAsNumber, limit.valueAsNumber);
    write('[data-value="reading"]', String(view.reading));
    write('[data-value="limit"]', String(view.limit));
    write("[data-maximum]", String(view.limit));
    for (const button of presets) {
      const original = button.dataset.wet === "25";
      const active = button.dataset.wet === reading.value && (original ? !wide.checked && view.limit === 20 : wide.checked);
      button.setAttribute("aria-pressed", String(active));
    }
    write("[data-evaporation]", view.evaporation);
    for (const role of ["reference", "candidate"] as const) {
      const row = view[role];
      const node = section.querySelector<HTMLElement>(`[data-plate-band="${role}"]`)!;
      node.querySelector("[data-range]")!.textContent = row.label;
      node.querySelector("[data-result]")!.textContent = row.result;
      for (const [i, n] of [row.lo, row.hi].entries()) {
        node.querySelector(".rn-wet-line")!.setAttribute("x" + (i + 1), String(n));
        node.querySelectorAll("circle")[i]!.setAttribute("cx", String(n));
        node.querySelector(".rn-wet-limit")!.setAttribute("x" + (i + 1), String(10 * view.limit));
      }
    }
    write("[data-wet-delta]", view.change);
    write("[data-direction]", view.direction);
    write("[data-note]", view.note);
    write("[data-replay]", view.replay);
  }

  for (const field of [reading, limit, wide]) field.addEventListener("input", update);
  for (const button of presets) {
    button.addEventListener("click", () => {
      reading.value = button.dataset.wet!;
      wide.checked = reading.value !== "25";
      if (!wide.checked) limit.value = "20";
      update();
    });
  }
  section.querySelector("[data-save-plate]")!.addEventListener("click", () => {
    const input = plateFile(data, wide.checked, reading.valueAsNumber);
    const link = document.createElement("a");
    link.download = "foam-plate.json";
    link.href = URL.createObjectURL(new Blob([input], { type: "application/json" }));
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  });
  window.addEventListener("pageshow", update);
  update();
  for (const el of section.querySelectorAll<HTMLElement>("[data-edit-plate]")) el.hidden = false;
}
