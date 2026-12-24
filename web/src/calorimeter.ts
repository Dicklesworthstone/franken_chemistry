/** Render the same worked example at build time and as the controls change. */
import { escape } from "./html";
import { title } from "./parts";
import { initial, scan, type HeatingInputs, type Result } from "./scan-model";

const printed = new Intl.NumberFormat("en-US", { maximumSignificantDigits: 12 });
function show(x: number, digits = 2) {
  if (x !== 0 && (x < 0.01 || x >= 100000)) return x.toExponential(3);
  return x.toLocaleString("en-US", { minimumFractionDigits: digits, maximumFractionDigits: digits });
}

function plot(r: Result) {
  // The entire melting region of all six samples is inside this window. Outside it the model power is zero.
  const x = (t: number) => 120 * (Math.max(23, Math.min(28, t)) - 23);
  const y = (p: number) => 220 * (1 - p / r.peak_mW);
  const paths = (curve: Result["early"], style: string) => {
    const points = curve.trace.map(p => `${x(p.temperature_C)},${y(p.power_mW)}`);
    const partial = points.slice(0, curve.cutoff_index + 1);
    return `<g class="${style}">
      <polygon fill="currentColor" opacity=".14" points="${partial.join(" ")} ${x(r.request.cutoff_C)},220 0,220"/>
      <polyline fill="none" stroke="currentColor" vector-effect="non-scaling-stroke" stroke-width="3"
        points="${points.join(" ")}"${style === "sc-late" ? ' stroke-dasharray="8 5"' : ""}/></g>`;
  };
  const { cutoff_C } = r.request;
  const marker = cutoff_C < 23 || cutoff_C > 28 ? "" :
    `<line x1="${x(cutoff_C)}" x2="${x(cutoff_C)}" y1="-8" y2="220" stroke="var(--text)" stroke-width="1.6" vector-effect="non-scaling-stroke"/>`;
  return `<div class="sc-plot" role="img" aria-label="Excess power in milliwatts against temperature. Both curves rise from ${r.onset_C} °C to ${show(r.peak_mW)} mW at ${r.peak_C} °C and fall to zero at ${r.end_C} °C. Shading ends at ${cutoff_C} °C.">
    <div class="sc-axis"><span>${show(r.peak_mW)} mW</span><span>0</span></div>
    <div class="sc-frame">
      <svg aria-hidden="true" viewBox="0 0 600 220" preserveAspectRatio="none">
        ${[0, 120, 240, 360, 480, 600].map(left => `<line x1="${left}" x2="${left}" y2="220" stroke="var(--line-2)"/>`).join("")}
        ${paths(r.early, "sc-early")}${paths(r.late, "sc-late")}${marker}
      </svg>
      <div class="sc-ticks">${[23, 24, 25, 26, 27, 28].map(t => `<span>${t}°</span>`).join("")}</div>
    </div>
  </div>`;
}

export function reading(r: Result) {
  const { cutoff_C, mass_mg, area_mm2, specimen } = r.request;
  const amount = (name: string, cls: string, result: Result["early"]) =>
    `<div class="${cls}"><span>${name}</span><strong>${show(result.partial_mJ)} mJ</strong>
      <span>${show(result.partial_J_m2, 1)} J/m²</span></div>`;
  const gap = r.early.partial_mJ - r.late.partial_mJ;
  const description = cutoff_C <= r.onset_C ? "Neither curve has begun to absorb latent heat."
    : cutoff_C >= r.end_C ? "Both curves have reached the full heat of melting."
    : `The curves differ by <strong>${show(Math.abs(gap))} mJ</strong> at this temperature.`;
  return `<figcaption>${escape(specimen)} · ${mass_mg} mg on ${area_mm2} mm²</figcaption>
    <p class="sc-caption">Estimated latent heat absorbed by ${printed.format(cutoff_C)} °C</p>
    <div class="sc-readings">
      ${amount("Earlier", "sc-early", r.early)}${amount("Later", "sc-late", r.late)}
      <div><span>Full melt</span><strong>${show(r.total_mJ)} mJ</strong><span>${show(r.total_J_m2, 1)} J/m²</span></div>
    </div>
    ${plot(r)}
    <p class="sc-difference">${description}</p>
    <p class="rn-fine">The shaded area shows heat absorbed up to the cutoff. The plot zooms in on 23 to 28 °C.
      Both curves have zero excess power elsewhere in the scan.</p>`;
}

export function sourceRows(r: Result, catalog: string) {
  const { heat, onset, peak, end } = r.published;
  const row = (label: string, input: typeof heat, value: string) => {
    const spread = input.uncertainty;
    if (spread && (spread.unit !== input.unit || (spread.unit !== "K" && spread.unit !== "m^2*s^-2"))) {
      throw Error(`Unsupported spread unit ${spread.unit} for ${label}`);
    }
    const unit = input.unit === "K" ? "K" : "J/kg";
    return `<div><a href="${catalog}#${r.source.pmcid}-${input.claim}">${label} ↗</a><strong>${value}</strong>
      <span>${spread ? "± " + printed.format(Number(spread.half_width)) + " " + unit : "Spread unstated"}</span></div>`;
  };
  return `<h3>${escape(r.published.specimen)} · Table 2</h3>
    <div class="sc-values">${row("Onset", onset, r.onset_C.toFixed(2) + " °C")}
      ${row("Peak", peak, r.peak_C.toFixed(2) + " °C")}${row("End", end, r.end_C.toFixed(2) + " °C")}
      ${row("Latent heat", heat, printed.format(Number(heat.value)) + " J/kg")}</div>`;
}

