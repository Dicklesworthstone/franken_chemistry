/** The same data drives the static example and the keyboard-accessible slider. */
const figure = document.querySelector<HTMLElement>(".rn-phase")!;
const slider = figure.querySelector<HTMLInputElement>("#rn-activity")!;
const output = figure.querySelector<HTMLOutputElement>("output")!;
const rows: { activity: number; x: number; positions: [string, string]; estimates: [string, string]; difference: string }[] =
  JSON.parse(output.dataset.phaseRows!);
const mark = figure.querySelector("[data-phase-mark]")!;
const values = output.querySelectorAll("b");

function showActivity() {
  const row = rows[slider.valueAsNumber - Number(slider.min)]!;
  mark.setAttribute("transform", `translate(${row.x} 0)`);
  mark.querySelector("circle")!.setAttribute("cy", row.positions[0]);
  mark.querySelector("rect")!.setAttribute("transform", `translate(0 ${row.positions[1]})`);
  figure.querySelector("[data-phase-value]")!.textContent = String(row.activity);
  [values[0]!.textContent, values[1]!.textContent, values[2]!.textContent] = [...row.estimates, row.difference];
}

slider.addEventListener("input", showActivity);
showActivity();
slider.hidden = false;
export {};
