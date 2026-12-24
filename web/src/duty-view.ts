/** Extend the local paired-scan lab with a conditional load on the finished pad. */
import { exampleDuty, heatDuty, type DutyReport } from "./heat-duty";
import { exactOf, outward, roundedText } from "./figures/shared";
import type { Answer } from "./figures/engine";

const labels = [
  "Pad area · m²", "Thickness · mm", "Specific heat · J/(kg·K)", "Conductivity · W/(m·K)",
  "Resistance · m²K/W", "Max rise · K", "Flux · W/m²", "Duration · s",
];

export function dutyPanel() {
  return `<section class="budget duty" id="duty" hidden>
    <h2>Can the pad absorb heat for the whole duty?</h2>
    <p>Try a constant heat flux into the whole pad. The rear and sides are insulated.
      The source can warm up to the specified rise above the initial pad temperature.</p>
    <form id="duty-form">
      <fieldset><legend>Illustrative loads on the current article</legend>
        <div class="row"><button type="button" data-duty="base">25 mm pad</button>
          <button type="button" data-duty="thin">10 mm cushion</button>
          <button type="button" data-duty="curve">Same heat, two curves</button>
          <button type="button" data-duty="middle">35 W/m²</button>
          <button type="button" data-duty="light">10 W/m²</button></div>
        <div class="duty-inputs">${labels.map((label, i) => `<label>${label}
          <input type="text" name="d${i}" inputmode="decimal" autocomplete="off" value="${exampleDuty[i]}"></label>`).join("")}</div>
        <div class="row"><button id="duty-submit">Check heat duty</button>
          <span id="duty-state" role="status"></span></div>
      </fieldset>
    </form>
    <div id="duty-result" hidden>
      <div id="duty-title"></div>
      <p id="duty-detail"></p>
      <div id="duty-chart">
        ${["Requested duration", "Storage limit", "Conduction limit"].map(s =>
          `<div class="bar"><div>${s}<strong></strong></div><span aria-hidden="true"><i></i></span></div>`).join("")}
      </div>
      <p id="duty-energy"></p>
      <p id="duty-bound"></p>
      <div class="row"><button id="duty-try">Try lower flux</button>
        <button id="duty-save" disabled>Save heat duty ↓</button></div>
      <details><summary>Thermal bounds · JSON</summary><pre id="duty-raw"></pre></details>
    </div>
    <details><summary>What the two limits mean</summary>
      <p>This asks about one unbroken duty. Loaded thickness and area describe the same uniformly filled pad.
        The inputs are hypothetical. Use the specific heat of the whole pad excluding transition heat, constant
        thermal conductivity, fixed contact resistance and a uniform initial temperature.</p>
      <p>Subtract the contact drop (flux × resistance) from the maximum rise. Assume the whole pad can warm
        that far and use all the first melting heat. Even that generous storage ceiling can fall short.
        The conduction test also limits how far heat can penetrate during the duty.</p>
      <p>For a sufficient condition, ignore all latent heat and use the lowest finished mass.
        Consider the front part of the pad alone, insulated at the cut. Its surface rise above the mean
        is bounded by the flux times one third of that part’s thermal resistance. The calculation checks
        the whole thickness and fractions 1/n to find the tightest such bound. It keeps the pad intact.</p>
      <p>The model allows additional, smoothly increasing or constant equilibrium enthalpy within the
        full melt budget of a single capsule slot. It excludes other transitions, rear transfer, phase lag,
        internal heating and changing geometry.
        Check the loaded properties, surface and rear temperatures and heat flux on the actual pad.
        No recovery, comfort or product verdict.</p>
    </details>
  </section>`;
}

const upper = (v: string) => roundedText(v, 2, true, true).replace(/\.?0+$/, "");
const show = (v: string) => outward(v, v, 2, { trim: true, group: true });

function bars(container: HTMLElement, report: DutyReport) {
  const caps = report.positive_drive;
  container.hidden = !caps;
  if (!caps) return;
  const values = [report.duty.duration_s!, caps.capacity_time_upper_s, caps.conduction_time_upper_s];
  const fractions = values.map(v => exactOf(v));
  const [p, q] = fractions.reduce(([a, b], [c, d]) => a * d < b * c ? [c, d] : [a, b]);
  container.querySelectorAll<HTMLElement>(".bar").forEach((row, i) => {
    const value = values[i]!, [n, d] = fractions[i]!;
    row.querySelector("strong")!.textContent = (i === 0 ? show(value) : "≤ " + upper(value)) + " s";
    row.querySelector("i")!.style.width = Number(n * q * 10000n / (p * d)) / 100 + "%";
  });
}

