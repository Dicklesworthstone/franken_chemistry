/** One signed withdrawal per stop. Work is stored in whole mJ/m². */
import { escape } from "./html";

type Side = "inside" | "outside" | "unresolved";
type Pull = {
  end_um: number;
  work_mJ_m2: number;
  range_mJ_m2: [number, number];
  at_20: Side;
};
export type Pulls = {
  schema: string;
  origin: "synthetic";
  claim_class: "Estimated";
  admitted: false;
  grants: [];
  sources: Record<string, string>;
  trace: string;
  rows: Pull[];
};

const traceHash = "f5867b67432a49cf5fe8fa21e7f128896f6d0650f9d162ea036f1b1acf8e1257";

function classify([lo, hi]: Pull["range_mJ_m2"], limit: number): Side {
  return hi <= limit ? "inside" : lo > limit ? "outside" : "unresolved";
}

export function checkPulls(data: Pulls) {
  if (data.schema !== "fchem.pull-off.example.v1" || data.origin !== "synthetic" ||
      data.claim_class !== "Estimated" || data.admitted !== false || !Array.isArray(data.grants) || data.grants.length ||
      data.sources["dry-strip.tack"] !== traceHash ||
      data.sources["glass-step.toml"] !== "287c369ba5cf06339050b11ec416537d1868d9e19b64c19ba19c8c937885b1c4" ||
      data.sources["instrument-shear.csv"] !== "c50dccc2509a672f9270809f3e89b47538a974a14af1515fa8811090e3e1d308" ||
      typeof data.trace !== "string" || data.trace.split("sample=0.002,0\n").length !== 2 ||
      !Array.isArray(data.rows) || data.rows.length !== 25)
    throw Error("Recheck the signed pull-off example");
  for (const [i, row] of data.rows.entries()) {
    // Two tensile triangles, from 0.25 mm to 1 mm and from 1 mm to detachment.
    const end = 1200 + 50 * i;
    const nominal = 15 * (end - 250);
    const range = row.range_mJ_m2;
    if (row.end_um !== end || row.work_mJ_m2 !== nominal || !Array.isArray(range) ||
        range.length !== 2 || range[0] !== nominal * 9 / 10 || range[1] !== nominal * 11 / 10 ||
        row.at_20 !== classify(range, 20000))
      throw Error("Recheck detachment, tensile work and calibration");
  }
  return data;
}

export async function checkTrace(data: Pulls) {
  const bytes = new TextEncoder().encode(data.trace);
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  if (Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("") !== traceHash)
    throw Error("The original pull-off file changed");
}

function pullRow(data: Pulls, end: number) {
  const row = data.rows[(end - 1200) / 50];
  if (!row || row.end_um !== end) throw Error("Unknown detachment distance");
  return row;
}

export function pullFile(data: Pulls, end: number) {
  const metres = pullRow(data, end).end_um / 1_000_000;
  return data.trace.replace("sample=0.002,0\n", "sample=" + metres + ",0\n");
}

export function pullView(data: Pulls, end: number, limit: number) {
  if (!Number.isInteger(limit) || limit < 10000 || limit > 36000 || limit % 125)
    throw Error("Unknown trial maximum");
  const row = pullRow(data, end);
  const [low, high] = row.range_mJ_m2;
  const side = classify(row.range_mJ_m2, limit);
  const words = {
    inside: "Within the trial maximum at every allowed gain.",
    unresolved: "The limit lies in the work range. A tighter force calibration could settle it.",
    outside: "Above the trial maximum at every allowed gain.",
  };
  const x = 48 + 160 * end / 1000;
  return {
    end, limit, side, x, sentence: words[side],
    mm: (end / 1000).toFixed(2), work: String(row.work_mJ_m2 / 1000),
    range: `${low / 1000} to ${high / 1000}`, maximum: String(limit / 1000),
    area: `M88 154 L208 34 L${x} 154 Z`,
    path: `M48 194 L208 34 L${x} 154`,
    replay: "python3 -IB docs/delivery/FW-82/soft_feel.py docs/delivery/FW-82/glass-step.toml " +
      "--sweep docs/delivery/FW-82/instrument-shear.csv --window-k 283 287 --storage-mpa 2.9 3.1 " +
      "--probe dry-strip.tack --work-max " + limit / 1000,
  };
}

