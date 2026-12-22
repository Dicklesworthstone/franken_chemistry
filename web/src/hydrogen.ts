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
import type exteriorPlan from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-lock.json";
import type exteriorRaw from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior.json";
import type exteriorScore from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-score.json";
import type ranges from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-gas.json";
import type grids from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-grid.json";
import type omissions from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-omit.json";
import type sensitivity from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-inputs.json";
import type shared from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-paired.json";
import type rankings from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-rank.json";
import type angular from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-angles.json";
import type basisSchedule from "../../docs/delivery/BD-554/origin/diagnostics/H2.basis-limit-lock.json";
import type windowLock from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-lock.json";
import type windowBlocks from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-blocks.json";
import type windowScore from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-score.json";
import type windowNoise from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-noise.json";
import type windowAnchor from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-anchor.json";
import type windowBlend from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-blend.json";
import { blob } from "./layout";
import { icon } from "./parts";

const folder = join(import.meta.dir, "../../docs/delivery/BD-554/origin/diagnostics");
const sources = {
  "H2.basis-limit-lock.json": "a7765cabbbf916eb537a612cad3d2464f9a966b4da7ec36b118df65148130b68",
  "H2.window-lock.json": "6293eed65fef1131f1b66f109cf01d738801e745afece2e11502bd35e9b16a3d",
  "H2.window-blocks.json": "86d19dca1242b2f360cfe655370632e260d1e5927c1309238614ecb6ea55826a",
  "H2.window-score.json": "328f8e3fbb84f84ef1ea3f5874760290ac8d4a3d5457582fef388ccdfbdb5143",
  "H2.window-noise.json": "fe9e8d9d442f9b39813ffa430ab38c77d27e21cdf328c15fac30d50119d1361e",
  "H2.window-anchor.json": "bad54da2999e7d2d76b6b9911485ea23a9ef54dd6d364dee3f6597fef4b0618b",
  "H2.window-blend.json": "1e71ec6ba04dc4c2e8e3c93ff748548934c4f1eee80307e1932232ebd5b6dbda",
  "H2.exterior-angles.json": "b6b1568db36f0b949c473801a610caf3d29eb0c11f2692eb1171fb92497f4a53",
  "H2.exterior-inputs.json": "b3bc6375171a9dd9653e23a25eaf3fe6439a75252129231747e256188e725bed",
  "H2.exterior-paired.json": "4ade4a4f0ed6bff17d8a59770888def29dd0884397efc8538353cf937031e315",
  "H2.exterior-rank.json": "cd775429f0aa193c0a71c85392d69ea8235dee0bcf38c97609db8f68d1a0e7d5",
  "H2.exterior-lock.json": "9b7906890b838e3c9d9438e342b6edfc343e75ffaaa8b1221d20b3a1fd2af84a",
  "H2.exterior.json": "548015667346c13ead081b61697ed96a15e6aeabca589ba5a112a15a2c481e92",
  "H2.exterior-score.json": "16c4f7aae3d8512f6a9773c1d6559eabe88b1d937cf6edcf431221c8420d5f0c",
  "H2.exterior-gas.json": "596458207c673e16ff587675565c462f672d8fa35ca95df8b60a94ee64d7b3ea",
  "H2.exterior-grid.json": "c2d415e4242085663590b660e22c8c120d3b9911935d0a947dde883186ad0641",
  "H2.exterior-omit.json": "d19c770cec1735dc07af56fa14cc28e830b9158e0d63afea61ad92c4ae3afec2",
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

// Both predictions used the same scaled coefficient. Taking their difference
// cancels every older input. Only the two direct columns enter this range.
function outerContrast(study: typeof exteriorScore, angles: typeof angular, limit: number) {
  const a = study.radii.find(row => row.r_A === 5.1);
  const b = study.radii.find(row => row.r_A === 6.7);
  if (!a || !b || a.count !== 9 || b.count !== 9 || a.rows.some((v, i) => {
    const other = b.rows[i];
    return !other || v.pose !== other.pose ||
      !(Math.abs(v.forecast_K * a.r_A ** 6 - other.forecast_K * b.r_A ** 6) < 1e-10);
  })) throw Error("Outer shells do not share the forecast coefficient");
  const signed = a.mean_K * a.r_A ** 6 - b.mean_K * b.r_A ** 6;
  const half = study.controls.noise_K * (a.r_A ** 6 + b.r_A ** 6);
  if (!(Math.abs(signed - (b.scaled_mean_error_K_A6 - a.scaled_mean_error_K_A6)) < 1e-10))
    throw Error("Inconsistent outer mean difference");
  const scale = a.r_A ** 6 + b.r_A ** 6;
  const gaps = angles.weights.map(weights => {
    if (weights.length !== 9 || weights.some(w => w < 0) ||
        Math.abs(weights.reduce((sum,w) => sum + w, 0) - 1) > 1e-12)
      throw Error("Invalid angular weights");
    const mean = (shell: (typeof study.radii)[number]) => shell.rows.reduce(
      (sum, row, i) => sum + row.D_K * weights[i]!, 0);
    return mean(a) * a.r_A ** 6 - mean(b) * b.r_A ** 6;
  });
  const closest = Math.max(...gaps);
  const high = closest + half;
  const firstContact = Math.max(0, -limit - closest) / scale;
  if (gaps.length !== 16 || !(Math.abs(gaps[0]! - signed) < 1e-10 &&
      Math.abs(high - angles.direct.joint[1]!) < 1e-10 &&
      Math.abs(firstContact - angles.direct.first_contact_K) < 1e-14) ||
      (high >= -limit) !== angles.tests.direct_joint_reaches_minus_30)
    throw Error("Changed angular comparison");
  return { range_A: [a.r_A, b.r_A], signed, low: signed - half, high: signed + half, unit: "K A^6",
    angular_high: high, first_contact_K: firstContact,
    post_reveal: true, original_forecast_passed: study.passed };
}

// D is an energy difference between two *corrections*. Reconstruct it from all six
// fragments. These classical changes cannot be added to the earlier quantum gas results.
function exteriorComparison(plan: typeof exteriorPlan, raw: typeof exteriorRaw, study: typeof exteriorScore,
    gas: typeof ranges, grid: typeof grids, omit: typeof omissions, input: typeof sensitivity,
    paired: typeof shared, rank: typeof rankings, angles: typeof angular) {
  const mainJobs = raw.rows.filter(row => row.job[0] === "dz" || row.job[0] === "tz");
  if (plan.sources["H2.tilt-score.json"] !== sources["H2.tilt-score.json"] ||
      raw.lock !== sources["H2.exterior-lock.json"] || study.lock !== raw.lock ||
      study.input_sha256 !== sources["H2.exterior.json"] ||
      gas.sources["H2.exterior-score.json"] !== sources["H2.exterior-score.json"] ||
      grid.sources["H2.exterior-gas.json"] !== sources["H2.exterior-gas.json"] ||
      omit.sources["H2.exterior-grid.json"] !== sources["H2.exterior-grid.json"] ||
      input.sources["H2.exterior-score.json"] !== sources["H2.exterior-score.json"] ||
      input.forecast_passed !== study.passed ||
      paired.sources["H2.exterior-omit.json"] !== sources["H2.exterior-omit.json"] ||
      rank.sources["H2.exterior-paired.json"] !== sources["H2.exterior-paired.json"] ||
      angles.sources["H2.exterior-gas.json"] !== sources["H2.exterior-gas.json"] ||
      angles.original_forecast_passed !== study.passed || angles.rows.length !== gas.rows.length ||
      angles.unit !== gas.unit || angles.energy_unit !== "K A^6" || !(angles.guard > 0) ||
      ![input, paired, rank, angles].every(item => item.registered_after_scoring) ||
      raw.rows.length !== 92 || mainJobs.length !== 78 || plan.forecasts.length !== 39 ||
      !study.usable || !Object.values(study.controls.checks).every(Boolean) ||
      study.controls.repeats.length !== 7 || study.controls.noise_K < plan.limits.noise_floor_K ||
      gas.unit !== "cm3/mol" || gas.radii_A[0] !== 2.4 || gas.radii_A.at(-1) !== 6.7 ||
      gas.pose_forecast_passed !== study.passed || study.radii.length !== 5 || gas.rows.length !== 6)
    throw Error("Incompatible hydrogen exterior calculation");
  function delta(index: number, basis: string, i: number, r: number) {
    const job = mainJobs[index];
    if (!job || job.job[0] !== basis || job.job[1] !== i || job.job[2] !== r || job.hartree.length !== 3)
      throw Error("Unpaired exterior pose");
    return plan.hartree_K * job.hartree.reduce((s, f, j) =>
      s + (j === 2 ? 1 : -1) * (f.energies[3]! - f.energies[2]!), 0);
  }
  let n = 0;
  const distances = study.radii.map(shell => {
    const targets = shell.rows.filter(x => x.new);
    if (shell.rows.length !== 9 || targets.length !== shell.count ||
        shell.passed !== Object.values(shell.tests).every(Boolean)) throw Error("Inconsistent hydrogen shell");
    let sum = 0;
    for (const x of targets) {
      const y = plan.forecasts[n];
      const dz = delta(2*n, "dz", x.pose-1, x.r_A);
      const tz = delta(2*n+1, "tz", x.pose-1, x.r_A);
      const sign = Math.abs(x.D_K) <= x.noise_K ? "unresolved" : x.D_K < 0 ? "negative" : "positive";
      if (y?.pose !== x.pose || y.r_A !== shell.r_A || x.r_A !== y.r_A || y.D_K !== x.forecast_K ||
          x.noise_K !== study.controls.noise_K || x.sign !== sign ||
          !(Math.abs(tz-dz-x.D_K) < 1e-8)) throw Error("Changed exterior energy or sign");
      sum += Math.abs(y.D_K - x.D_K);
      n++;
    }
    if (!(Math.abs(sum / targets.length - shell.mae_K) < 1e-12)) throw Error("Changed exterior mean error");
    const range = input.groups.find(g => g.r_A === shell.r_A);
    if (!range || range.nominal !== shell.scaled_mean_error_K_A6 ||
        shell.tests.mean !== (Math.abs(range.nominal) <= plan.limits.mean_K_A6) ||
        !(range.low <= range.nominal && range.nominal <= range.high))
      throw Error("Changed exterior sensitivity");
    return { r_A: shell.r_A, mae_K: shell.mae_K, count: shell.count, mean_K: shell.mean_K,
      scaled_mean_error_K_A6: range.nominal, sensitivity_K_A6: { low: range.low, high: range.high },
      directions: shell.directions, tests: shell.tests, passed: shell.passed };
  });
  if (n !== 39 || study.passed !== distances.every(d => d.passed)) throw Error("Changed exterior verdict");
  const rows = gas.rows.map(({ T_K, native, transfer }, i) => {
    const envelope = angles.rows[i];
    if (envelope?.T_K !== T_K) throw Error("Changed angular temperature");
    for (const key of ["native", "transfer"] as const) for (const method of ["scaled", "linear"] as const) {
      const { inner, outer } = (key === "native" ? native : transfer)[method].bands;
      const { full, joint, both_negative } = envelope[key][method];
      const original = [outer.low-inner.high, outer.signed-inner.signed, outer.high-inner.low];
      if (!both_negative || full.length !== 3 || joint.length !== 2 ||
          original.some((v,j) => !(Math.abs(v - full[j]!) < 1e-10 &&
            joint[0]! <= v + 1e-10 && v <= joint[1]! + 1e-10)))
        throw Error("Inconsistent inner and tail comparison");
    }
    if (plan.T_K[i] !== T_K || grid.rows[i]?.T_K !== T_K || omit.rows[i]?.T_K !== T_K)
      throw Error("Changed exterior temperature");
    for (const model of [native, transfer]) for (const { bands } of [model.scaled, model.linear]) {
      const { inner, window, near, far, outer, covered } = bands;
      if (!(Math.abs(near.signed + far.signed - outer.signed) < 1e-12 &&
          Math.abs(inner.signed + window.signed + outer.signed - covered.signed) < 1e-12))
        throw Error("Changed exterior partition");
      for (const part of Object.values(bands)) {
        if (part.poses.length !== 9 || !(part.low <= part.signed && part.signed <= part.high &&
            Math.abs(part.poses.reduce((x,y) => x+y,0) - part.signed) < 1e-12))
          throw Error("Inconsistent exterior angles or numerical range");
      }
    }
    const pairedRow = paired.rows[i], challenge = rank.rows[i];
    if (pairedRow?.T_K !== T_K || challenge?.T_K !== T_K) throw Error("Changed omission temperature");
    const original = pairedRow.native.scaled, varied = challenge.native.scaled;
    const lead = rank.omitted_A.indexOf(varied.leader_A);
    const example = varied.trials.find(x => x.target_A === varied.largest_gap_at_A);
    if (lead < 0 || !example || varied.leader_A !== original.largest_signed_at_A ||
        (varied.verdict === "separated") !== original.separated ||
        (varied.verdict === "reversed") !== (example.gap > 2 * paired.guard) ||
        !(Math.abs(Math.abs(example.changes[rank.omitted_A.indexOf(example.rival_A)]!) -
          Math.abs(example.changes[lead]!) - example.gap) < 1e-12))
      throw Error("Changed omission ranking");
    return { T_K, native, transfer, DZ_only: omit.rows[i]!.native.DZ_only,
      native_scaled_omissions: { leader_A: varied.leader_A, verdict: varied.verdict,
        ranges: original.omitted.map(({omit_A, low, signed, high, sign}) => ({omit_A, low, signed, high, sign})),
        example } };
  });
  return {
    scope: "Rigid H₂. Difference of full CI corrections in K. Classical changes over 2.40–6.70 Å only, in cm³/mol.",
    noise_K: study.controls.noise_K, distances, passed: study.passed, rows, ordering_passed: gas.ordering_passed,
    tests: gas.tests, limits: plan.limits, interpolation: grid.tests, omissions: omit.tests,
    radii_A: gas.radii_A, omission_order_A: rank.omitted_A, angular: angles,
    outer_contrast: outerContrast(study, angles, plan.limits.mean_K_A6),
  };
}

// Compare the two signed changes within each block before estimating the sampling error.
function quantumComparison(base: typeof gas, classical: typeof ranges, schedule: typeof basisSchedule,
  plan: typeof windowLock, blocks: typeof windowBlocks, result: typeof windowScore,
  noise: typeof windowNoise, origin: typeof windowAnchor, blends: typeof windowBlend) {
  const same = (a: number, b: number) => Math.abs(a - b) < 1e-10;
  for (const file of [plan, result, noise, origin, blends]) {
    for (const [name, sha] of Object.entries(file.sources))
      if (sources[name as keyof typeof sources] !== sha) throw Error("Changed quantum input " + name);
  }
  if (plan.models.native !== "ci" || plan.models.transfer !== "post" || plan.odd_fraction !== 0.75 ||
      plan.effective_A !== schedule.effective_A || plan.slices.join() !== "16,32,64" ||
      plan.blocks !== 8 || plan.samples !== 8192 || plan.edges_A.join() !== "2.4,2.7,4.55,5.1,6.7" ||
      blocks.lock !== sources["H2.window-lock.json"] || result.pose_forecast_passed ||
      result.control_values !== 288 || result.max_batch_error > plan.limits.closure ||
      blends.passed || blends.tests.last_gap.passed !== 0 ||
      blends.knots_A.join() !== classical.radii_A.join() || blends.slices.join() !== plan.slices.join() ||
      [blocks, result, noise, origin, blends].some(file => file.unit !== "cm3/mol" || file.rows.length !== 6))
    throw Error("Changed quantum window or exposure");
  const rows = plan.T_K.map((T_K, i) => {
    const raw = blocks.rows[i]!, scored = result.rows[i]!, joint = noise.rows[i]!, audit = origin.rows[i]!;
    const mixed = blends.rows[i]!;
    if ([raw, scored, joint, audit, mixed, base.rows[i]!, classical.rows[i]!].some(r => r.T_K !== T_K) ||
        schedule.inner[i]!.join() !== base.rows[i]!.seeds.join())
      throw Error("Unpaired quantum temperature or seeds");
    function surface(model: "native" | "transfer") {
      const prior = base.rows[i]!.blocks[model === "native" ? "ci" : "post"];
      const { raw: sample, envelope } = mixed[model];
      if (sample.blocks.length !== 8 || sample.blocks.some(b => b.length !== 3 || b.some(x => x.length !== 128)))
        throw Error("Incomplete radial interpolation study");
      function local(mask: number) {
        const values = sample.blocks.map(b => b[2]![mask]!);
        const mean = values.reduce((s,x) => s+x, 0) / 8;
        const SE = Math.sqrt(values.reduce((s,x) => s+(x-mean)**2, 0) / 56);
        if (!same(mean, envelope.mean[mask]!) || !same(SE, envelope.SE[mask]!))
          throw Error("Changed local interpolation");
        const allowance = envelope.node_cost[mask]! + blends.limits.pad;
        const step = envelope.step[mask]! + envelope.node_step_cost[mask]! + blends.limits.pad;
        const retained = Math.abs(mean) > 3*SE + allowance && step <= blends.limits.slices;
        return { mean, SE, allowance, step, order: retained ? (mean < 0 ? "tail" : "inner") : "unresolved" };
      }
      if (raw.controls[model].some((row, j) => row.some((x, k) => !same(x, prior[j]![k]!))))
        throw Error("Changed reference path");
      function compare(rule: "scaled" | "linear") {
        const c = classical.rows[i]![model][rule].bands;
        const q = scored[model][rule].scenarios.signed.quantum;
        const stats = joint[model][rule].controlled, test = audit[model][rule];
        const values = raw.blocks[model][rule].map(block => {
          const parts = block.parts[1]![2]!;
          if (!same(parts.reduce((s,x) => s+x, 0), block.whole[1]![2]!))
            throw Error("Changed paired gas sum");
          return c.outer.signed - c.inner.signed + parts[2]! + parts[3]! - parts[0]!;
        });
        const mean = values.reduce((s,x) => s+x, 0) / 8;
        const SE = Math.sqrt(values.reduce((s,x) => s+(x-mean)**2, 0) / 56);
        const lower = Math.abs(mean) - 3*SE - stats.mean_loss - 3*stats.SE_loss - stats.nonlinear_loss - noise.pad;
        const mask = rule === "scaled" ? 0 : 127;
        if (values.some((x, j) => !same(x, sample.blocks[j]![2]![mask]!)))
          throw Error("Changed uniform interpolation");
        if (values.length !== 8 || !same(q.outer.mean - q.inner.mean, mean) ||
            !same(q.inner.mean + q.window.mean + q.outer.mean, q.total.mean) ||
            !same(q.outer_minus_inner.SE, SE) || !same(stats.mean, mean) || !same(stats.SE, SE) ||
            !same(stats.lower_margin, lower) || (lower > 0) !== (stats.status === "retained") ||
            !same(test.cyclic.mean - test.direct.mean, test.cyclic_minus_direct.mean))
          throw Error("Inconsistent finite-range hydrogen response");
        return {
          inner: q.inner.mean, tail: q.outer.mean, total: q.total.mean, total_SE: q.total.SE,
          tail_minus_inner: stats.mean, SE: stats.SE, lower_margin: stats.lower_margin, status: stats.status,
          direct: test.direct, start: test.first, all_starts: test.cyclic,
        };
      }
      return { scaled: compare("scaled"), linear: compare("linear"),
        innerLinear: local(1), farLinear: local(64), bothTailLinear: local(96),
        allBlends: envelope.joint.status };
    }
    return { T_K, native: surface("native"), transfer: surface("transfer") };
  });
  const tests = Object.values(blends.tests);
  const localChecks = { tested: tests.reduce((n, t) => n+t.tested, 0), passed: tests.reduce((n, t) => n+t.passed, 0) };
  const cool = rows.find(row => row.T_K === 250)!.transfer, warm = rows.find(row => row.T_K === 300)!.transfer;
  if (cool.innerLinear.order !== "inner" || cool.farLinear.order !== "tail" ||
      warm.farLinear.mean <= 3*warm.farLinear.SE || warm.farLinear.order !== "unresolved" ||
      warm.bothTailLinear.order !== "unresolved" || localChecks.passed + 1 !== localChecks.tested)
    throw Error("Changed local counterexample or missed prediction");
  return { unit: plan.unit, edges_A: plan.edges_A, blocks: plan.blocks, slices: plan.slices, rows, localChecks,
    scope: "Normal hydrogen. Only the correction is restricted to 2.40–6.70 Å. Orders use three paired SE and independent input shifts on fixed paths." };
}

export function readHydrogen(read = (name: string) => readFileSync(join(folder, name))) {
  type Input = typeof lock | typeof score | typeof gas | typeof basisLock | typeof fragments | typeof basisScore
    | typeof basisSchedule | typeof windowLock | typeof windowBlocks | typeof windowScore
    | typeof windowNoise | typeof windowAnchor | typeof windowBlend
    | typeof exteriorPlan | typeof exteriorRaw | typeof exteriorScore | typeof ranges | typeof grids | typeof omissions
    | typeof sensitivity | typeof shared | typeof rankings | typeof angular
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
  const classical = load<typeof ranges>("H2.exterior-gas.json");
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
    scope: "Hydrogen pair. The primary quantum B₂ shifts use 36 orbitals, a 19 Å cutoff and paired sampling SE. The separate classical and quantum perturbations cover 2.40–6.70 Å.",
    basis: plan.basis, orbitals: plan.orbitals, bond_A: plan.bond_A, unit: paths.B2_unit, sources_sha256: sources,
    poses: { count: fitting.count, required: plan.limits.hits, fitting: fitting.hits, excitation: excitation.hits },
    basisTest: basisComparison(load<typeof basisLock>("H2.triple-lock.json"),
      load<typeof fragments>("H2.triple.json"), load<typeof basisScore>("H2.triple-score.json"), energy),
    tiltTest: angularTest(load<typeof tiltPlan>("H2.tilt-lock.json"), load<typeof predictions>("H2.tilt-predictions.json"),
      load<typeof radial>("H2.tilt-radial.json"), load<typeof tiltFragments>("H2.tilt.json"),
      load<typeof tiltScore>("H2.tilt-score.json")),
    exterior: exteriorComparison(load<typeof exteriorPlan>("H2.exterior-lock.json"),
      load<typeof exteriorRaw>("H2.exterior.json"), load<typeof exteriorScore>("H2.exterior-score.json"),
      classical, load<typeof grids>("H2.exterior-grid.json"),
      load<typeof omissions>("H2.exterior-omit.json"), load<typeof sensitivity>("H2.exterior-inputs.json"),
      load<typeof shared>("H2.exterior-paired.json"), load<typeof rankings>("H2.exterior-rank.json"),
      load<typeof angular>("H2.exterior-angles.json")),
    quantumRange: quantumComparison(paths, classical, load<typeof basisSchedule>("H2.basis-limit-lock.json"),
      load<typeof windowLock>("H2.window-lock.json"), load<typeof windowBlocks>("H2.window-blocks.json"),
      load<typeof windowScore>("H2.window-score.json"), load<typeof windowNoise>("H2.window-noise.json"),
      load<typeof windowAnchor>("H2.window-anchor.json"), load<typeof windowBlend>("H2.window-blend.json")),
    rows,
  };
}

