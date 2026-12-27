/** Render the installed recipe example's response. All physical quantities and limits come from Rust. */
import { escape } from "./html";
import { exactOf, frac, outward, roundedText } from "./figures/shared";
import type { Answer } from "./figures/engine";

type Q = { lo: string; hi: string; unit: string };
type Extraction = {
  samples: number; trapezoid_mj: string; tail_method: string; tail_source: string;
  sample_mass: Q; correction_gain: Q; window: Q; omitted: Q; full: Q;
};
type Scan = { cycle_index: number; thermal_history: string; source: string; extraction?: Extraction };
type Repeat = Scan & {
  duration: Q; specimen_temperature: Q; matching_source: string; conditioning_source: string;
  admitted: false; reference_indicated_heat: Q; repeat_indicated_heat: Q; repeat_over_reference: Q;
};
type Capacity = {
  capsule_slot: string; branch: string; status: string; authority: string; grants: unknown[];
  retained_core_mass: Q; total: Q; per_finished_mass: Q; core_retention_source: string; enthalpy_transfer_source: string;
  dsc: Scan & { enthalpy: Q; scan_rate_k_per_min: string }; rest_repeat?: Repeat;
};
type Slots = { slot: string }[];
type Feed = {
  admitted: false; corrected_total: Q; origin: string; slots?: Slots;
  article?: { admitted: false; corrected_mass: Q; retained?: Slots; latent_capacity?: Capacity };
};

const format = (lo: string, hi: string, digits = 2) => outward(lo, hi, digits, { group: true, trim: true });

function quantity(q: Q, unit: string) {
  if (q.unit !== unit) throw Error("Unexpected units in weighing result.");
  return format(q.lo, q.hi);
}

function percent(x: string) {
  const [n, d] = exactOf(x);
  return `${100n * n}/${d}`;
}

function ratioPlaces(value: string, up: boolean) {
  const [n, d] = exactOf(value);
  const sign = (x: bigint) => x < 0n ? -1 : x > 0n ? 1 : 0;
  const keeps = (places: number) => {
    const [v, w] = exactOf(roundedText(value, places, up));
    return sign(v) === sign(n) && sign(v - 100n * w) === sign(n - 100n * d);
  };
  return [2, 4, 6, 9, 12].find(keeps) ?? Math.max(2, d.toString().length);
}

function ratio(q: Q) {
  if (q.unit !== "1") throw Error("Expected a dimensionless ratio.");
  const [ln, ld] = exactOf(q.lo);
  const [hn, hd] = exactOf(q.hi);
  if (ln < 0n || hn < 0n || ln * hd > hn * ld) throw Error("Unexpected repeat ratio.");
  const state = hn > hd ? "exceeds" : ln > 0n ? "positive" : hn === 0n ? "zero" : "open";
  const note = state === "exceeds" ? "The repeat can exceed the reference. Check conditioning, baseline and calibration." :
    "The shared power gain and sample mass cancel in this ratio.";
  const lo = percent(q.lo), hi = percent(q.hi);
  const digits = Math.max(ratioPlaces(lo, false), ratioPlaces(hi, true));
  return `<div data-ratio="${state}"><h2>Repeat over reference</h2>
    <strong id="ratio">${format(lo, hi, digits)}%</strong>
    <p>${note}</p></div>`;
}

function repeat(c: Capacity, r: Repeat) {
  if (c.branch !== "melting" || r.admitted !== false || !c.dsc.extraction || !r.extraction)
    throw Error("Expected two unadmitted melting acquisitions.");
  const a = r.reference_indicated_heat, b = r.repeat_indicated_heat;
  // Bar lengths are illustrative only. Labels and comparisons use the exact rationals.
  const top = Math.max(frac(a.hi), frac(b.hi));
  function bar(q: Q, name: string) {
    const length = (x: string) => 100 * frac(x) / top;
    return `<div class="bar"><div>${name} <strong>${quantity(q, "mJ")} mJ</strong></div>
      <span aria-hidden="true"><i style="width:${length(q.hi)}%"><b style="width:${frac(q.hi) ? 100 * frac(q.lo) / frac(q.hi) : 0}%"></b></i></span></div>`;
  }
  return `<section class="comparison">
    ${ratio(r.repeat_over_reference)}
    <div><h2>Integrated heat · before gain correction</h2>
      ${bar(a, "Reference")}${bar(b, "Repeat")}
      <p>Rest for ${quantity(r.duration, "s")} s at ${quantity(r.specimen_temperature, "K")} K.
        Shading spans any uncertainty.</p></div>
    </section>
    <p class="note">These two scans describe the same core sample. They cannot tell how much a finished pad
      will recover between uses.</p>`;
}

function scan(s: Scan, name: string) {
  const e = s.extraction;
  return `<div><h3>${name} · cycle ${escape(String(s.cycle_index))}</h3>
    <p>${escape(s.thermal_history)}</p>
    ${e ? `<dl>
      <dt>Readings</dt><dd>${escape(String(e.samples))}</dd>
      <dt>Signed integral</dt><dd>${format(e.trapezoid_mj, e.trapezoid_mj)} mJ</dd>
      <dt>Sample mass</dt><dd>${quantity(e.sample_mass, "mg")} mg</dd>
      <dt>Power gain</dt><dd>${quantity(e.correction_gain, "1")}</dd>
      <dt>Window</dt><dd>${quantity(e.window, "J/g-core")} J/g</dd>
      <dt>Omitted heat</dt><dd>${quantity(e.omitted, "J/g-core")} J/g</dd>
      <dt>Full transition</dt><dd>${quantity(e.full, "J/g-core")} J/g</dd>
    </dl>
    <p>${escape(e.tail_method)} · ${escape(e.tail_source)}</p>` : "<p>Reported enthalpy. No original trace.</p>"}
    <p>Source · ${escape(s.source)}</p></div>`;
}

