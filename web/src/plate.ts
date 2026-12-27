/** The offline plate exercise selects exact intervals produced by FW-82/breathe.py. */
import { escape } from "./html";
import { frac, outward } from "./figures/shared";

type Band = [string, string];
type Reading = {
  indicated: number;
  reference: Band;
  candidate: Band;
  change: Band;
  evaporation: Band;
  restricted: boolean;
};
type Setting = { gain: Band; blank: Band; rows: Reading[] };
export type Plates = {
  schema: string;
  origin: "synthetic";
  claim_class: "Estimated";
  admitted: false;
  grants: [];
  source_sha256: string;
  record: {
    schema: string;
    origin: string;
    reference: { wet_W_m2: Band };
    plate: { wet_blank_W_m2: Band; wet_gain: Band };
    candidate: { wet_W_m2: Band };
  };
  settings: [Setting, Setting];
};

function value(s: string) {
  if (typeof s !== "string" || !/^-?\d{1,6}(?:\/[1-9]\d{0,5})?$/.test(s)) throw Error("Invalid plate value");
  return frac(s);
}

export function checkPlates(data: Plates) {
  if (data.schema !== "fchem.foam-plate.example.v1" || data.origin !== "synthetic" ||
      data.source_sha256 !== "fbe612ef649aca11d52493fe57dcfcd851bcb711029cbcec4ba178ccb34e2447" ||
      data.record.schema !== "fchem.foam-plate.v1" || data.record.reference.wet_W_m2.join() !== "50,50" ||
      data.record.candidate.wet_W_m2.join() !== "25,25" || data.record.plate.wet_gain.join() !== "1,1" ||
      data.record.plate.wet_blank_W_m2.join() !== "100,100" ||
      data.record.origin !== "synthetic" || data.claim_class !== "Estimated" || data.admitted !== false ||
      !Array.isArray(data.grants) || data.grants.length || data.settings.length !== 2)
    throw Error("Recheck the synthetic plate scope");
  for (const [i, setup] of data.settings.entries()) {
    if (setup.gain.join() !== (i ? "0.8,1.2" : "1,1") || setup.blank.join() !== (i ? "50,100" : "100,100") ||
        setup.rows.length !== 61) throw Error("Recheck the wet blank and gain");
    for (const [j, row] of setup.rows.entries()) {
      if (row.indicated !== 20 + j || typeof row.restricted !== "boolean") throw Error("Incomplete plate sweep");
      for (const key of ["candidate", "reference", "change", "evaporation"] as const) {
        const pair = row[key];
        if (!Array.isArray(pair) || pair.length !== 2 || value(pair[0]) > value(pair[1]) ||
            value(pair[0]) < (key === "change" ? -50 : 0) || value(pair[1]) > (key === "evaporation" ? 100 : 50))
          throw Error("Invalid plate interval");
      }
      const order = Math.sign(50 - row.indicated);
      if (row.change.some(endpoint => Math.sign(value(endpoint)) !== order) ||
          row.restricted !== (i === 1 && row.indicated > 50))
        throw Error("Inconsistent wet reading");
    }
  }
  return data;
}

function label([a, b]: Band) {
  return outward(a, b, 2, { trim: true }).replace("–", " to ");
}

function mark(range: Band, limit: number) {
  const [lo, hi] = [value(range[0]), value(range[1])];
  return {
    label: label(range), lo: lo * 10, hi: hi * 10,
    result: lo > limit ? "Above limit" : hi < limit ? "Below limit" : lo === hi ? "At limit" : "Touches or crosses limit",
  };
}

export function selectPlate(data: Plates, wide: boolean, reading: number, limit: number) {
  const setting = data.settings[wide ? 1 : 0];
  const row = setting.rows[reading - 20];
  if (!row || row.indicated !== reading || !Number.isInteger(limit) || limit < 0 || limit > 50)
    throw Error("Select a reading from 20 to 80 and a limit from 0 to 50.");
  const reference = mark(row.reference, limit);
  const candidate = mark(row.candidate, limit);
  const overlap = reference.hi >= candidate.lo && candidate.hi >= reference.lo;
  const delta = row.change;
  const same = value(delta[0]) === 0 && value(delta[1]) === 0;
  const higher = value(delta[0]) > 0;
  const sign = same ? "equal" : higher ? "higher" : value(delta[1]) < 0 ? "lower" : "unresolved";
  const direction = sign === "unresolved" ? "The change in resistance is unresolved."
    : same ? "Equal readings give equal resistance for every shared calibration."
    : `The candidate has ${sign} vapour resistance and ${higher ? "slower" : "faster"} evaporation.`;
  const note = !wide ? "Blank fixed at 100 W/m² and gain at 1. The reference reads 50 W/m²."
    : same ? "Their separate ranges are wide. Their difference is exactly zero."
    : (overlap ? "The ranges overlap. The two tests share a blank and gain, so the order still holds. "
      : "The ranges stay apart under the shared blank and gain. ") +
      (row.restricted ? "Some blanks are too low for this reading." : "");
  return {
    reading, limit, reference, candidate, sign, direction, note, change: label(delta),
    evaporation: label(row.evaporation),
    replay: `python3 -IB docs/delivery/FW-82/breathe.py foam-plate.json --limits ${limit} 306 500 0.7`,
  };
}