export function connectDuty(save: (name: string, text: string, type: string) => void, syncInputs: () => void) {
  const section = document.querySelector<HTMLElement>("#duty");
  if (!section) return () => {};
  const get = (id: string) => document.getElementById("duty-" + id)!;
  const fields = Array.from(section.querySelectorAll("input"));
  const choices = Array.from(section.querySelectorAll<HTMLButtonElement>("[data-duty]"));
  type Documents = { weighed: Answer; recipe: Answer };
  const download = get("save") as HTMLButtonElement;
  let feed: Documents | undefined;
  let checked: { values: string[]; reply: string; lower: string } | undefined;

  function clear(message = "") {
    checked = undefined;
    download.disabled = true;
    get("result").hidden = get("chart").hidden = true;
    for (const id of ["title", "detail", "energy", "bound", "raw"]) get(id).textContent = "";
    for (const el of get("chart").querySelectorAll("strong")) el.textContent = "";
    get("state").textContent = message;
  }
  function calculate() {
    syncInputs();
    clear();
    if (!feed) return;
    try {
      const values = fields.map(f => f.value);
      const response = heatDuty(feed.weighed, feed.recipe, values);
      const r = response.json as DutyReport;
      if (response.status || r.calculation !== "heat-duty") throw Error("Unexpected duty response.");
      get("state").textContent = "Estimated · one duty · no admission";
      const capped = r.positive_drive;
      const strong = r.verdict === "Sufficient", weak = r.verdict === "Excluded";
      get("title").textContent = weak ? "Duty ruled out" : strong ? "Sufficient in this model" : "Still unresolved";
      get("title").className = strong ? "inside" : weak ? "outside" : "";
      get("detail").textContent = !capped ? "Contact alone consumes the available temperature rise."
        : weak ? `${r.limits.includes("storage") ? "Storage falls short." : "Storage alone leaves this open."} ${r.limits.includes("conduction") ? "Heat cannot move in fast enough. " : ""}At most ${upper(r.duration_upper_s)} s under these assumptions.`
        : strong ? `The source needs at most ${upper(r.source_rise_sufficient_K)} K of rise even with no latent contribution.`
        : r.opposing_curves ? `The same full heat permits opposite answers. A transition entirely above the ceiling comes too late. Spreading half of it evenly over the allowed rise would work with at most ${upper(r.opposing_curves.distributed.source_rise_sufficient_K)} K of source rise. Measure how much the pad absorbs as it warms.`
        : "Neither upper limit rules the duty out. The sensible heat calculation cannot guarantee it. Measure the temperature and heat uptake during contact.";
      bars(get("chart"), r);
      get("energy").textContent = `Demand ${show(r.required_J_m2)} J/m². ` + (capped ?
        `Sensible storage ≤ ${upper(capped.sensible_upper_J_m2)} J/m². ` : "") +
        `Full melting heat ≤ ${upper(r.full_latent_upper_J_m2)} J/m². Rear export 0 J/m².`;
      const step = roundedText(r.sufficient_flux_W_m2, 3, false).replace(/\.?0+$/, "");
      const lower = step === "0" ? r.sufficient_flux_W_m2 : step;
      get("bound").textContent = strong ? "" : `One sufficient flux for the same duration is ${lower} W/m². The smallest change is unknown.`;
      get("try").hidden = strong;
      get("raw").textContent = JSON.stringify(r, null, 2);
      checked = { values, reply: response.line + "\n", lower };
      download.disabled = false;
      get("result").hidden = false;
    } catch (e) {
      clear("FCHEM-IO-BRIDGE · " + (e instanceof Error ? e.message : String(e)) + " Check the inputs.");
    }
  }
  function mark(choice?: HTMLButtonElement) {
    choices.forEach(button => button.setAttribute("aria-pressed", String(choice === button)));
  }
  choices.forEach(button => button.addEventListener("click", () => {
    const inputs = [...exampleDuty];
    if (button.dataset.duty === "thin" || button.dataset.duty === "curve") [inputs[0], inputs[1]] = ["0.324", "10"];
    if (button.dataset.duty === "curve") inputs[6] = "6";
    if (button.dataset.duty === "middle") inputs[6] = "35";
    if (button.dataset.duty === "light") inputs[6] = "10";
    fields.forEach((f, i) => f.value = inputs[i]!);
    mark(button);
    calculate();
  }));
  get("form").addEventListener("submit", event => { event.preventDefault(); calculate(); });
  function changed() {
    mark();
    clear("Inputs changed. Check the duty again.");
  }
  // Restoring form values can bypass the input event. Never reuse a result for a different load.
  function current() {
    syncInputs();
    const values = checked?.values;
    if (values && fields.some((field, i) => field.value !== values[i])) changed();
    return checked;
  }
  get("form").addEventListener("input", changed);
  get("try").addEventListener("click", () => {
    const result = current();
    if (!result) return;
    fields[6]!.value = result.lower;
    mark();
    calculate();
    get("submit").focus({ preventScroll: true });
  });
  download.addEventListener("click", () => {
    const result = current();
    if (result) save("heat-duty.json", result.reply, "application/json");
  });
  mark(choices[0]);
  return (answer?: Documents) => {
    clear();
    feed = answer;
    section.hidden = document.getElementById("jump-duty")!.hidden = !feed;
    if (feed) calculate();
  };
}