export const hydrogenData = readHydrogen();

export function hydrogenComparison() {
  const { poses, rows, orbitals, basisTest, tiltTest, exterior: edge, quantumRange } = hydrogenData;
  const warm = quantumRange.rows.find(row => row.T_K === 400)!.native.linear;
  const at250 = quantumRange.rows.find(row => row.T_K === 250)!.transfer;
  const at300 = quantumRange.rows.find(row => row.T_K === 300)!.transfer;
  const volume = (x: number) => x.toFixed(6).replace("-", "−");
  const bandCell = (d: typeof warm) =>
    `<td>${volume(d.tail_minus_inner)}${d.status === "retained" ? "" : " ?"}<br>± ${volume(d.SE)}</td>`;
  const scored = edge.distances.reduce((sum, row) => sum + row.count, 0);
  const split = edge.angular.rows.filter(r => [r.native.scaled,r.native.linear].every(v =>
    v.joint[1]! < -edge.angular.guard) && [r.transfer.scaled,r.transfer.linear].every(v =>
    v.joint[0]! > edge.angular.guard));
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
    <details class="rn-basis" id="h2-original-test">
      <summary>Does the same energy correction work in 92 orbitals? ${basisTest.hits} of ${basisTest.rows.length} within tolerance</summary>
      <p>Full CI lowered the energy in every case. We needed ${basisTest.required} matches to use the smaller calculation as a predictor. Both misses came from the same orientation, with the two bonds twisted 90° relative to one another.</p>
      <p>At 3.32 Å the weighted average across nine orientations changed from <strong>${kelvin(basisTest.well_forecast_K)} K</strong> in 36 orbitals to <strong>${kelvin(basisTest.well_actual_K)} K</strong> in 92. That average just met the 0.15 K limit. It hid a larger error for one orientation.</p>
      <table><caption>Both misses · full CI energy change in K</caption>
        <thead><tr><th scope="col">Gap (Å)</th><th scope="col">36</th><th scope="col">92</th><th scope="col">Limit</th></tr></thead>
        <tbody>${misses.map(row => `<tr><th scope="row">${row.r_A.toFixed(2)}</th><td>${kelvin(row.forecast_K)}</td><td>${kelvin(row.actual_K)}</td><td>${kelvin(row.bound_K)}</td></tr>`).join("")}</tbody>
      </table>
      <p class="rn-fine">The gap is the distance between molecular centers. The limit applies to the absolute difference between columns. The original test sampled only three orientations at each of the other two distances. Later calculations leave its verdict unchanged.</p>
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
    <details class="rn-basis rn-exterior">
      <summary>What did we miss outside 2.70–4.55 Å?</summary>
      <p>We had 33 calculated poses at five distances in 92 orbitals. We predicted the corrections for
        ${scored} more poses before calculating them, adding three distances and filling in the gaps
        at 2.70 and 4.55 Å. That gives nine orientations at each of eight distances.</p>
      <p>For each pose, we compared the full CI correction in 92 orbitals with the one in 36.
        The forecast for this extra energy <strong>${edge.passed ? "passed" : "missed"}</strong> the test.
        ${edge.distances.filter(r => r.passed).length} of 5 distances met every requirement.
        The numerical threshold for the ${scored} scored differences was ${(edge.noise_K*1e6).toPrecision(3)} µK.</p>
      <table><caption>Mean absolute error for ${scored} energy predictions</caption>
        <thead><tr><th scope="col">Gap (Å)</th><th scope="col">Scored poses</th><th scope="col">Error (K)</th><th scope="col">Test</th></tr></thead>
        <tbody>${[...edge.distances].sort((a,b) => a.r_A-b.r_A).map(r =>
          `<tr><th scope="row">${r.r_A.toFixed(2)}</th><td>${r.count}</td><td>${r.mae_K.toPrecision(3)}</td><td>${r.passed ? "Pass" : "Miss"}</td></tr>`).join("")}</tbody>
      </table>
      ${edge.distances.filter(r => !r.tests.mean).map(r => `<p class="rn-mean-miss">At ${r.r_A.toFixed(2)} Å
        we predicted too much ${r.scaled_mean_error_K_A6 < 0 ? "attraction" : "repulsion"} on average.
        The test multiplies the weighted mean error by distance to the sixth power.
        Its magnitude was ${Math.abs(r.scaled_mean_error_K_A6).toFixed(2)} K·Å⁶, above the limit of
        ${edge.limits.mean_K_A6} K·Å⁶. Varying the inputs after scoring gave a signed range from
        ${r.sensitivity_K_A6.low.toFixed(2)} to ${r.sensitivity_K_A6.high.toFixed(2)} K·Å⁶.
        The original failure stands.</p>`).join("")}
      <p class="rn-carry">Could we use the value at 5.10 Å to predict the one at 6.70 Å?
        We checked this after seeing both results. Holding the correction times r⁶ constant
        gives a scaled mean error of ${edge.outer_contrast.signed.toFixed(2)} K·Å⁶.
        This comparison cancels the older inputs. The range from ${edge.outer_contrast.low.toFixed(2)}
        to ${edge.outer_contrast.high.toFixed(2)} K·Å⁶
        ${edge.outer_contrast.high < -edge.limits.mean_K_A6 ? "still falls below" : "does not fall entirely below"} the cutoff of
        −${edge.limits.mean_K_A6} K·Å⁶.</p>
      <p>Now hold the 36-orbital reference fixed. Add only this extra energy between 2.40 and 6.70 Å.
        To fill gaps we multiply the energy by the sixth power of distance, interpolate in inverse distance,
        then undo that scaling. The total includes the original window.</p>
      <table><caption>Classical change in B₂ · cm³/mol</caption>
        <thead><tr><th scope="col">K</th><th scope="col">Inner</th><th scope="col">Tail</th><th scope="col">Total</th></tr></thead>
        <tbody>${edge.rows.map(r => {
          const b = r.native.scaled.bands;
          return `<tr><th scope="row">${r.T_K}</th>${[b.inner,b.outer,b.covered].map(x =>
            `<td>${kelvin(x.signed)}${x.sign==="unresolved"?" ?":""}</td>`).join("")}</tr>`;
        }).join("")}</tbody>
      </table>
      <p>Inner covers 2.40–2.70 Å. The tail covers 4.55–6.70 Å. We predicted that the tail would give
        a more negative change at 100 K and the inner region at 400 K. This <strong>${edge.ordering_passed ? "passed" : "missed"}</strong>
        the check across both interpolation rules and the numerical sensitivity ranges.</p>
      <p class="rn-angles">We varied how much each of the nine poses counts while preserving five
        angular averages. We expected that to bring the 5.10 to 6.70 Å comparison inside the cutoff.
        The closest result was ${edge.outer_contrast.angular_high.toFixed(3)} K·Å⁶.
        ${split.map(r => `At ${r.T_K} K the tail contributes more on the 36-orbital reference,
        but the inner region contributes more on the larger composite. Both interpolation rules agree.`).join(" ")}
        This check cannot cover angles we never sampled.</p>
      <p>Which distance matters most? We removed each interior distance in turn, then varied the shared
        energies within their numerical thresholds. That changed the leading distance at
        ${edge.rows.filter(row => row.native_scaled_omissions.verdict === "reversed").length} of
        ${edge.rows.length} temperatures. The JSON includes an example for each temperature.</p>
      <p class="rn-fine">A question mark means the sign could change within the numerical range.
        The 92-orbital comparison stops at 6.70 Å. It cannot give a full gas prediction.
        Adding these classical changes to the quantum values above would mix two different calculations.</p>
    </details>
    <details class="rn-basis rn-window">
      <summary>Does motion change which distances matter?</summary>
      <p>Follow a moving pair through 64 positions. At each one we apply the extra correction
        from the larger orbital basis only between 2.40 and 6.70 Å. The underlying interaction
        stays in place everywhere. A single path can cross several distance bands.</p>
      <p>Compare the tail (4.55–6.70 Å) with the inner flank (2.40–2.70 Å). Negative values
        mean the tail contributes more attraction. Positive values favor the inner flank.
        At 300 K the two surfaces give different answers when we use one interpolation rule
        across all seven intervals. A different rule on each interval can blur that distinction.</p>
      <table><caption>Quantum change in B₂ · tail minus inner flank ± sampling SE · cm³/mol</caption>
        <thead><tr><th scope="col">K</th><th scope="col">36 orbitals</th><th scope="col">Composite</th></tr></thead>
        <tbody>${quantumRange.rows.map(r => `<tr><th scope="row">${r.T_K}</th>${bandCell(r.native.scaled)}${bandCell(r.transfer.scaled)}</tr>`).join("")}</tbody>
      </table>
      <p class="rn-fine">The table uses r⁶ scaling. We varied all 72 energy differences independently
        within their numerical thresholds. A question mark means we could not separate the two
        contributions by three paired standard errors. Eight groups supply the sampling errors.</p>
      <p class="rn-local">On the composite at 250 K, using straight lines only from 2.40 to 2.70 Å
        gives ${volume(at250.innerLinear.mean)} cm³/mol. Using them only from 5.10 to 6.70 Å gives
        ${volume(at250.farLinear.mean)}. These opposite rankings survive the input and sampling checks.
        All other intervals keep r⁶ scaling.</p>
      <p class="rn-local">We expected the second change to favor the tail at 300 K too. It gave
        ${volume(at300.farLinear.mean)} ± ${volume(at300.farLinear.SE)} cm³/mol. The sign was opposite
        to our forecast and becomes uncertain when we vary the input energies. That was the one miss
        in ${quantumRange.localChecks.tested} numerical tests of the distance intervals.</p>
      <p>Why follow each position? On the 36-orbital surface at 400 K using straight lines,
        assigning the energy where it acts gives ${volume(warm.direct.mean)} cm³/mol.
        Assigning the whole change to the starting distance gives ${volume(warm.start.mean)}.
        Even averaging over all 64 starts gives ${volume(warm.all_starts.mean)}, reversing the ranking.</p>
      <p class="rn-fine">That comparison uses the raw paths. The table uses a classical calculation
        to reduce sampling noise. These finite-range estimates leave the full gas response unknown.
        The earlier forecast misses still stand.</p>
    </details>
    <p class="rn-links"><a href="/research/hydrogen.json" download>Energy tests and gas samples · JSON${icon("down")}</a><a href="${blob("docs/delivery/BD-554/origin/README.md")}#what-changes-when-all-four-electrons-can-excite">Methods and forecasts${icon("out")}</a></p>
  </section>`;
}
