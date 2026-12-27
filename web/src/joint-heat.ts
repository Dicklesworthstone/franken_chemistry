/** Exact, synthetic contact balances from FW-82. All energies are integer mJ/m². */
import { escape } from "./html";

type Pair = [number, number];
type Cut = [number, number, number, number, number];
type Trial = {
  t: number;
  polygon: Pair[];
  best: Pair;
  margin: number;
  cuts: [Cut, Cut];
  status: "outside" | "unresolved";
  compatible: boolean;
};
export type JointHeat = {
  schema: "fchem.joint-heat.example.v1";
  origin: "synthetic";
  claim_class: "Estimated";
  admitted: false;
  grants: [];
  sources: Record<string, string>;
  units: "mJ/m²";
  floors: Pair;
  columns: string[];
  rows: Trial[];
};

// Binds all 201 original polygons, both input hashes and the readings at each compromise.
export const heatDigest = "4fd84e4b8564354b1295bd69620123de0d5f321db749627bde932f2c8edb834e";

export function checkJointHeat(data: JointHeat, digest: string) {
  if (digest !== heatDigest || data.schema !== "fchem.joint-heat.example.v1" || data.origin !== "synthetic" ||
      data.claim_class !== "Estimated" || data.admitted !== false || !Array.isArray(data.grants) || data.grants.length ||
      data.units !== "mJ/m²" || data.floors.join() !== "103000,3000" ||
      data.columns.join() !== "face,rear,sensible,latent,residual" || data.rows.length !== 201)
    throw Error("Review the paired heat inputs and scope");
  for (const [index, row] of data.rows.entries()) {
    const [a, b] = row.cuts;
    const [x, y] = row.best;
    if (row.t !== 10 * index || row.margin !== Math.min(x - data.floors[0], y - data.floors[1]) ||
        row.compatible !== (row.margin >= 0) || row.status !== (row.compatible ? "unresolved" : "outside") ||
        b[0] - a[0] !== x || b[3] - a[3] !== y || a[0] * 2 !== b[0] || a[1] * 3 !== b[1] ||
        a[2] !== 20000 || b[2] !== 0 || a[3] !== 20000 || b[3] < 10000 || b[3] > 30000 ||
        row.cuts.some(([f, r, s, l, residual]) => f - r - s - l !== residual || Math.abs(residual) > row.t))
      throw Error("Inconsistent contact balances at " + index);
  }
  return data;
}

function energy(n: number) {
  return (n / 1000).toFixed(2).replace(/\.00$/, "").replace("-", "−");
}

const sx = (x: number) => 52 + (x - 95000) * 0.03;
const sy = (y: number) => 146 - y * 0.011;

export function heatView(data: JointHeat, index: number) {
  const row = data.rows[index];
  if (!Number.isInteger(index) || !row || row.t !== index * 10) throw Error("Unknown heat comparison");
  const [x, y] = row.best;
  const tolerance = (row.t / 1000).toFixed(2);
  const conclusion = row.margin < 0 ? "No pair meets both targets"
    : row.margin === 0 ? "Just one pair meets both targets"
    : "Some pairs exceed both targets";
  const reason = row.margin < 0 ? `Each falls short by ${energy(-row.margin)} J/m² at the best compromise.`
    : row.margin === 0 ? "The two readings reach the targets exactly. Other pairs still miss."
    : `Both clear their targets by ${energy(row.margin)} J/m² at the best compromise. Other pairs still miss.`;
  const command = `python3 -IB contact_balance.py gain-plate.json gain-balance.json --tolerance ${tolerance} --min-gains 103 3 --json`;
  return {
    row, tolerance, conclusion, reason, command, pair: `${energy(x)} face · ${energy(y)} melting`,
    readings: row.cuts.map(cut => cut.map(energy)),
    cx: sx(x), cy: sy(y),
    points: row.polygon.map(([x, y]) => sx(x).toFixed(3) + "," + sy(y).toFixed(3)).join(" "),
    caption: `Extra heat in J/m². With up to ${tolerance} J/m² left unaccounted for per cut, the best compromise gives ${energy(x)} at the face and ${energy(y)} from melting. ${conclusion}.`,
  };
}

