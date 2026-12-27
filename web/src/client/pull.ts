import { checkPulls, checkTrace, pullFile, pullView, type Pulls } from "../pull";

export async function setupPull(section: HTMLElement) {
  let data: Pulls;
  try {
    data = checkPulls(JSON.parse(section.dataset.pulls ?? ""));
    await checkTrace(data);
  } catch {
    section.querySelector<HTMLElement>("[data-pull-error]")!.hidden = false;
    return;
  }
  const distance = section.querySelector<HTMLInputElement>("#pull-distance")!;
  const limit = section.querySelector<HTMLInputElement>("#pull-limit")!;
  const presets = section.querySelectorAll<HTMLButtonElement>("[data-release]");
  function write(selector: string, value: string) {
    section.querySelector<HTMLElement>(selector)!.textContent = value;
  }

  function update() {
    const view = pullView(data, distance.valueAsNumber, limit.valueAsNumber);
    distance.setAttribute("aria-valuetext", view.mm + " mm");
    limit.setAttribute("aria-valuetext", view.maximum + " J/m²");
    write("[data-distance]", view.mm);
    write("[data-end]", view.mm);
    write("[data-pull-maximum]", view.maximum);
    write("[data-work]", view.work);
    write("[data-work-range]", view.range);
    write("[data-pull-command]", view.replay);
    const state = section.querySelector<HTMLElement>("[data-side]")!;
    state.dataset.side = view.side;
    state.textContent = view.sentence;
    section.querySelector("[data-pull-path]")!.setAttribute("d", view.path);
    section.querySelector("[data-pull-area]")!.setAttribute("d", view.area);
    section.querySelector("[data-pull-end]")!.setAttribute("cx", String(view.x));
    for (const button of presets)
      button.setAttribute("aria-pressed", String(button.dataset.release === distance.value && view.limit === 20000));
  }

  for (const input of [distance, limit]) input.addEventListener("input", update);
  for (const button of presets) button.addEventListener("click", () => {
    distance.value = button.dataset.release!;
    limit.value = "20000";
    update();
  });
  section.querySelector("[data-save-pull]")!.addEventListener("click", () => {
    const text = pullFile(data, distance.valueAsNumber);
    const link = document.createElement("a");
    link.download = "dry-strip.tack";
    link.href = URL.createObjectURL(new Blob([text], { type: "text/plain;charset=utf-8" }));
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  });
  window.addEventListener("pageshow", update);
  update();
  for (const el of section.querySelectorAll<HTMLElement>("[data-edit-pull]")) el.hidden = false;
}
