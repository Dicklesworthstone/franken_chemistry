/** Rigid hydrogen. Keep the double-zeta gas and the larger-basis energy test separate. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type lock from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-lock.json";
import type score from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-score.json";
import type gas from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-gas.json";
import type basisLock from "../../docs/delivery/BD-554/origin/diagnostics/H2.triple-lock.json";
import type fragments from "../../docs/delivery/BD-554/origin/diagnostics/H2.triple.json";
import type basisScore from "../../docs/delivery/BD-554/origin/diagnostics/H2.triple-score.json";
import type tiltPlan from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt-lock.json";
import type predictions from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt-predictions.json";
import type radial from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt-radial.json";
import type tiltFragments from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt.json";
import type tiltScore from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt-score.json";
import { blob } from "./layout";
import { icon } from "./parts";

const folder = join(import.meta.dir, "../../docs/delivery/BD-554/origin/diagnostics");
const sources = {
  "H2.tilt-lock.json": "0e5b81c4ba4c281bb604c8599d27335a549ab68ae7861c07520493217227c79c",
  "H2.tilt-predictions.json": "6a82b94a3ab1861333f6521e596c98a4e7dccbb78506a7f524ae3524c1606f2c",
  "H2.tilt-radial.json": "528248fc474b77a69d43bbf5ae41b5b2c58e64e77e482081ee7e547a6f0c9e20",
  "H2.tilt.json": "50cab2232d071348e59fbe67d3b9394074f837b338c03ecf3947c84fb9ab8bb9",
  "H2.tilt-score.json": "b95b8fea026f9311d3a1fa666cf69d9e73a9643384b222d4039a7d91505c4d66",
  "H2.triple-lock.json": "bd1a0a9285d32a9d19b7104bfdd515dccfa4f02959298ef4aa83c27b4f862c21",
  "H2.triple.json": "6615c0d7d4990f6c9f2f4acc4a34f8f9bbbef75ec810eb566160d4cfe7c29188",
  "H2.triple-score.json": "42748b17d28475994e83bec25d3cc1292a294ae9447934bbf3072faaca682110",
  "H2.excitation-lock.json": "e51bb72e8e092481e6d21630475c1027660697e3db182333a319c71234061452",
  "H2.excitation-score.json": "f1b73aeedd36bebe27e5e390d8fa481a2a92ca88c866ceaa5bd098f4b91c889d",
  "H2.excitation-gas.json": "325aa8c9b2691cc65d2702b89dc3bd238ce390ac68b2fdb70cfbc342b990f634",
};

function paired(a: number[], b: number[], reported: {mean: number; SE: number}) {
  const n = a.length;
  const shifts = a.map((x, i) => b[i]! - x);
  const mean = shifts.reduce((x, y) => x + y, 0) / n;
  const se = Math.sqrt(shifts.reduce((s, x) => s + (x - mean) ** 2, 0) / (n * (n - 1)));
  if (n !== 8 || b.length !== n || !(mean < 0 && se > 0 &&
      Math.abs(mean - reported.mean) < 1e-12 && Math.abs(se - reported.SE) < 1e-12))
    throw Error("Hydrogen paired change disagrees with the saved blocks");
  return { mean: reported.mean, SE: reported.SE };
}

// Reconstruct both counterpoise interactions from the two ghosts and dimer.
// Keep this pointwise energy test separate from the 36-orbital gas integration.
function basisComparison(plan: typeof basisLock, raw: typeof fragments, result: typeof basisScore, dz: typeof score) {
  const c = result.comparison;
  const limits = plan.limits;
  const direct = raw.rows.filter(row => row.job[0] === "tz");
  if (plan.sources["H2.excitation-score.json"] !== sources["H2.excitation-score.json"] ||
      raw.lock !== sources["H2.triple-lock.json"] || result.lock !== raw.lock ||
      result.input_sha256 !== sources["H2.triple.json"] || !result.usable ||
      !Object.values(result.controls.checks).every(Boolean) || plan.frozen !== 0 ||
      plan.orbitals.dz !== 36 || plan.orbitals.tz !== 92 || direct.length !== 15 || c.rows.length !== 15)
    throw Error("Incompatible hydrogen basis test");

  let weighted = 0, predicted = 0, weight = 0;
  const rows = c.rows.map((row, k) => {
    const { job, hartree } = direct[k]!;
    const i = row.pose - 1;
    const expected = dz.errors.excitation.actual_K[i]![dz.r_A.indexOf(row.r_A)];
    const energy = (j: number) => (hartree[2]!.energies[j]! - hartree[0]!.energies[j]! -
      hartree[1]!.energies[j]!) * plan.hartree_K;
    const change = energy(3) - energy(2);
    const bound = Math.max(limits.floor_K, limits.relative * Math.abs(row.forecast_K));
    if (job[1] !== i || job[2] !== row.r_A || expected !== row.forecast_K ||
        row.forecast_K !== plan.forecast_K[k] || row.bound_K !== bound ||
        !(Math.abs(change - row.actual_K) < 1e-8) || row.hit !== (Math.abs(change - row.forecast_K) <= bound))
      throw Error("Hydrogen basis change disagrees with fragments or forecast");
    if (row.r_A === 3.32) {
      const w = plan.orientations[i]![3]!;
      weight += w;
      weighted += w * change;
      predicted += w * row.forecast_K;
    }
    return row;
  });
  const hits = rows.filter(row => row.hit).length;
  if (hits !== c.hits || !(Math.abs(weight - 1) < 1e-12 &&
      Math.abs(predicted - plan.well_forecast_K) < 1e-12 && Math.abs(weighted - c.well_actual_K) < 1e-8) ||
      c.tests.negative !== rows.every(row => row.actual_K < 0) ||
      c.tests.poses !== (hits >= limits.required) || c.tests.well !== (Math.abs(predicted - weighted) <= limits.well_K) ||
      c.passed !== Object.values(c.tests).every(Boolean))
    throw Error("Hydrogen basis verdict disagrees with the pointwise results");
  return {
    scope: "Rigid H2 pair energies in K. Full CI minus conventional CCSD(T). Angular average only at 3.32 Å.",
    basis: plan.basis, orbitals: plan.orbitals, orientations: plan.orientations,
    well_forecast_K: plan.well_forecast_K, well_actual_K: c.well_actual_K,
    hits, required: limits.required, tests: c.tests, passed: c.passed, rows,
  };
}

// Recount the errors on the six twists at each distance. Never score the three
// fresh right-angle inputs as forecasts for the tilt method.
function angularTest(plan: typeof tiltPlan, sealed: typeof predictions, prior: typeof radial,
    raw: typeof tiltFragments, result: typeof tiltScore) {
  if (plan.sources["H2.triple-lock.json"] !== sources["H2.triple-lock.json"] ||
      prior.sources["H2.triple-score.json"] !== sources["H2.triple-score.json"] ||
      [sealed.lock, raw.lock, result.lock, prior.sources["H2.tilt-lock.json"]].some(v => v !== sources["H2.tilt-lock.json"]) ||
      result.input_sha256 !== sources["H2.tilt.json"] || result.radial_sha256 !== sources["H2.tilt-radial.json"] ||
      raw.predictions_sha256 !== sources["H2.tilt-predictions.json"] || result.predictions_sha256 !== raw.predictions_sha256 ||
      !result.usable || !Object.values(result.controls.checks).every(Boolean) || result.radii.length !== 2 ||
      sealed.rows.length !== 18 || prior.rows.length !== 18 || raw.rows.length !== 21)
    throw Error("Incompatible hydrogen angle test");

  for (const [i, r] of result.radii.entries()) {
    if (r.r_A !== plan.radii_A[i] || r.rows.length !== 9 ||
        r.passed !== Object.values(r.tests).every(Boolean) ||
        r.radial.passed !== Object.values(r.radial.tests).every(Boolean))
      throw Error("Changed hydrogen distance or verdict");
    for (const [j, x] of r.rows.entries()) {
      const stored = sealed.rows[9*i+j], older = prior.rows[9*i+j];
      if (x.pose !== j+1 || x.r_A !== r.r_A || x.anchor !== (j % 3 === 1) ||
          stored?.pose !== x.pose || stored.r_A !== x.r_A || stored.dz_K !== x.dz_K ||
          stored.polar_K !== x.polar_K || stored.pooled_K !== x.pooled_K ||
          older?.pose !== x.pose || older.r_A !== x.r_A || older.radial_K !== x.radial_K)
        throw Error("Changed hydrogen angle prediction");
    }
    for (const key of ["dz_K", "pooled_K", "polar_K", "radial_K"] as const) {
      const sum = r.rows.reduce((s,x) => x.anchor ? s : s + Math.abs(x[key]-x.actual_K), 0);
      if (!(Math.abs(r.methods[key].mae_K - sum/6) < 1e-12)) throw Error("Changed hydrogen angle error");
    }
  }
  if (result.passed !== result.radii.every(r => r.passed) ||
      result.radial_passed !== result.radii.every(r => r.radial.passed))
    throw Error("Changed hydrogen two-distance outcome");
  return {
    scope: "Two fixed separations. Errors in K on six orientations each. Local classical changes per angstrom only.",
    limits: plan.limits, shell_unit: result.shell_unit, radii: result.radii,
    passed: result.passed, radial_passed: result.radial_passed,
  };
}

export function readHydrogen(read = (name: string) => readFileSync(join(folder, name))) {
  type Input = typeof lock | typeof score | typeof gas | typeof basisLock | typeof fragments | typeof basisScore
    | typeof tiltPlan | typeof predictions | typeof radial | typeof tiltFragments | typeof tiltScore;
  function load<T extends Input>(name: keyof typeof sources): T {
    const bytes = read(name);
    if (createHash("sha256").update(bytes).digest("hex") !== sources[name]) throw Error("Changed hydrogen input " + name);
    const result: T = JSON.parse(bytes.toString("utf8"));
    if (result.colour !== "Estimated" || result.admitted !== false || result.grants.length ||
        result.writes_to_chemdb !== false || !result.post_reveal || !result.numerical_only)
      throw Error("Unexpected hydrogen scope");
    return result;
  }

  const plan = load<typeof lock>("H2.excitation-lock.json");
  const energy = load<typeof score>("H2.excitation-score.json");
  const paths = load<typeof gas>("H2.excitation-gas.json");
  const { fitting, excitation } = energy.errors;
  if (energy.lock !== sources["H2.excitation-lock.json"] || paths.source !== sources["H2.excitation-score.json"] ||
      !energy.integrate || !paths.checks.passed || paths.B2_unit !== "cm3/mol" || plan.basis !== "aug-cc-pvdz" ||
      plan.orbitals !== 36 || paths.rows.length !== 6 || !Object.values(energy.controls.checks).every(Boolean) ||
      [fitting, excitation].some(e => e.passed || e.hits >= plan.limits.hits || e.count !== 234))
    throw Error("Incompatible hydrogen results");

  const rows = paths.rows.map(({ T_K, blocks, contrasts }, i) => {
    if (T_K !== plan.T_K[i]) throw Error("Changed hydrogen temperature");
    const last = (x: number[][]) => x.map(block => block[block.length - 1]!);
    const fitted = last(blocks.fitted), conventional = last(blocks.conventional), ci = last(blocks.ci);
    return {
      T_K, blocks: { fitted, conventional, ci },
      fitting: paired(fitted, conventional, contrasts.native_fit.quantum),
      excitation: paired(conventional, ci, contrasts.native_post.quantum),
      total: paired(fitted, ci, contrasts.native_both.quantum),
    };
  });
  return {
    colour: paths.colour, admitted: false, grants: [], writes_to_chemdb: false, post_reveal: true, numerical_only: true,
    scope: "Rigid hydrogen pair, quantum B2 changes at a 19 Å cutoff. Paired sampling SE only.",
    basis: plan.basis, orbitals: plan.orbitals, bond_A: plan.bond_A, unit: paths.B2_unit, sources_sha256: sources,
    poses: { count: fitting.count, required: plan.limits.hits, fitting: fitting.hits, excitation: excitation.hits },
    basisTest: basisComparison(load<typeof basisLock>("H2.triple-lock.json"),
      load<typeof fragments>("H2.triple.json"), load<typeof basisScore>("H2.triple-score.json"), energy),
    tiltTest: angularTest(load<typeof tiltPlan>("H2.tilt-lock.json"), load<typeof predictions>("H2.tilt-predictions.json"),
      load<typeof radial>("H2.tilt-radial.json"), load<typeof tiltFragments>("H2.tilt.json"),
      load<typeof tiltScore>("H2.tilt-score.json")),
    rows,
  };
}

export const hydrogenData = readHydrogen();

export function hydrogenComparison() {
  const { poses, rows, orbitals, basisTest, tiltTest } = hydrogenData;
  const kelvin = (x: number) => x.toFixed(5).replace("-", "−");
  const misses = basisTest.rows.filter(row => !row.hit);
  // On a common axis a smaller effect at high temperature really does look smaller.
  const limit = 1.25;
  function change(label: string, value: { mean: number; SE: number }) {
    const width = -100 * value.mean / limit;
    if (!(width > 0 && width <= 100)) throw Error("Hydrogen comparison outside chart");
    const digits = Math.abs(value.mean) < 0.1 ? 6 : 5;
    return `<div class="rn-shift"><span>${label}</span>
      <b>${value.mean.toFixed(digits)} ± ${value.SE.toFixed(digits)}</b>
      <div aria-hidden="true"><i style="width:${width}%"></i></div></div>`;
  }
  return `<section id="hydrogen" aria-labelledby="rn-hydrogen-title">
    <div class="rn-split"><div class="rn-copy">
      <p class="kick small">Hydrogen gas · Estimated</p>
      <h2 class="d3" id="rn-hydrogen-title">Which shortcut hides more attraction?</h2>
      <p>Bring two hydrogen molecules together. The way their four electrons move together affects the pressure of the gas. The second virial coefficient B₂ measures the contribution of molecular pairs. A lower value means more net attraction at the same temperature.</p>
      <p>We replaced an approximate treatment of electron repulsion called density fitting with direct integrals. Then we replaced CCSD(T) with full configuration interaction (CI), which allows all electron arrangements in the same ${orbitals} orbitals.</p>
      <p>The second change mattered more at every temperature. Both predictions of the energy shifts missed their targets. Removing fitting landed within tolerance for <strong>${poses.fitting} of ${poses.count}</strong> geometries and full CI for <strong>${poses.excitation} of ${poses.count}</strong>. Each needed ${poses.required}.</p>
      <p class="rn-fine">The gas calculation uses fixed bond lengths, 36 orbitals and a 19 Å cutoff. The original hydrogen phase forecast still misses its experimental target.</p>
    </div>
    <fieldset class="rn-lab rn-hydrogen"><legend>Choose a gas temperature</legend>
      ${rows.map((r, i) => `<input class="sr" type="radio" name="h2-temp" id="h2-${r.T_K}" aria-controls="h2-shifts-${r.T_K}"${i ? "" : " checked"}>
        <label for="h2-${r.T_K}">${r.T_K} K</label>
        <div class="rn-view" id="h2-shifts-${r.T_K}">
          <h3>Change in quantum B₂ at ${r.T_K} K</h3>
          <p class="rn-key">cm³/mol ± one paired standard error</p>
          ${change("Remove density fitting", r.fitting)}
          ${change("Allow all excitations", r.excitation)}
          <div class="rn-scale" aria-hidden="true"><span>−${limit}</span><span>0</span></div>
          <p>At ${r.T_K} K, the full CI step lowered B₂ <strong>${(r.excitation.mean / r.fitting.mean).toFixed(1)} times</strong> as much as removing fitting.</p>
          <p class="rn-fine">Each comparison uses the same eight blocks of samples. The ± values cover sampling alone.</p>
        </div>`).join("")}
    </fieldset></div>
    <details class="rn-basis">
      <summary>Does the same energy correction work in 92 orbitals? ${basisTest.hits} of ${basisTest.rows.length} within tolerance</summary>
      <p>Full CI lowered the energy in every case. We needed ${basisTest.required} matches to use the smaller calculation as a predictor. Both misses came from the same orientation, with the two bonds twisted 90° relative to one another.</p>
      <p>At 3.32 Å the weighted average across nine orientations changed from <strong>${kelvin(basisTest.well_forecast_K)} K</strong> in 36 orbitals to <strong>${kelvin(basisTest.well_actual_K)} K</strong> in 92. That average just met the 0.15 K limit. It hid a larger error for one orientation.</p>
      <table><caption>Both misses · full CI energy change in K</caption>
        <thead><tr><th scope="col">Gap (Å)</th><th scope="col">36</th><th scope="col">92</th><th scope="col">Limit</th></tr></thead>
        <tbody>${misses.map(row => `<tr><th scope="row">${row.r_A.toFixed(2)}</th><td>${kelvin(row.forecast_K)}</td><td>${kelvin(row.actual_K)}</td><td>${kelvin(row.bound_K)}</td></tr>`).join("")}</tbody>
      </table>
      <p class="rn-fine">The gap is the distance between molecular centers. The limit applies to the absolute difference between columns. We sampled only three orientations at each of the other two distances. A 92-orbital gas estimate would need more distances and orientations.</p>
    </details>
    <details class="rn-basis rn-tilt">
      <summary>Can three angles predict the other six?</summary>
      <p>Take three calculations in 92 orbitals, each with a different pair of bond tilts. Use their corrections to predict what happens when the molecules twist. We saved the six predictions at each distance before calculating those energies directly.</p>
      <table><caption>Mean absolute error per distance · K</caption>
        <thead><tr><th scope="col">Method</th>${tiltTest.radii.map(r => `<th scope="col">${r.r_A.toFixed(2)} Å</th>`).join("")}</tr></thead>
        <tbody>${(["dz_K","pooled_K","polar_K","radial_K"] as const).map((key,i) =>
          `<tr><th scope="row">${["Unchanged","One offset","Match tilts","Older grid"][i]}</th>${tiltTest.radii.map(r =>
            `<td>${kelvin(r.methods[key].mae_K)}</td>`).join("")}</tr>`).join("")}</tbody>
      </table>
      <p>Matching tilts <strong>${tiltTest.passed ? "passed" : "missed"}</strong> the two-distance test. It had to cut the error of both simpler methods by at least half at each distance. We also checked individual errors, the average over all nine orientations and the local gas effect.</p>
      <p>The older grid <strong>${tiltTest.radial_passed ? "passed" : "missed"}</strong> its separate test. We made that prediction while the three-angle calculations were running, before seeing their energies. It used only the earlier distances and had to halve the unchanged error.</p>
      <p class="rn-fine">Both tests require a mean absolute error of at most 0.025 K on the six other orientations at each distance. They test calculated energies. They cannot establish the accuracy of a gas or phase forecast against measurements.</p>
    </details>
    <p class="rn-links"><a href="/research/hydrogen.json" download>Energy tests and gas samples · JSON${icon("down")}</a><a href="${blob("docs/delivery/BD-554/origin/README.md")}#what-changes-when-all-four-electrons-can-excite">Methods and forecasts${icon("out")}</a></p>
  </section>`;
}