export function calorimeter(inputs: HeatingInputs, catalog: string) {
  const r = scan(inputs, initial);
  if (!r.ok) throw Error(r.reason);
  return `<article class="rn wrap sc" data-pagefind-body>
    <header class="rn-head">
      <a class="crumbs" href="${catalog}">← Published material data</a>
      <p class="kick"><span class="joint on" aria-hidden="true"></span>Calorimetry · Heating at 5 K/min</p>
      <h1 class="d2" data-pagefind-meta="title">${title("How much heat *by 25 °C?*")}</h1>
      <p class="lede">Two melting curves can share the same onset, peak temperature, end and total heat.
        Move the cutoff to see how much their answers can differ during melting.</p>
    </header>
    <div class="sc-lab">
      <script type="application/json" id="sc-data">${JSON.stringify(inputs).replaceAll("<", "\\u003c")}</script>
      <form id="sc-controls" data-catalog="${catalog}" hidden>
        <label>Material<select name="specimen">${inputs.samples.map(({ specimen }) =>
          `<option${specimen === initial.specimen ? " selected" : ""}>${escape(specimen)}</option>`).join("")}</select></label>
        <label class="sc-cut">Cutoff in °C<input name="cutoff" type="number" min="15" max="30" step="0.01" value="${initial.cutoff_C}"></label>
        <input name="slide" type="range" min="15" max="30" step="0.01" value="${initial.cutoff_C}" aria-label="Cutoff slider in °C">
        <div class="sc-jump"><button type="button" data-stop="onset">Onset</button><button type="button" data-stop="peak">Peak</button><button type="button" data-stop="end">End</button></div>
        <div class="sc-pair">
          <label>Mass in mg<input name="mass" type="number" step="any" value="${initial.mass_mg}"></label>
          <label>Face in mm²<input name="area" type="number" step="any" value="${initial.area_mm2}"></label>
          <label>Direction<select name="direction"><option value="heating">Heating</option><option value="cooling">Cooling</option></select></label>
          <label>Rate in K/min<input name="rate" type="number" step="any" value="${initial.rate_K_min}"></label>
        </div>
        <div class="sc-actions"><button type="button" id="sc-save">Save traces ↓</button><button type="button" id="sc-reset">Reset</button></div>
      </form>
      <figure id="sc-output" aria-live="polite" aria-atomic="true">${reading(r)}</figure>
    </div>
    <noscript><p>Here is the 25 °C example. Enable JavaScript to change the sample or download the curves.</p></noscript>
    <div class="sc-note">
      <p><strong>These curves are illustrations.</strong> They show two possibilities, without setting upper or lower bounds.
        The published table gives no power trace. The peak height and both shapes are assumptions.</p>
      <p><strong>What would distinguish them?</strong> Measure the area under the baseline-corrected heating trace up to
        the peak temperature. The two examples differ most in cumulative heat there, even though their power is the same at that instant.</p>
    </div>
    <section aria-label="Paper and assumptions">
      <div id="sc-source">${sourceRows(r, catalog)}</div>
      <p>The authors used differential scanning calorimetry from 15 to 30 °C at 5 K/min. The table gives averages across the base,
        middle and top. Links open the source values in kelvin and joules per kilogram. We use nominal values only.
        The printed spread, where present, is a standard deviation. Missing spreads remain unknown.</p>
      <details><summary>How the two traces are constructed</summary>
        <p>Assume the specimen follows the heating program without lag. Subtract the sensible heating baseline.
          Treat the reported onset and end as the limits of melting, with zero excess power outside.
          A 1 K rise takes 12 seconds. Multiply J/kg by mass in mg and divide by 1,000 to get mJ.
          Multiply mJ by 1,000 and divide by the area of one face in mm² to get J/m².</p>
        <p>Start with a triangle whose base lasts from onset to end. Its height in mW is twice the total mJ divided by
          the base duration in seconds. Call the durations before and after the peak L and R. On the earlier curve raise
          the left midpoint by R / (2 × (L + R)) of the height and lower the right by L / (2 × (L + R)).
          The added and removed areas match. Reverse those changes for the later curve.</p>
        <p>Join the points by straight lines. Split the segment at the cutoff and sum trapezoids in seconds and milliwatts.
          The JSON includes both traces, elapsed time, cumulative heat, assumptions and the source rows.
          No cooling, recharge, cycle life or in-use performance follows from this calculation.</p>
      </details>
      <p class="rn-fine">${escape(inputs.source.attribution)}</p>
      <nav aria-label="Source and related tools"><a href="https://doi.org/${escape(inputs.source.doi)}">Read the paper ↗</a>
        <a href="${catalog}">All published material data</a><a href="/research/measurements/">Measurement tools</a></nav>
    </section>
  </article>`;
}
