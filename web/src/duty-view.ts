/** Extend the local paired-scan lab with a conditional load on the finished pad. */
import { cmp, text, times } from "./batch-math";
import { exampleDuty, fluxInput, heatDuty, type FamilyReport, type HeatReport } from "./heat-duty";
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
          <button type="button" data-duty="light">10 W/m²</button>
          <button type="button" data-duty="wide">Wide range · 1 W/m² steps</button>
          <button type="button" data-duty="tight">Tighter range · 5 W/m² steps</button></div>
        <p>For thickness, specific heat, conductivity and resistance, enter one value or a range
          such as <code>9..11</code> mm. The weighing, area and duty stay the same throughout the range.</p>
        <div class="duty-inputs">${labels.map((label, i) => `<label>${label}
          <input type="text" name="d${i}" inputmode="decimal" autocomplete="off" value="${exampleDuty[i]}"></label>`).join("")}</div>
        <div class="row">
          <label>Controller step · W/m²
            <input type="text" id="duty-step" inputmode="decimal" autocomplete="off"
              placeholder="Optional" aria-describedby="duty-step-note"></label>
          <p id="duty-step-note">Check positive whole steps up to the requested flux.
            Leave blank for continuous adjustment.</p>
        </div>
        <details id="duty-window">
          <summary>Use a partial melting curve or find a useful measurement</summary>
          <p>For a first heating from the same initial pad temperature, enter a rise in K and two
            bounds on the fraction of full melting heat absorbed by then. Use equilibrium values.
            A repeat scan or the fraction of an instrument signal recorded so far cannot supply these bounds.</p>
          <label for="duty-points">Pad rise in K · lower fraction · upper fraction</label>
          <textarea id="duty-points" rows="3" spellcheck="false" autocomplete="off"
            aria-describedby="duty-how" placeholder="8 0.30 1"></textarea>
          <p id="duty-how">One row per rise, in increasing order, up to 32 rows.
            Enter 30% as 0.30. Leave blank to use only the full heat.</p>
          <div class="row"><button id="duty-guide" type="button">Find useful readings</button>
            <button id="duty-early" type="button">Try 30% by 8 K</button>
            <button id="duty-late" type="button">Try at most 15% by 12 K</button>
            <button id="duty-reset" type="button">Clear curve</button></div>
          <p>The two examples replace the current rows. They keep your duty settings.
            Try each with <strong>Same heat, two curves</strong> above. Choosing a load clears the rows.</p>
        </details>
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
      <p id="duty-measurement" hidden></p>
      <div id="duty-menu" hidden>
        <p id="duty-dial"></p>
        <dl>
          <dt>Sufficient</dt><dd id="duty-works"></dd>
          <dt>Unresolved</dt><dd id="duty-gap"></dd>
          <dt>Ruled out</dt><dd id="duty-fails"></dd>
        </dl>
      </div>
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
      <p>With partial heating data, the face can warm only by the source rise less the contact drop.
        Any upper bound there or later limits storage. At the instant the face first reaches that ceiling,
        temperature can fall by at most flux × depth / conductivity into the pad. That gives a minimum
        depth that reaches each earlier reading. When the lower bound rises from 20% to 30%,
        we count only the extra ten percentage points at the second depth.</p>
      <p>For a range, the exclusion test gives the pad its largest heat capacity and conductivity,
        smallest thickness and least contact resistance. The sufficient test takes the opposite limits.
        The limits need not occur together. The result applies only to pads within all the entered bounds.
        The closest setting is established only when the next higher step is ruled out.</p>
      <p>The model allows additional, smoothly increasing or constant equilibrium enthalpy within the
        full melt budget of a single capsule slot. It excludes other transitions, rear transfer, phase lag,
        internal heating and changing geometry.
        Check the loaded properties, surface and rear temperatures and heat flux on the actual pad.
        No recovery, comfort or product verdict.</p>
    </details>
  </section>`;
}

// Stay outward of the exact bound without changing which side of a
// threshold it falls on. Keep the rational if a decimal cannot do both.
function dutyBound(v: string, limit: string | undefined, upper: boolean) {
  const threshold = limit === undefined ? undefined : exactOf(limit);
  const side = (x: string) => {
    if (!threshold) return 0;
    const diff = cmp(exactOf(x), threshold);
    return diff < 0n ? -1 : diff > 0n ? 1 : 0;
  };
  const expected = side(v);
  for (const places of upper ? [2, 4, 6, 9, 12] : [4, 6, 9, 12]) {
    if (threshold && side(roundedText(v, places, upper)) !== expected) continue;
    return roundedText(v, places, upper, true).replace(/\.?0+$/, "");
  }
  return v;
}
export const dutyUpper = (v: string, limit?: string) => dutyBound(v, limit, true);
export const dutyLower = (v: string, limit: string) => dutyBound(v, limit, false);
const show = (v: string) => outward(v, v, 12, { trim: true, group: true });

function bars(container: HTMLElement, report: HeatReport) {
  const caps = ("family" in report ? report.exclusion_bound : report).positive_drive;
  container.hidden = !caps;
  if (!caps) return;
  const values = [report.duty.duration_s!, caps.capacity_time_upper_s, caps.conduction_time_upper_s];
  const fractions = values.map(v => exactOf(v));
  const [p, q] = fractions.reduce(([a, b], [c, d]) => a * d < b * c ? [c, d] : [a, b]);
  container.querySelectorAll<HTMLElement>(".bar").forEach((row, i) => {
    const value = values[i]!, [n, d] = fractions[i]!;
    row.querySelector("strong")!.textContent = (i === 0 ? show(value) : "≤ " + dutyUpper(value, report.duty.duration_s)) + " s";
    row.querySelector("i")!.style.width = Number(n * q * 10000n / (p * d)) / 100 + "%";
  });
}

// Round each displayed trigger in the direction that keeps it valid.
function windowText(report: HeatReport) {
  const curve = report.melt_window;
  const cap = "family" in report ? report.exclusion_bound.at_ceiling : report.melt_window?.at_ceiling;
  const floorCase = "family" in report ? report.sufficiency_bound.at_ceiling : report.melt_window?.at_ceiling;
  if (!curve || !cap) return "";
  const demand = "family" in report ? report.sufficiency_bound.required_J_m2 : report.required_J_m2;
  const parts = [];
  if (floorCase) parts.push(`At the face limit the pad would have absorbed at least ${dutyLower(floorCase.total_at_ceiling_lower_J_m2, demand)} J/m².`);
  parts.push(`Accessible melting heat is at most ${dutyUpper(cap.accessible_latent_upper_J_m2)} J/m².`);
  if (report.verdict === "Indeterminate") {
    // Rounding outward may move a proposed reading across an existing
    // constraint. Show a trigger only if the displayed pair is still possible.
    const before = (a: string, b: string) => cmp(exactOf(a), exactOf(b)) < 0n;
    const digits = [4, 6, 9, 12];
    const needed = cap.necessary_fraction_at_face_ceiling;
    if (needed) for (const d of digits) {
      const rise = roundedText(cap.face_rise_K, d, true).replace(/\.?0+$/, "");
      const amount = roundedText(needed, d, false).replace(/\.?0+$/, "");
      if (amount !== "0" && curve.readings.every(p => before(rise, p.pad_rise_K) || before(p.fraction[0]!, amount))) {
        parts.push(`Less than ${amount} of the full melting heat by a pad rise of ${rise} K rules out this duty.`);
        break;
      }
    }
    const target = floorCase?.one_sufficient_reading;
    if (target) for (const d of digits) {
      const rise = roundedText(target.by_pad_rise_K, d, false).replace(/\.?0+$/, "");
      const amount = roundedText(target.fraction_at_least, d, true).replace(/\.?0+$/, "");
      if (rise !== "0" && curve.readings.every(p => before(p.pad_rise_K, rise) || !before(p.fraction[1]!, amount))) {
        parts.push(`At least ${amount} by ${rise} K would suffice.`);
        break;
      }
    }
  }
  return parts.join(" ");
}

function windowArgs(raw: string, guide: boolean) {
  if (raw.length > 4096) throw Error("Keep the curve within 4,096 characters.");
  if (!raw.trim()) return guide ? ["--melt-window"] : [];
  const values = ["--melt-window"];
  for (const row of raw.trim().split(/\r?\n/)) {
    const fields = row.trim().split(/\s+/);
    if (fields.length !== 3) throw Error("Give a rise in K and two fractions on each row.");
    values.push(...fields);
  }
  return values;
}

function dialText(get: (id: string) => HTMLElement, dial: NonNullable<FamilyReport["controller"]>) {
  const { step_W_m2: step, requested_tick: end, sufficient_through: safe, unresolved_ticks: gap,
    excluded_from: excluded, decrease } = dial;
  // A step has at most twelve decimal places. All displayed endpoints can be entered exactly.
  const at = (i: number) => text(times(exactOf(step), [BigInt(i), 1n]));
  const band = (a: number, b = a) => outward(at(a), at(b), 12, { trim: true }) + " W/m²";
  get("menu").hidden = false;
  get("dial").textContent = "Controller settings in steps of " + band(1);
  get("works").textContent = safe ? band(1, safe.tick) : "None established";
  get("gap").textContent = gap ? band(...gap) : "None";
  get("fails").textContent = excluded ? band(excluded.tick, end) : "None established";
  if (!safe) {
    get("bound").textContent = gap ? "No positive setting is known to work. Try a finer step or narrow the uncertainty."
      : "Every positive setting on this dial is ruled out.";
  } else if (decrease) {
    const change = `Reducing the flux by ${band(decrease.ticks)} to ${band(safe.tick)} suffices.`;
    const required = decrease.necessary_at_least_ticks;
    get("bound").textContent = change + (decrease.minimum_on_this_dial !== null
      ? " The next higher setting fails, so this is the smallest reduction on this dial."
      : " A smaller reduction may also work." + (required ? ` At least ${band(required)} of reduction is necessary.` : ""));
    return decrease.to_W_m2;
  }
  return "";
}

export function connectDuty(save: (name: string, text: string, type: string) => void, syncInputs: () => void) {
  const section = document.querySelector<HTMLElement>("#duty");
  if (!section) return () => {};
  const get = (id: string) => document.getElementById("duty-" + id)!;
  const fields = Array.from(section.querySelectorAll<HTMLInputElement>(".duty-inputs input"));
  const step = get("step") as HTMLInputElement;
  const points = get("points") as HTMLTextAreaElement;
  const choices = Array.from(section.querySelectorAll<HTMLButtonElement>("[data-duty]"));
  type Documents = { weighed: Answer; recipe: Answer };
  const download = get("save") as HTMLButtonElement;
  let feed: Documents | undefined;
  let checked: { values: string[]; step: string; curve: string; reply: string; lower: string } | undefined;

  function clear(message = "") {
    checked = undefined;
    download.disabled = true;
    get("result").hidden = get("chart").hidden = get("menu").hidden = true;
    for (const id of ["title", "detail", "energy", "measurement", "dial", "works", "gap", "fails", "bound", "raw"])
      get(id).textContent = "";
    for (const el of get("chart").querySelectorAll("strong")) el.textContent = "";
    get("state").textContent = message;
  }
  function calculate(guide = false) {
    syncInputs();
    clear();
    if (!feed) return;
    try {
      const values = fields.map(f => f.value);
      const dial = step.value ? ["--flux-step", step.value] : [];
      const response = heatDuty(feed.weighed, feed.recipe, [...values, ...dial, ...windowArgs(points.value, guide)]);
      const r = response.json as HeatReport;
      if (response.status || r.calculation !== "heat-duty") throw Error("Unexpected duty response.");
      get("state").textContent = "Estimated · one duty · no admission" +
        (r.melt_window?.readings.length ? " · conditional on the entered curve bounds" : "");
      const family = "family" in r;
      const necessary = family ? r.exclusion_bound : r;
      const enough = family ? r.sufficiency_bound.sufficient_by : r.melt_window?.sufficient_by;
      const capped = necessary.positive_drive;
      const strong = r.verdict === "Sufficient", weak = r.verdict === "Excluded";
      get("title").textContent = family
        ? weak ? "Ruled out across the range" : strong ? "Sufficient across the range" : "Range still unresolved"
        : weak ? "Duty ruled out" : strong ? "Sufficient in this model" : "Still unresolved";
      get("title").className = strong ? "inside" : weak ? "outside" : "";
      get("detail").textContent = !capped ? "Contact alone consumes the available temperature rise."
        : weak ? `${necessary.limits.includes("storage") ? "Storage falls short." : "Storage alone leaves this open."} ` +
          (necessary.limits.includes("conduction") ? "Heat cannot move in fast enough. " : "") +
          `At most ${dutyUpper(necessary.duration_upper_s, r.duty.duration_s)} s under these assumptions.`
        : enough === "first reaching the face ceiling"
          ? "The pad cannot reach the face limit before the duty ends under these melting bounds."
        : strong ? `The source needs at most ${dutyUpper((family ? r.sufficiency_bound : r).source_rise_sufficient_K, r.duty.source_rise_K)} K of rise even with no latent contribution.`
        : family ? "The bounds leave this duty open. Measure the loaded properties and the heat absorbed during contact."
        : r.opposing_curves ? `The same full heat permits opposite answers. A transition entirely above the ceiling comes too late. Spreading half of it evenly over the allowed rise would work with at most ${dutyUpper(r.opposing_curves.distributed.source_rise_sufficient_K, r.duty.source_rise_K)} K of source rise. Measure how much the pad absorbs as it warms.`
        : "Neither upper limit rules the duty out. The sensible heat calculation cannot guarantee it. Measure the temperature and heat uptake during contact.";
      const measurement = windowText(r);
      get("measurement").textContent = measurement;
      get("measurement").hidden = !measurement;
      bars(get("chart"), r);
      get("energy").textContent = `Demand ${show(necessary.required_J_m2)} J/m². ` + (capped ?
        `Sensible storage ≤ ${dutyUpper(capped.sensible_upper_J_m2, necessary.required_J_m2)} J/m². ` : "") +
        `Full melting heat ≤ ${dutyUpper(r.full_latent_upper_J_m2)} J/m². ` +
        (capped && necessary.limits.includes("storage") ?
          `Total storage ≤ ${dutyUpper(capped.storage_upper_J_m2, necessary.required_J_m2)} J/m². ` : "") +
        "Rear export 0 J/m².";
      let lower = "";
      if (family && r.controller) lower = dialText(get, r.controller);
      else if (r.lower_duty) {
        const flux = r.lower_duty.flux_W_m2;
        const decimal = roundedText(flux, 3, false).replace(/\.?0+$/, "");
        lower = decimal === "0" || decimal.split(".")[0]!.length > 12 ? fluxInput(flux) : decimal;
        get("bound").textContent = `One sufficient flux for the same duration is ${lower} W/m². The smallest change is unknown.`;
      }
      get("try").hidden = !lower;
      get("raw").textContent = JSON.stringify(r, null, 2);
      checked = { values, step: step.value, curve: points.value, reply: response.line + "\n", lower };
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
    step.value = "";
    if (button.dataset.duty === "wide" || button.dataset.duty === "tight") {
      const wide = button.dataset.duty === "wide";
      inputs[0] = "0.324";
      inputs[1] = "9..11";
      inputs[2] = wide ? "1500..1800" : "1650..1700";
      inputs[3] = wide ? "0.034..0.046" : "0.036..0.042";
      inputs[4] = wide ? "0.02..0.05" : "0.02..0.04";
      step.value = wide ? "1" : "5";
    }
    points.value = "";
    fields.forEach((f, i) => f.value = inputs[i]!);
    mark(button);
    calculate();
  }));
  get("guide").addEventListener("click", () => calculate(true));
  for (const [id, value] of [["early", "8 0.30 1"], ["late", "12 0 0.15"], ["reset", ""]] as const) {
    get(id).addEventListener("click", () => {
      points.value = value;
      mark();
      calculate();
    });
  }
  get("form").addEventListener("submit", event => { event.preventDefault(); calculate(); });
  function changed() {
    mark();
    clear("Inputs changed. Check the duty again.");
  }
  // Restoring form values can bypass the input event. Never reuse a result for a different load.
  function current() {
    syncInputs();
    const values = checked?.values;
    if (values && (points.value !== checked?.curve || step.value !== checked?.step ||
        fields.some((field, i) => field.value !== values[i]))) changed();
    return checked;
  }
  get("form").addEventListener("input", changed);
  get("form").addEventListener("change", current);
  get("raw").closest("details")?.addEventListener("toggle", current);
  window.addEventListener("pageshow", () => { if (checked) current(); });
  get("try").addEventListener("click", () => {
    const result = current();
    if (!result?.lower) return;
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
    // A different weighing or recipe requires its own curve.
    if (!answer) points.value = "";
    feed = answer;
    section.hidden = document.getElementById("jump-duty")!.hidden = !feed;
    if (feed) calculate();
  };
}
