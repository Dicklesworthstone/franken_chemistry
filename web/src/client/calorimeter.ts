import { reading, sourceRows } from "../calorimeter";
import { scan, type HeatingInputs } from "../scan-model";

const controls = document.querySelector<HTMLFormElement>("#sc-controls")!;
const output = document.querySelector<HTMLElement>("#sc-output")!;
const source = document.querySelector<HTMLElement>("#sc-source")!;
const save = controls.querySelector<HTMLButtonElement>("#sc-save")!;
const stops = controls.querySelectorAll<HTMLButtonElement>("[data-stop]");
const field = (name: string) => controls.elements.namedItem(name) as HTMLInputElement;
const inputs: HeatingInputs = JSON.parse(document.getElementById("sc-data")!.textContent!);
const catalog = controls.dataset.catalog!;
const cutoff = field("cutoff"), slide = field("slide");

function result() {
  return scan(inputs, {
    specimen: field("specimen").value,
    direction: field("direction").value,
    rate_K_min: field("rate").valueAsNumber,
    cutoff_C: cutoff.valueAsNumber,
    mass_mg: field("mass").valueAsNumber,
    area_mm2: field("area").valueAsNumber,
  });
}

function update() {
  const r = result();
  save.disabled = !r.ok;
  for (const stop of stops) stop.disabled = !r.ok;
  if (!r.ok) {
    const code = document.createElement("code");
    code.textContent = r.code;
    const explanation = document.createElement("p");
    explanation.textContent = [r.reason, ...r.next_actions].join(" ");
    output.replaceChildren(code, explanation);
    source.replaceChildren();
    return;
  }
  slide.value = cutoff.value;
  output.innerHTML = reading(r);
  if (source.dataset.sample !== r.published.specimen || !source.childElementCount) {
    source.innerHTML = sourceRows(r, catalog);
    source.dataset.sample = r.published.specimen;
  }
}

controls.addEventListener("submit", event => event.preventDefault());
controls.addEventListener("input", event => {
  if (event.target === slide) cutoff.value = slide.value;
  update();
});
controls.querySelector("#sc-reset")!.addEventListener("click", () => {
  // A native reset event runs before the browser restores the default values.
  controls.reset();
  update();
});
for (const stop of stops) stop.addEventListener("click", () => {
  const r = result();
  if (!r.ok) return;
  cutoff.value = String(stop.dataset.stop === "onset" ? r.onset_C : stop.dataset.stop === "peak" ? r.peak_C : r.end_C);
  update();
});
save.addEventListener("click", () => {
  const r = result();
  if (!r.ok) return;
  const a = document.createElement("a");
  const blob = new Blob([JSON.stringify(r, null, 2), "\n"], { type: "application/json" });
  a.href = URL.createObjectURL(blob);
  a.download = `illustrative-melting-${r.published.specimen}.json`;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
});

update();
controls.hidden = false;
