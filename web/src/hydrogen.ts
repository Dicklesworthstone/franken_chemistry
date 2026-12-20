/** Only the rigid double-zeta experiment belongs here. No transferred corrections or experimental data. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type lock from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-lock.json";
import type score from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-score.json";
import type gas from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-gas.json";
import { blob } from "./layout";
import { icon } from "./parts";

const folder = join(import.meta.dir, "../../docs/delivery/BD-554/origin/diagnostics");
const sources = {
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

export function readHydrogen(read = (name: string) => readFileSync(join(folder, name))) {
  function load<T extends typeof lock | typeof score | typeof gas>(name: keyof typeof sources): T {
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
    rows,
  };
}

export const hydrogenData = readHydrogen();

export function hydrogenComparison() {
  const { poses, rows, orbitals } = hydrogenData;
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
      <p class="rn-fine">The molecules have fixed bond lengths. We used a small orbital basis and a 19 Å cutoff. How much of this effect survives in a larger basis remains open. The original hydrogen phase forecast still misses its experimental target.</p>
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
    <p class="rn-links"><a href="/research/hydrogen.json" download>Paired changes and blocks · JSON${icon("down")}</a><a href="${blob("docs/delivery/BD-554/origin/README.md")}#what-changes-when-all-four-electrons-can-excite">Methods and forecasts${icon("out")}</a></p>
  </section>`;
}