function forcePlot(view: ReturnType<typeof pullView>) {
  return `<svg class="rn-pull-plot" viewBox="0 -10 480 270" aria-hidden="true">
    ${[-1, 0, 1, 2, 3].map(n => `<g transform="translate(0 ${154 - 40*n})">
      <line x1="48" x2="448" stroke="${n ? "var(--line-2)" : "var(--soft)"}"/>
      <text x="34" y="5" text-anchor="end">${n < 0 ? "−1" : n}</text></g>`).join("")}
    ${[0, .5, 1, 1.5, 2, 2.5].map(n => `
      <path d="M${48+160*n} 34V194" stroke="var(--line-2)" stroke-dasharray="3 5"/>
      <text x="${48+160*n}" y="217" text-anchor="middle">${n}</text>`).join("")}
    <text x="248" y="244" text-anchor="middle">Separation (mm)</text>
    <path d="M48 154 V194 L88 154 Z" fill="var(--amber)" opacity=".45"/>
    <path data-pull-area d="${view.area}" fill="var(--life)" opacity=".23"/>
    <path d="M208 34 L368 154" stroke="var(--soft)" stroke-width="2" stroke-dasharray="6 5"/>
    <path data-pull-path d="${view.path}" fill="none" stroke="var(--life)" stroke-width="3.5" stroke-linejoin="round"/>
    <path d="M48 194 L88 154" stroke="var(--amber)" stroke-width="3.5"/>
    <g fill="var(--life)">
      <circle cx="208" cy="34" r="5.5"/>
      <circle data-pull-end cx="${view.x}" cy="154" r="5.5"/>
      <text x="208" y="17" text-anchor="middle">3 N peak</text>
    </g>
    <circle cx="48" cy="194" r="5" fill="var(--amber)"/>
    <circle cx="88" cy="154" r="3.5" fill="var(--text)"/>
  </svg>`;
}

export function pullExercise(data: Pulls, guide: string) {
  const view = pullView(checkPulls(data), 2000, 20000);
  return `<section class="rn-split rn-pull" id="pull-off" aria-labelledby="pull-title"
      data-pulls="${escape(JSON.stringify(data))}">
    <div class="rn-copy">
      <p class="kick small">Probe tack · Synthetic</p>
      <h2 class="d3" id="pull-title">What can peak force miss?</h2>
      <p>A steel probe lifts off a dry coating. Each pull reaches <strong>3 N</strong> at 1 mm.
        If the film holds on longer, the area under the tensile part of the curve grows.
        That area gives the work of pulling the probe free.</p>
      <p>At 33 °C the film’s companion strip has a shear storage modulus of 3 MPa at 1 Hz.
        Both that estimate and the glass transition fit their trial windows. The pull at
        <strong>2 mm</strong> still exceeds a trial maximum of 20&nbsp;J/m². At <strong>1.20 mm</strong>
        the same peak gives less work and the pull stays within the limit.</p>
      <p class="rn-fine">One synthetic film and one site. These pulls are separate from the bond
        simulation. They cannot tell us how a coating feels or how long it will last.</p>
      <details>
        <summary>Which part of the pull counts?</summary>
        <p>Force starts at −1 N and crosses zero at 0.25 mm. The amber triangle unloads the
          initial compression. Only the shaded area above zero counts. Divide that area by the
          original 100 mm² contact area. The dashed guide marks the original 2 mm release.</p>
        <p>Separation increases at 1 mm/s. Each example changes the last sample and keeps the
          other two. Straight lines connect the readings. A single force gain from 0.9 to 1.1 sets
          the range. The area, separation and zero are fixed. Equality with the maximum is allowed.</p>
        <p>For the bulk trials the second heating must give a glass transition midpoint from
          283 to 287 K and the strip must give 2.9 to 3.1 MPa. The limits here are illustrative.</p>
        <p class="rn-links"><a href="${escape(guide)}">Read the measurement method</a></p>
      </details>
    </div>
    <figure>
      <figcaption>Pull-off force (N)</figcaption>
      ${forcePlot(view)}
      <div class="rn-pull-controls" data-edit-pull hidden>
        <label for="pull-distance">Release distance <output for="pull-distance"><span data-distance>${view.mm}</span> mm</output></label>
        <input id="pull-distance" type="range" min="1200" max="2400" step="50" value="${view.end}" aria-valuetext="${view.mm} mm">
        <label for="pull-limit">Trial maximum <output for="pull-limit"><span data-pull-maximum>${view.maximum}</span> J/m²</output></label>
        <input id="pull-limit" type="range" min="10000" max="36000" step="125" value="${view.limit}" aria-valuetext="${view.maximum} J/m²">
        <div class="rn-pick" role="group" aria-label="Example pulls at a maximum of 20 joules per square metre">
          <button type="button" data-release="1200">Short pull</button>
          <button type="button" data-release="1600">Near limit</button>
          <button type="button" data-release="2000">Original</button>
        </div>
      </div>
      <div class="rn-pull-reading" role="status" aria-atomic="true">
        <p>At <span data-end>${view.mm}</span> mm · <strong><span data-work>${view.work}</span> J/m²</strong> nominal</p>
        <p class="rn-fine">Work with ±10% force uncertainty</p>
        <p class="rn-pull-band"><span data-work-range>${view.range}</span> J/m²</p>
        <p data-side="${view.side}">${view.sentence}</p>
      </div>
      <p class="rn-fine" data-pull-error hidden>Could not check the interactive data. Showing the original pull.</p>
      <details data-edit-pull hidden>
        <summary>Replay this pull locally</summary>
        <div class="rn-pick"><button type="button" data-save-pull>Save dry-strip.tack</button></div>
        <p>Put the file in the project root. Read the peak and work with the built CLI.</p>
        <code>fchem tack trace dry-strip.tack --json</code>
        <p>Include the companion strip and trial limits with Python 3.11 or later.</p>
        <code data-pull-command>${view.replay}</code>
      </details>
    </figure>
  </section>`;
}
