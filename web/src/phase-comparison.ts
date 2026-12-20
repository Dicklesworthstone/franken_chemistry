/** Reweight both nitrogen boxes at one reservoir activity. Read only reviewed, public calculations. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type study from "../../docs/delivery/BD-554/origin/diagnostics/rounding.json";
import type crossing from "../../docs/delivery/BD-554/origin/diagnostics/crossing.json";
import { blob } from "./layout";
import { icon } from "./parts";

const folder = join(import.meta.dir, "../../docs/delivery/BD-554/origin/diagnostics");
const digest = "28aeea6bab2a889862b138e1b0fbbf655f37e9f2c4a7aae095c9443a025ef03f";
type Law = Pick<typeof crossing, "resolved" | "T_K" | "length_A" | "split_after" | "activity_A3_inv" | "unbiased_probability">;

export function readPhaseComparison(read = (name: string) => readFileSync(join(folder, name))) {
  function load<T>(name: string, expected: string): T {
    const raw = read(name);
    if (createHash("sha256").update(raw).digest("hex") !== expected) throw Error("Changed phase input " + name);
    return JSON.parse(raw.toString("utf8"));
  }
  const data = load<typeof study>("rounding.json", digest);
  if (data.admitted || data.grants.length || data.colour !== "Estimated" || !data.finite_boxes_only ||
      !data.post_reveal || !data.numerical_only || data.boxes.length !== 2 || data.activity_A3_inv.length !== 25)
    throw Error("Unexpected phase comparison scope");
  for (const [i, name] of (["crossing.json", "bridge-score.json"] as const).entries()) {
    const source = load<Law>(name, data.inputs[name]);
    const box = data.boxes[i]!;
    if (!source.resolved || source.T_K !== data.T_K || source.split_after !== box.split_after ||
        source.length_A !== box.length_A || box.length_A !== [18.5, 21.5][i])
      throw Error("Incompatible phase conditions");
    for (const [j, z] of data.activity_A3_inv.entries()) {
      let gas = 0, liquid = 0;
      for (const [n, p] of source.unbiased_probability.entries()) {
        const weight = p * (z / source.activity_A3_inv) ** n;
        if (n <= box.split_after) gas += weight;
        else liquid += weight;
      }
      if (z !== (693 + j) / 1e6 || !(Math.abs(liquid / (gas + liquid) - box.liquid[j]!) < 1e-11) ||
          !(box.se.liquid[j]! > 0)) throw Error("Phase curve disagrees with the archived distribution");
    }
  }
  return data;
}

export const phaseData = readPhaseComparison();

export function phaseComparison() {
  const { boxes, T_K, activity_A3_inv: z, large_minus_small, difference_se } = phaseData;
  const first = 7; // z = 700 × 10^-6 per cubic angstrom
  const x = (i: number) => 56 + 15 * i;
  const y = (p: number) => (244 - 224 * p).toFixed(3);
  const percent = (p: number) => (p * 100).toFixed(1);
  const series = boxes.map((box, i) => {
    const points = (sign: number) => box.liquid.map((p, j) => x(j) + "," + y(p + sign * box.se.liquid[j]!));
    return `<g class="rn-curve-${i}">
      <polygon fill="currentColor" opacity=".16" points="${[...points(1), ...points(-1).reverse()].join(" ")}"/>
      <polyline fill="none" stroke="currentColor" stroke-width="3" ${i ? "" : 'stroke-dasharray="7 4"'} points="${points(0).join(" ")}"/>
    </g>`;
  }).join("");
  const rows = z.map((activity, j) => ({
    activity: Math.round(1e6 * activity),
    x: x(j),
    positions: boxes.map(b => y(b.liquid[j]!)),
    estimates: boxes.map(b => percent(b.liquid[j]!) + " ± " + percent(b.se.liquid[j]!) + "%"),
    difference: percent(large_minus_small[j]!) + " ± " + percent(difference_se[j]!) + " percentage points",
  }));
  const initial = rows[first]!;
  return `<section id="nitrogen" aria-labelledby="rn-phase-title">
    <div class="rn-split"><div class="rn-copy">
      <p class="kick small">Molecular simulation · Estimated</p>
      <h2 class="d3" id="rn-phase-title">Why does nitrogen switch phases more sharply in a larger box?</h2>
      <p>At ${T_K.toFixed(2)} K, molecules can enter and leave either box. Raise the activity of the surrounding gas and both boxes spend more time as liquid. The larger box takes in more molecules when it switches, so its odds change faster.</p>
      <p>To go from 10% to 90% liquid probability, the smaller box needs a chemical potential increase of <strong>${boxes[0]!.width_J_mol.toFixed(2)} J/mol</strong>. The larger needs <strong>${boxes[1]!.width_J_mol.toFixed(2)} J/mol</strong>. Try the same activity on both sides of the crossing.</p>
      <p class="rn-fine">These two finite simulations use the same model. The original nitrogen and hydrogen forecasts both missed experimental targets. The bands show one sampling standard error. Slow relaxation and errors in the molecular interaction could move both curves.</p>
    </div>
    <figure class="rn-phase" aria-labelledby="rn-phase-legend">
      <figcaption id="rn-phase-legend">Liquid probability</figcaption>
      <svg viewBox="0 0 438 284" role="img" aria-label="Liquid probability rises with activity. The 21.5 Å curve is steeper near the midpoint than the 18.5 Å curve.">
        ${[0, .25, .5, .75, 1].map(p => `<path d="M56 ${y(p)}h360" stroke="var(--line-2)"/><text x="49" y="${y(p)}" dy=".32em" text-anchor="end">${100*p}%</text>`).join("")}
        ${[0, 6, 12, 18, 24].map(i => `<text x="${x(i)}" y="269" text-anchor="middle">${rows[i]!.activity}</text>`).join("")}
        ${series}
        <g data-phase-mark transform="translate(${initial.x} 0)">
          <path d="M0 20V244" stroke="var(--text)" stroke-dasharray="2 4"/>
          <circle class="rn-curve-0" cy="${initial.positions[0]}" r="6"/>
          <rect class="rn-curve-1" x="-5" y="-5" width="10" height="10" transform="translate(0 ${initial.positions[1]})"/>
        </g>
      </svg>
      <label for="rn-activity">Activity (10⁻⁶ Å⁻³) <strong data-phase-value>${initial.activity}</strong></label>
      <input type="range" id="rn-activity" min="693" max="717" step="1" value="${initial.activity}" hidden>
      <output for="rn-activity" data-phase-rows='${JSON.stringify(rows)}'>
        ${boxes.map((b, i) => `<span class="rn-curve-${i}">${i ? "■" : "●"} ${b.length_A} Å <b>${initial.estimates[i]}</b></span>`).join("")}
        <span>Large minus small <b>${initial.difference}</b></span>
      </output>
    </figure></div>
    <p class="rn-links"><a href="/research/nitrogen.json" download>Both curves · JSON${icon("down")}</a><a href="${blob("docs/delivery/BD-554/origin/README.md")}">Calculations and limitations${icon("out")}</a></p>
  </section>`;
}
