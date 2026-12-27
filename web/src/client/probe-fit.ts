import { frac, outward } from "../figures/shared";
import { probeReader, type ProbeModel, type ProbeResult } from "../probe-fit";

type Fit = ProbeResult["stable"]["between"];
function call(result: Fit) {
  if (result.refusal) return "No fit";
  return result.last_use === "positive" ? "Layered wins" : result.last_use === "nonpositive" ? "No gain" : "Undecided";
}

function explain(result: Fit) {
  if (result.refusal) return result.reason + " " + result.repair;
  if (result.last_use === "ambiguous") return "Both outcomes fit. Measure the heat absorbed by each foam on contact three.";
  return result.last_use === "positive" ? "Every match favors the layered foam." : "No match gives the layered foam an advantage.";
}

function witness(result: Fit) {
  if (result.refusal) return result.reason;
  return [result.min, result.max].map(({ cases, fit_cells, heat_cells, fraction, resistance_m2K_W }, i) => {
    const where = fraction === "0" || fraction === "1" ? "case " + cases[Number(fraction)] :
      `between cases ${cases.join(" and ")}`;
    return `${i ? "High" : "Low"} end at about ${frac(resistance_m2K_W).toFixed(6)} m² K/W, ${where}. ` +
      `Readings fit on ${fit_cells} cells, heat from ${heat_cells}.`;
  }).join(" ");
}

function limits(fit: Fit) {
  return fit.refusal ?? outward(fit.min!.gain_J_m2, fit.max!.gain_J_m2, 2).replace("–", " to ").replaceAll("-", "−");
}

function render(group: HTMLElement, estimates: ProbeResult["stable"]) {
  const details = group.querySelector("[data-witness]")!;
  details.replaceChildren();
  const restricted = group.querySelector<HTMLElement>("[data-restricted]")!;
  restricted.hidden = !estimates.conditioned;
  const joins = restricted.querySelector("[data-joins]")!;
  joins.replaceChildren();
  for (const key of ["points", "between", "conditioned"] as const) {
    const fit = estimates[key];
    if (!fit) continue;
    const row = group.querySelector(`[data-model-fit="${key}"]`)!;
    row.querySelector("strong")!.textContent = call(fit);
    row.querySelector("[data-limits]")!.textContent = limits(fit);
    const paragraph = document.createElement("p");
    const method = { points: "Sampled points", between: "With interpolation", conditioned: "With face limits" };
    paragraph.textContent = method[key] + ". " + witness(fit);
    details.append(paragraph);
  }
  if (!estimates.conditioned?.by_interface.length) return;
  for (const fit of estimates.conditioned.by_interface) {
    const p = document.createElement("p");
    const label = fit.interface_m2K_W === 0 ? "Perfect buried join" : `Buried join at ${fit.interface_m2K_W} m² K/W`;
    p.textContent = `${label} · ${call(fit)}` + (fit.refusal ? ". " + fit.reason : ` · ${limits(fit)} J/m²`);
    joins.append(p);
  }
  const note = document.createElement("p");
  note.textContent = "These are separate models of the join inside the foam. Intermediate joins are untested.";
  joins.append(note);
}

function showHeatCheck(box: Element, answer: ProbeResult) {
  const heat = answer.third_contact!;
  const [lo, hi] = heat.difference_J_m2;
  const title = document.createElement("strong");
  const gain = outward(lo!, hi!, 3).replace("–", " to ").replaceAll("-", "−");
  title.textContent = "Heat difference " + gain + " J/m²";
  box.replaceChildren(title);
  for (const key of ["free", "stable"] as const) {
    const result = answer[key].heat_check!;
    const p = document.createElement("p");
    const name = key === "free" ? "Free error" : "Stable offsets";
    if (result.joint_check === "no_fit") {
      p.textContent = name + " · No temperature fit. " + result.reason;
    } else {
      const sign = {
        agrees: "The sign agrees.",
        wrong: "The sign is wrong.",
        ambiguous_forecast: "The forecast leaves the sign open.",
        unresolved_measurement: "The heat error leaves the sign open.",
      }[result.sign_check];
      const pair = result.joint_check === "compatible" ? "One history fits both heats." :
        "No single history fits both heats. Check the meter and interfaces.";
      p.textContent = name + " · " + sign + " " + pair;
    }
    box.append(p);
  }
}