function plot(view: ReturnType<typeof heatView>) {
  return `<svg viewBox="0 0 385 313" role="img" aria-labelledby="heat-summary" class="rn-heat-plot">
    <title id="heat-summary">${view.caption}</title>
    <defs>
      <pattern id="heat-target" width="7" height="7" patternUnits="userSpaceOnUse">
        <path d="M-1 1 1 -1 M0 7 7 0 M6 8 8 6" stroke="var(--amber)" stroke-opacity=".55"/>
      </pattern>
    </defs>
    <text x="52" y="19">Extra melting heat</text>
    <g text-anchor="end">${[-10, -5, 0, 5, 10].map(n => {
      const y = sy(1000 * n);
      return `<path d="M52 ${y} H352" stroke="${n ? "var(--line-2)" : "var(--muted)"}"/>
        <text x="40" y="${y + (n === 5 ? 3 : 5)}">${energy(n * 1000)}</text>`;
    }).join("")}</g>
    <g text-anchor="middle">${[95, 100, 103, 105].map(n => {
      const x = sx(1000 * n);
      return `<path d="M${x} 36 V256" stroke="var(--line-2)"/><text class="${n === 103 ? "rn-heat-floor" : ""}" x="${x}" y="277">${n}</text>`;
    }).join("")}
      <text x="202" y="305">Extra face heat</text>
    </g>
    <path d="M52 113H292V256" stroke="var(--amber)" stroke-opacity=".65" stroke-dasharray="3 5" fill="none"/>
    <polygon data-heat-shape points="${view.points}" fill="var(--life)" fill-opacity=".21"
      stroke="var(--life)" stroke-linejoin="round" stroke-width="3"/>
    <path d="M292 36H352V113H292Z" fill="url(#heat-target)"/>
    <path d="M292 36V113H352" stroke="var(--amber)" stroke-width="2" fill="none"/>
    <text x="40" y="120" text-anchor="end" class="rn-heat-floor">3</text>
    <circle data-heat-marker cx="${view.cx}" cy="${view.cy}" r="6" fill="white" stroke="#0b1120" stroke-width="2"/>
  </svg>`;
}

export function heatExercise(data: JointHeat, guide: string) {
  const view = heatView(data, 0);
  const labels = ["Face in", "Rear out", "Warming", "Melting", "Unaccounted"];
  return `<section id="joint-heat" class="rn-split rn-heat" aria-labelledby="heat-title"
      data-heat="${escape(JSON.stringify(data))}">
    <div class="rn-copy">
      <p class="kick small">Heat balance · Synthetic</p>
      <h2 id="heat-title" class="d3">Can the same foam do both?</h2>
      <p>With an exact balance, a foam takes in up to <strong>105 J/m²</strong> more heat at its face
        than a reference cut in ten seconds. It can also store up to <strong>5 J/m²</strong> more by melting.
        Those peaks sit at opposite ends of the line in the exact balance.</p>
      <p>Try asking for at least <strong>103 J/m²</strong> extra at the face and
        <strong>3 J/m²</strong> extra from melting. With every joule accounted for, the two
        gains sum to 100. The targets need 106.</p>
      <p>Allow a little heat to go unaccounted for on each cut. The smallest allowance that
        fits both targets is <strong>1.50 J/m²</strong>. A looser balance allows more
        explanations for the same readings. It cannot establish better performance.</p>
      <details>
        <summary>Follow the heat through both cuts</summary>
        <p>For each cut, subtract rear heat, warming and melting from face heat.
          The remainder can have either sign. The two cuts share one calibration for the
          face meter and one for the rear meter. An independent phase reading limits melting.</p>
        <table>
          <caption>One possible balance at the white dot, in J/m²</caption>
          <thead><tr><th scope="col">Heat</th><th scope="col">Reference</th><th scope="col">Foam</th></tr></thead>
          <tbody>${labels.map((label, i) => `<tr><th scope="row">${label}</th>
            ${view.readings.map(row => `<td data-heat-cell>${row[i]}</td>`).join("")}</tr>`).join("")}</tbody>
        </table>
        <p>With the same meter settings across cuts, the sum of the two gains equals
          100 plus three times the reference remainder minus the foam remainder.
          At most, each 1 J/m² of allowance adds 4 J/m² to the sum.</p>
        <p class="rn-fine">Run in <code>docs/delivery/FW-82</code> with the two synthetic records.</p>
        <code data-heat-command>${view.command}</code>
        <p><a href="${escape(guide)}">Read the calculation and assumptions</a></p>
        <p><a href="/research/measurements/results.json" download>Download the study data</a>.
          The <code>heat</code> field gives all 201 settings in millijoules per square metre.</p>
      </details>
      <p class="rn-fine">These are estimates for one contact. The targets are examples. They do
        not define product performance, repeat cooling or comfort.</p>
    </div>
    <figure>
      <figcaption>Extra heat compared with the reference <small>J/m²</small></figcaption>
      <div data-heat-controls hidden>
        <label for="heat-limit">Allowance per cut <output for="heat-limit" data-heat-limit>${view.tolerance} J/m²</output></label>
        <input type="range" id="heat-limit" min="0" max="200" step="1" value="0" aria-valuetext="0.00 J/m²"/>
        <div class="rn-pick" role="group" aria-label="Heat balance examples">
          ${([0, 149, 150, 200] as const).map(t =>
            `<button type="button" data-heat-t="${t}" aria-pressed="${t === 0}">${t === 0 ? "Exact" : (t / 100).toFixed(2)}</button>`).join("")}
        </div>
      </div>
      <p class="rn-fine" data-heat-static>Showing the exact balance. The line shows all possible pairs.</p>
      <p role="alert" data-heat-error hidden>Could not verify the interactive data. The exact balance remains below.</p>
      ${plot(view)}
      <p class="rn-heat-key"><span>Possible pairs</span><span>Both targets</span><span>Best compromise</span></p>
      <div class="rn-heat-reading" role="status" aria-atomic="true">
        <strong data-heat-outcome>${view.conclusion}</strong>
        <p data-heat-pair>${view.pair} J/m²</p>
        <p data-heat-reason>${view.reason}</p>
      </div>
    </figure>
  </section>`;
}