function retainedSlot(slot: unknown, feed?: Slots, retained?: Slots) {
  // A slot in the original feed need not remain in the finished article.
  const namedOnce = (rows?: Slots) =>
    Array.isArray(rows) && rows.filter(row => row && typeof row === "object" && row.slot === slot).length === 1;
  if (typeof slot !== "string" || !/[^\p{Z}\p{M}\u2800]/u.test(slot) ||
      /[\p{Cc}\p{Cf}\p{Cs}\p{Default_Ignorable_Code_Point}]/u.test(slot) ||
      new TextEncoder().encode(slot).length > 512 || !namedOnce(feed) || !namedOnce(retained))
    throw Error("Unexpected retained capsule slot on the supplied article.");
  // HTML collapses whitespace and fonts can render distinct Unicode keys
  // identically. Keep the original UTF-16 units visible in ambiguous names.
  // Quote keys starting with a quote too, so they cannot mimic this notation.
  if (slot.normalize("NFC") !== slot || slot.trim() !== slot || /  |[^\S ]|\u2800|^"/u.test(slot)) {
    return JSON.stringify(slot).replace(/[^\x21-\x7e]/g, c => "\\u" + c.charCodeAt(0).toString(16).padStart(4, "0"));
  }
  return slot;
}

function capacity(c: Capacity, mass: Q, feed?: Slots, retained?: Slots) {
  if (c.authority !== "unadmitted" || c.status !== "Estimated" || c.grants.length !== 0)
    throw Error("Unexpected authority on the supplied article.");
  const slot = escape(retainedSlot(c.capsule_slot, feed, retained));
  if (c.branch !== "melting" && c.branch !== "crystallization")
    throw Error("Unexpected transition branch on the supplied article.");
  const r = c.rest_repeat;
  return `${r ? repeat(c, r) : "<p class='note'>One scan only. There is no repeat ratio.</p>"}
    <section class="budget">
      <h2>Retained slot ${slot} · full transition</h2>
      <div class="numbers">
        <p>Estimated heat<strong>${quantity(c.total, "J/article")} J</strong></p>
        <p>Per finished gram<strong>${quantity(c.per_finished_mass, "J/g-finished-article")} J/g</strong></p>
        <p>Retained core<strong>${quantity(c.retained_core_mass, "g")} g</strong></p>
        <p>Finished mass<strong>${quantity(mass, "g")} g</strong></p>
      </div>
      <p>This ${escape(c.branch)} estimate covers only the retained capsule slot ${slot}, using
        ${quantity(c.dsc.enthalpy, "J/g-core")} J per gram of core from the ${r ? "reference " : ""}scan at
        ${escape(c.dsc.scan_rate_k_per_min)} K/min. It does not include any other capsule slots, transitions
        or whole-article total, and the repeat ratio does not rescale it.</p>
      <p>Transfer assumptions · ${escape(c.core_retention_source)} · ${escape(c.enthalpy_transfer_source)}</p>
    </section>
    <details id="traces"><summary>How the heat was obtained</summary>
      <div class="scans">${scan(c.dsc, r ? "Reference" : "Scan")}${r ? scan(r, "Repeat") : ""}</div>
      ${r ? `<p>Match · ${escape(r.matching_source)}</p><p>Rest · ${escape(r.conditioning_source)}</p>` : ""}
      <p>Each J/g value here uses the core sample mass. The full responses include the omitted heat.
        Dividing separate J/g ranges loses the shared calibration.</p>
    </details>`;
}

export function batchView(answer: Answer) {
  const j = answer.json;
  if (answer.status === 2 && j.ok === false && typeof j.reason === "string" && typeof j.code === "string") {
    const actions = Array.isArray(j.next_actions) ? j.next_actions.map(String).join(" ") : "";
    return `<section class="refusal"><h2>${escape(j.code)}</h2><strong>${escape(j.reason)}</strong>
      <p>${escape(actions)}</p></section>`;
  }
  if (answer.status !== 0 || j.schema !== "fchem.weighed-feed.v1" || j.ok !== true || j.admitted !== false)
    throw Error("Unexpected response from the weighing calculator.");
  const { origin, corrected_total, slots, article } = j as Feed;
  if (article && article.admitted !== false) throw Error("Unexpected authority on the article.");
  const c = article?.latent_capacity;
  return `<p class="stamp">${escape(origin)} · ${quantity(corrected_total, "g")} g feed · ${c ? "Estimated" : "Weighing only"} · No admission</p>
    ${article && c ? capacity(c, article.corrected_mass, slots, article.retained) : `<p class="note">${article ?
      `Finished mass ${quantity(article.corrected_mass, "g")} g. No scan supplied.` : "No finished article supplied."}
      To estimate heat, include the retained capsule and its core scan in the weighing record.</p>`}
    <p class="fine">Displayed intervals round outward. The JSON retains exact fractions.
      The calculation uses your declared inputs. It does not authenticate documents.</p>`;
}
