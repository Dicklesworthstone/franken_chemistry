/** Online and offline clients never infer a decision from rounded numbers. */
import { batchView } from "./batch-view";
import { escape } from "./html";
import { exactOf, frac, outward, roundedText } from "./figures/shared";
import type { Answer, ScaleBound } from "./figures/engine";
import type { IndexReport } from "./index-window";
import type { CommandEvidence, WeighingEvidence } from "./weighing-check";
import { readingBounds } from "./weighing-units";

export { readingBounds };

export const windowExample = ["100", "110", "0.01", "0.01"];

export function windowControls() {
  const captions = ["Lower index", "Upper index", "Display step · g", "Error bound · g"];
  return `<fieldset id="settings" disabled>
    <legend>Check your limits</legend>
    <p id="index-units">Enter both limits as indices of 10 or more. A ratio of 1.05 corresponds to index 105.</p>
    <div class="settings">${captions.map((s, i) => `<label>${s}
      <input type="text" data-field="${i}" value="${windowExample[i]}" inputmode="decimal" autocomplete="off"${i < 2 ? ' aria-describedby="index-units"' : ""}></label>`).join("")}
      <button id="apply">Check band</button></div>
    <div class="row"><label><input type="checkbox" id="include" checked> Also check the weighing record</label>
      <span>Include rounding in the error. Only the isocyanate mass varies.</span></div>
  </fieldset>`;
}

export const windowMethod = `<p>All masses use grams. The recipe must specify a target index, one isocyanate and
  the PU-CONV-1 convention. The reviewed Rust calculator returns the programmed index interval [a, b]
  at mass m. At another mass x, each index scales by x/m if all other masses and assays are fixed.</p>
  <p>Across the independent assay intervals the true mass must be at least m × lower index / a and at most
  m × upper index / b. Move both limits inward by the total error. Keep every positive display multiple
  between them, including equality. The best possible error allowance occurs at a tick nearest the original
  midpoint. The local page and terminal do this arithmetic with exact fractions.</p>
  <p>The optional weighing check uses all the recorded masses and their shared scale and offset in Rust.
  Its uncertainties come from that file alone. A compatible command means that at least one calibration
  can explain it. The index interval covers all supported calibrations and assays.</p>
  <p>Corrected mass equals scale times the indication plus the offset. Each ingredient limits the
  offset at a given scale. If the resulting scale limits cross, or two equal readings would need
  different offsets, the programmed masses cannot all fit.</p>
  <p>With a whole article, Rust subtracts its mass from the dispensed feed on the same balance.
  The model gives water priority over other reactants, allows two NCO groups per water molecule
  and lets all the resulting CO₂ escape. It minimizes the remaining loss over the weighing and
  assay ranges. This calculation uses the recorded batch even when the command cannot explain it.</p>
  <p>One example changes the water indication from 60 to 61 mg. The moisture example keeps every
  reading fixed and allows up to 20 mg of water within the other ingredients. A third example changes
  only the article reading to 161.1 g so that the gas check becomes inconclusive. The original files stay
  unchanged. Inspect the exact fractions and input identities in the JSON. These are arithmetic checks
  of the supplied data. There is no material approval or instruction to mix a batch.</p>
  <p>Terminal replay with the example settings. Omit record.toml to check only the recipe.</p>
  <pre>bun web/src/calculate.ts index-window recipe.toml 100 110 0.01 0.01 record.toml</pre>`;

// These values come only from finite decimal entries and their integer multiples.
const finite = (x: string) => roundedText(x, 12, false).replace(/\.?0+$/, "");
const interval = (p: {lo: string; hi: string}) => outward(p.lo, p.hi, 4, {trim: true});

// All comparison thresholds are user decimals with at most 12 places.
// A nonzero gap to n/d is at least 1/(d × 10^12), so the last precision
// resolves even a bound strictly outside the band by less than 10^-12.
function placesFor(value: string, up: boolean, start: number, limits: string[]) {
  const [n, d] = exactOf(value);
  const thresholds = limits.map(exactOf);
  const sign = (a: bigint) => a < 0n ? -1 : a > 0n ? 1 : 0;
  for (const places of [4, 6, 9, 12]) {
    if (places < start) continue;
    const [v, w] = exactOf(roundedText(value, places, up));
    if (thresholds.every(([a, b]) => sign(v * b - w * a) === sign(n * b - d * a))) return places;
  }
  return 12 + d.toString().length;
}