export function editProbeReadings(panel: HTMLDetailsElement, picker: HTMLSelectElement) {
  const model: ProbeModel = JSON.parse(panel.dataset.model!);
  const schedules: number[][] = JSON.parse(panel.dataset.preset!);
  const read = probeReader(model);
  const rows = [...panel.querySelectorAll(".rn-sample")].map(row => {
    const [check, layered, uniform] = row.querySelectorAll("input");
    return { check: check!, layered: layered!, uniform: uniform! };
  });
  const feedback = panel.querySelector("[data-probe-message]")!;
  const source = panel.querySelector("[data-reading-source]")!;
  const results = panel.querySelector<HTMLElement>("[data-probe-results]")!;
  const lower = panel.querySelector<HTMLInputElement>("[data-face-low]")!;
  const upper = panel.querySelector<HTMLInputElement>("[data-face-high]")!;
  const heatField = (key: string) => panel.querySelector<HTMLInputElement>(`[data-heat="${key}"]`)!;
  const layered = heatField("layered"), uniform = heatField("uniform");
  const separate = heatField("separate"), common = heatField("common");
  const heatStatus = panel.querySelector("[data-heat-status]")!;
  const download = panel.querySelector<HTMLButtonElement>("[data-save-probe]")!;
  let example = 39;

  function clearHeat() {
    layered.value = uniform.value = separate.value = common.value = "";
  }

  function update() {
    download.disabled = false;
    const selected = rows.flatMap(({ check, layered, uniform }, index) => {
      layered.disabled = uniform.disabled = !check.checked;
      return check.checked ? [{ index, layered: layered.value, uniform: uniform.value }] : [];
    });
    const original = selected.length && selected.every(({ index, layered, uniform }) => {
      const reference = model.grids[1].pairs_K[index]![example];
      return reference && layered === String(reference[0]) && uniform === String(reference[1]);
    });
    const label = original ? `Simulation · case ${example}` : "Entered readings";
    source.textContent = `Estimated · ${label} · ${selected.length} ${selected.length === 1 ? "pair" : "pairs"}`;
    try {
      const lo = lower.value.trim(), hi = upper.value.trim();
      const band = lo || hi ? [lo, hi] as const : undefined;
      const origin = original ? `Illustrative simulation, record 5, case ${example}` :
        "Entered in the paired temperature calculator. Source and calibration unverified.";
      const provenance = origin + (band ? " Layered face limits supplied separately, unverified." : "");
      let answer: ProbeResult;
      const heat = { layered: layered.value.trim(), uniform: uniform.value.trim(),
        separate: separate.value.trim(), common: common.value.trim() };
      if (Object.values(heat).some(Boolean)) {
        try {
          answer = read(selected, provenance, band, heat);
        } catch (error) {
          // Retain an exportable early record only if it still fits the input schema.
          answer = read(selected, provenance, band);
          download.disabled = true;
          heatStatus.textContent = error instanceof Error ? error.message : "Check all four heat fields.";
        }
        if (answer.third_contact) showHeatCheck(heatStatus, answer);
      } else {
        answer = read(selected, provenance, band);
        heatStatus.textContent = "Enter both heats and both error limits, or try the example.";
      }
      const free = answer.free.conditioned ?? answer.free.between;
      const stable = answer.stable.conditioned ?? answer.stable.between;
      const both = free.last_use === stable.last_use && free.reason === stable.reason;
      const method = band ? `With face resistance ${lo === hi ? lo : lo + " to " + hi} m² K/W` : "With interpolation";
      feedback.textContent = both ? method + ", " + explain(free).replace(/^./, c => c.toLowerCase()) :
        method + " and free error, " + explain(free).replace(/^./, c => c.toLowerCase()) +
        " With stable offsets, " + explain(stable).replace(/^./, c => c.toLowerCase());
      if (download.disabled) feedback.textContent += " Complete or clear the heat fields to save the comparison.";
      for (const name of ["free", "stable"] as const) render(results.querySelector(`[data-error="${name}"]`)!, answer[name]);
      results.hidden = false;
      return answer;
    } catch (error) {
      results.hidden = true;
      heatStatus.replaceChildren();
      feedback.textContent = error instanceof Error ? error.message : "Check both temperatures on each selected row.";
    }
  }

  function save(record: boolean) {
    const answer = update();
    if (!answer || (!record && download.disabled)) return;
    const data = JSON.stringify(record ? answer.readings : answer, null, 2) + "\n";
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([data], { type: "application/json" }));
    link.download = record ? "probe-readings.json" : "probe-comparison.json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  }

  panel.addEventListener("input", update);
  for (const button of panel.querySelectorAll<HTMLButtonElement>("[data-heat-example]")) {
    button.addEventListener("click", () => {
      const shift = Number(button.dataset.heatExample);
      const pair = model.grids[1].front_J_m2[39]!;
      layered.value = (pair[0] + shift).toFixed(6);
      uniform.value = (pair[1] + shift).toFixed(6);
      separate.value = "0.05";
      common.value = "3";
      update();
    });
  }
  panel.querySelector("[data-heat-clear]")!.addEventListener("click", () => {
    clearHeat();
    update();
  });
  panel.querySelector("[data-load]")!.addEventListener("click", () => {
    example = Number(picker.value);
    clearHeat();
    lower.value = upper.value = "";
    rows.forEach(({ layered, uniform }, i) => {
      const pair = model.grids[1].pairs_K[i]![example]!;
      layered.value = String(pair[0]);
      uniform.value = String(pair[1]);
    });
    update();
  });
  panel.querySelector("[data-clear]")!.addEventListener("click", () => {
    example = -1;
    clearHeat();
    lower.value = upper.value = "";
    for (const row of rows) row.layered.value = row.uniform.value = "";
    update();
  });
  for (const button of panel.querySelectorAll<HTMLButtonElement>("[data-face-example]")) {
    button.addEventListener("click", () => {
      const [lo = "", hi = ""] = button.dataset.faceExample!.split(" ");
      lower.value = lo;
      upper.value = hi;
      update();
    });
  }
  for (const button of panel.querySelectorAll<HTMLButtonElement>("[data-schedule]")) {
    button.addEventListener("click", () => {
      const active = schedules[Number(button.dataset.schedule)]!;
      rows.forEach(({ check }, i) => { check.checked = active.includes(i); });
      update();
    });
  }
  panel.querySelector("[data-save-readings]")!.addEventListener("click", () => save(true));
  download.addEventListener("click", () => save(false));
  for (const link of document.querySelectorAll<HTMLAnchorElement>('a[href="#probe-reader"]')) {
    link.addEventListener("click", () => { panel.open = true; });
    link.hidden = false;
  }
  function followAnchor() {
    if (location.hash === "#probe-reader" || location.hash === "#probe-answer") {
      panel.open = true;
      document.getElementById(location.hash.slice(1))!.scrollIntoView();
    }
  }
  window.addEventListener("pageshow", update);
  window.addEventListener("hashchange", followAnchor);
  panel.hidden = false;
  followAnchor();
  update();
}