export function plateFile(data: Plates, wide: boolean, reading: number) {
  const setup = data.settings[wide ? 1 : 0];
  const row = setup.rows[reading - 20];
  if (!row || row.indicated !== reading) throw Error("Unknown plate reading");
  const doc = structuredClone(data.record);
  doc.plate.wet_gain = setup.gain;
  doc.plate.wet_blank_W_m2 = setup.blank;
  doc.candidate.wet_W_m2 = [String(reading), String(reading)];
  return JSON.stringify(doc, null, 2) + "\n";
}

export function plateExercise(data: Plates) {
  const view = selectPlate(data, false, 25, 20);
  const band = (role: "reference" | "candidate", label: string) => {
    const row = view[role];
    return `<div class="rn-wet-band" data-plate-band="${role}">
      <div><b>${label}</b><span data-range>${row.label}</span></div>
      <svg viewBox="0 0 500 28" aria-hidden="true">
        <line class="rn-wet-axis" x1="0" x2="500" y1="14" y2="14"/>
        <line class="rn-wet-limit" x1="200" x2="200" y1="0" y2="28"/>
        <line class="rn-wet-line" x1="${row.lo}" x2="${row.hi}" y1="14" y2="14"/>
        <circle cx="${row.lo}" cy="14" r="8"/><circle cx="${row.hi}" cy="14" r="8"/>
      </svg>
      <span data-result>${row.result}</span>
    </div>`;
  };
  return `<section class="rn-split rn-wet" id="wet-plate" aria-labelledby="plate-title"
      data-plate="${escape(JSON.stringify(data))}">
    <div class="rn-copy">
      <p class="kick small">Paired readings · Synthetic</p>
      <h2 class="d3" id="plate-title">What does the colder foam give up?</h2>
      <p>The candidate takes up more heat in ten seconds. In the original wet test, water
        evaporates through it half as fast. Can you still tell which foam resists vapour
        more if the instrument has a wide error range?</p>
      <table><caption>Cooling trials after one hour at 290 K</caption>
        <thead><tr><td></td><th scope="col">Reference</th><th scope="col">Candidate</th></tr></thead>
        <tbody>
          <tr><th scope="row">Touch at 1 s</th><td>307 K</td><td>305 K</td></tr>
          <tr><th scope="row">Heat in 10 s</th><td>400 J/m²</td><td>530 J/m²</td></tr>
          <tr><th scope="row">Remelt heat</th><td>90%</td><td>75%</td></tr>
        </tbody>
      </table>
      <p class="rn-fine">Remelt heat is relative to the original scan. Try a maximum of 306 K,
        at least 500 J/m² and at least 70% remelt heat. The candidate clears all three.
        The vapour test asks a separate question.</p>
      <details><summary>How the two readings are linked</summary>
        <p>The same bare plate provides the blank for both foams. For a pressure difference
          of 1,000 Pa, divide 1,000 by the corrected evaporative flux. Subtract the blank
          resistance to get each sample’s contribution. Subtracting one sample from the other
          cancels the blank.</p>
        <p>The reference always reads 50 W/m². The starting values are a 100 W/m² blank and a gain of 1.
          With wider bounds the blank reads 50 to 100 W/m² and one gain between 0.8 and 1.2
          multiplies all three readings. No covered plate can transmit more than the bare plate.
          Each trial uses a 20 mm layer under 20% compression.</p>
        <p>Changing the wet test leaves the cooling trials fixed. These readings cannot predict
          how a person will feel.</p>
      </details>
    </div>
    <figure>
      <figcaption>Vapour resistance <small>m² Pa/W</small></figcaption>
      <p class="rn-fine">Lower means more evaporation at the same vapour pressure difference.</p>
      <div class="rn-wet-controls" data-edit-plate hidden>
        <label for="wet-reading">Candidate reading · W/m² <output for="wet-reading" data-value="reading">25</output></label>
        <input type="range" id="wet-reading" min="20" max="80" value="25" step="1" aria-label="Candidate reading in watts per square metre">
        <label for="wet-limit">Trial maximum · m² Pa/W <output for="wet-limit" data-value="limit">20</output></label>
        <input type="range" id="wet-limit" min="0" max="50" value="20" step="1" aria-label="Trial maximum vapour resistance">
        <label class="rn-wet-check"><input type="checkbox" id="wet-uncertain">Widen the blank and gain bounds</label>
        <div class="rn-pick">
          <button type="button" data-wet="25">Original</button><button type="button" data-wet="40">Overlap</button>
          <button type="button" data-wet="50">Tie</button><button type="button" data-wet="65">Reverse</button>
        </div>
      </div>
      <p class="rn-fine">Corrected evaporation · <span data-evaporation>${view.evaporation}</span> W/m² for the candidate</p>
      <div class="rn-wet-scale" aria-hidden="true"><span>0</span><span>Limit <span data-maximum>20</span></span><span>50</span></div>
      ${band("reference", "Reference")}${band("candidate", "Candidate")}
      <div role="status">
        <p>Candidate minus reference</p>
        <strong data-wet-delta>${view.change}</strong> m² Pa/W
        <p data-direction>${view.direction}</p>
        <p class="rn-fine" data-note>${view.note}</p>
      </div>
      <p class="rn-fine">Ranges round outwards. A value on the limit or a range that
        includes it leaves that comparison undecided.</p>
      <details data-edit-plate hidden><summary>Replay these readings</summary>
        <p>Save the example, then run this from the repository root with the file in that directory.</p>
        <code data-replay>${view.replay}</code>
        <button class="btn sm" type="button" data-save-plate>Save readings · JSON</button>
      </details>
      <p class="rn-fine" data-plate-error hidden>Interactive readings unavailable. Showing the original example.</p>
    </figure>
  </section>`;
}