export function calibration(e: CommandEvidence) {
  const match = e.command_match;
  if (match.status === "compatible") {
    const { scale, offset_g } = match.witness;
    return `One setting that fits every programmed mass has scale ${escape(scale)} and offset ${escape(offset_g)} g.`;
  }
  const label = (slot: string | null) => slot === null ? "Offset limit" : escape(slot);
  const limit = (b: ScaleBound, sign: string) => {
    const from = b.source === "calibration" ? "Balance" : label(b.lower.slot) + " + " + label(b.upper.slot);
    return `<span>${from} · scale ${sign} ${escape(b.scale)}</span>`;
  };
  const c = match.conflict;
  const why = c.kind === "parallel"
    ? `${label(c.lower.slot)} and ${label(c.upper.slot)} require different offsets at the same indication.`
    : `The scale limits conflict.<span class="idx-limits">${limit(c.floor, "≥")}${limit(c.ceiling, "≤")}</span>`;
  const misses = match.projections.filter(p => !p.contains_programmed);
  const separate = misses.length === 0 ? "Each programmed mass fits on its own."
    : misses.length === 1 ? `The programmed mass for ${escape(misses[0]!.slot)} falls outside its own corrected range.`
    : `${misses.length} of ${match.projections.length} programmed masses fall outside their corrected ranges.`;
  return `${separate} ${why} Recheck the cited readings and the shared calibration.`;
}

export function readings(e: CommandEvidence) {
  const corrected = new Map(e.command_match.projections.map(p => [p.slot, p]));
  const cited = e.command_match.status === "incompatible" ? e.command_match.conflict.slots : [];
  return `<details id="readings"><summary>Check the individual readings</summary>
    <p>Each corrected range allows the whole calibration range for that slot alone. Values round outward.</p>
    <div class="idx-readings">${e.slots.map(row => {
      const p = corrected.get(row.slot)!;
      const shown = readingBounds(row.programmed_g, p.corrected);
      return `<div><h3>${escape(row.slot)}${cited.includes(row.slot) ? " · cited in conflict" : ""}</h3>
        <dl><dt>Indicated</dt><dd>${interval(row.indicated)} g</dd>
        <dt>Programmed</dt><dd>${shown.programmed} g</dd>
        <dt>Corrected</dt><dd>${shown.corrected} g</dd></dl>
        <strong>${p.contains_programmed ? "Fits alone" : "Outside range"}</strong></div>`;
    }).join("")}</div></details>`;
}

function lossCheck(e: WeighingEvidence) {
  const check = e.co2_check;
  if (!check) return `<p class="fine">No article weighing. Include a whole article on the same balance to compare mass loss with CO₂.</p>`;
  const article = e.article;
  const total = article?.net_loss;
  const positive = check.status === "water-co2-alone-insufficient";
  const lower = roundedText(check.excess_loss_lower_g, 3, false);
  // Show both measurements at enough precision to support the stated gap.
  // If that gap is exact but the two measurements repeat, retain the fractions.
  const lossBounds = () => {
    const [n, d] = exactOf(lower);
    for (const places of [3, 4, 6, 9, 12]) {
      const loss = roundedText(check.net_loss_g, Math.max(4, places), false);
      const gas = roundedText(check.co2_ceiling_g, places, true);
      const [a, b] = exactOf(loss), [c, e] = exactOf(gas);
      const gap = a * e - b * c;
      if (!positive || (gap > 0n && gap * d >= n * b * e)) return {loss, gas};
    }
    return {loss: escape(check.net_loss_g), gas: escape(check.co2_ceiling_g)};
  };
  const {loss, gas} = lossBounds();
  const title = !positive ? "Inconclusive" : lower === "0.000"
    ? "A positive lower bound below 0.001 g"
    : total ? `At least ${lower} g of total net loss remains beyond water CO₂` : `At least ${lower} g remains unexplained`;
  const retention = total && article ? `
      <dt>Total net loss (whole support)</dt><dd>${interval(total)} g</dd>
      <dt>Unassigned net loss (after conditional partial retention)</dt><dd>${interval(article.unassigned_net_loss)} g</dd>` : "";
  const retentionNote = total ? `
    <p>The CO₂ check compares total net loss with water-derived CO₂ alone without crediting declared partial retention.
      Unassigned net loss subtracts the material declared lost. Neither calculation identifies which species escaped.</p>` : "";
  return `<section class="budget" id="loss-check">
    <h2>Can CO₂ from water explain the mass loss?</h2>
    <p class="stamp">Estimated · Recorded batch · PU-CONV-1</p>
    <p class="idx-loss">${title}</p>
    <p>${positive ? "Even if all the gas escapes, the model leaves some loss unaccounted for."
      : "The lower bound is zero. This cannot establish how much gas escaped or what else left the article."}</p>
    <dl><dt>${total ? "Total net loss" : "Net loss"} at the minimizing setting</dt><dd>≥ ${loss} g</dd>
      <dt>CO₂ ceiling at that setting</dt><dd>≤ ${gas} g</dd>${retention}</dl>
    <p>${total ? "The minimizing-setting loss and CO₂ ceiling" : "Both numbers"} use scale ${escape(check.scale)} and offset ${escape(check.offset_g)} g.
      They describe the same possible weighing, with water given priority. The command check is separate.</p>${retentionNote}
    <p>Measure moisture in the feed and collect the gas and other volatile losses during conditioning.
      Mass alone cannot identify what escaped or predict tack.</p></section>`;
}

export function windowView(answer: Answer) {
  if (answer.status === 2) return batchView(answer);
  if (answer.status !== 0 || answer.json.calculation !== "index-window" || answer.json.admitted !== false)
    throw Error("Unexpected response to the index question.");
  const { window: w, request, programmed: c, weighed: batch } = answer.json as IndexReport;
  const band = [request.low, request.high];
  const indexRange = ({lo, hi}: {lo: string; hi: string}) => {
    const digits = Math.max(placesFor(lo, false, 4, band), placesFor(hi, true, 4, band));
    return outward(lo, hi, digits, {trim: true});
  };
  const allowance = w.max_grid_error_g === null ? null : roundedText(w.max_grid_error_g,
    placesFor(w.max_grid_error_g, false, 6, ["0", request.error_g]), false);
  const moisture = batch && batch.implied_residual_water_g.hi !== "0" ? batch.implied_residual_water_g : null;
  const entries = [
    ["Nominal assays", c.nominal],
    ["Programmed masses", c.range],
    ...batch && moisture ? [["Same masses with residual moisture", batch.programmed_mass_index] as const] : [],
    ...batch ? [["Recorded batch", batch.achieved_index] as const] : [],
  ] as const;
  const lo = Math.min(frac(request.low), ...entries.map(([, value]) => frac(value.lo)));
  const hi = Math.max(frac(request.high), ...entries.map(([, value]) => frac(value.hi)));
  const offset = (x: string) => hi === lo ? 50 : 3 + 94 * (frac(x) - lo) / (hi - lo);
  const position = (a: string, b: string) => `left:${offset(a)}%;width:${offset(b) - offset(a)}%`;
  const description = { inside: "Inside", overlap: "Partly outside", outside: "Outside" };
  const cards = entries.map(([label, value]) => `<div class="idx-row"><div>
      <h3>${label}</h3><span>${indexRange(value)}</span></div>
    <div class="idx-track" aria-hidden="true">
      <span style="${position(request.low, request.high)}"></span>
      <b style="${position(value.lo, value.hi)}"></b></div>
    <strong class="${value.coverage}">${description[value.coverage]}</strong></div>`).join("");
  const available = w.reason === null && w.first !== null && w.last !== null && /^[1-9]\d*$/.test(w.count);
  const display = available ? w.count === "1" ? `${finite(w.first!.g)} g` :
    `${finite(w.first!.g)} to ${finite(w.last!.g)} g` : "No display value";
  const why = w.reason === "assays" ? "Assay ranges conflict" : w.reason === "error" ? "Error too large"
    : w.reason === "spacing" ? "Display too coarse"
    : available ? `${w.count} ${w.count === "1" ? "value" : "values"} at ${finite(request.step_g)} g spacing`
    : "No display value";
  const endpoints = available ? `<p>Index at the first reading · ${indexRange(w.first!.index)}
    ${w.count === "1" ? "" : `<br>Index at the last reading · ${indexRange(w.last!.index)}`}</p>` : "";
  const record = batch ? `<p id="batch-fit"><strong>${batch.command_match === "compatible" ? "Compatible" : "Incompatible"} weighing.</strong>
    ${calibration(batch.evidence)}</p>
    <p>The recorded range uses the file’s own uncertainty. Source · ${escape(batch.origin)}.</p>
    ${readings(batch.evidence)}` :
    `<p id="batch-fit">Only the recipe was checked. Select the weighing option to compare a record.</p>`;
  return `<p class="stamp">Conditional arithmetic · PU-CONV-1 · No admission</p>
    <section class="comparison index-card"><div>
      <h2 id="count">${why}</h2><strong id="indications" data-window="${available ? "available" : "empty"}">${display}</strong>
      <p>${escape(c.slot)} · ±${finite(request.error_g)} g total error</p></div>
      <div>${moisture ? `<p id="record-moisture"><strong>Recipe only.</strong> The display calculation excludes
        the additional ${interval(moisture)} g of water in the other ingredients implied by the weighing record.
        That moisture changes the index without adding mass. Compare the two cases below.</p>` : ""}
      <p>${escape(w.action)}</p>${endpoints}
      ${allowance === null ? "" : `<p>Largest error allowance on this grid, rounded down · ±${allowance} g</p>`}</div>
    </section>
    <section class="budget"><h2>How the original recipe compares</h2>
      <p>The shaded band spans ${finite(request.low)} to ${finite(request.high)}. The line shows the calculated index.
        The declared target is ${escape(c.target)}.</p>
      ${cards}${record}
    </section>
    ${batch ? lossCheck(batch.evidence) : ""}
    <p class="fine">Index ranges round outward. The exact comparisons include equality.
      The recipe stays unchanged. These examples provide no mixing instructions or product approval.</p>`;
}
