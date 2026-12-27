/** Internal numerical step for exposure.py duty. The Python reader binds the native
 * records, checks the bath ledgers and supplies exact, nonnegative rational strings. */
import { bounds, lastTick } from "./heat-duty";
import { cmp, minus, over, reduced, text, times, type Fraction } from "./batch-math";
import { exactOf } from "./figures/shared";

type Article = {
  source: string; origin: string; count: number; mass_g: string; initial_K: string;
  recovered_fraction: string; available_J: [string, string];
};
type Stage = { label: string; elapsed_s: string; articles: Article[] };
export type ReheatInput = {
  area_m2: string; depth_mm: string; cp_J_kgK: string; k_W_mK: string; resistance_m2K_W: string;
  ceiling_K: string; duration_s: string; flux_W_m2: string; step_W_m2: string | null;
  chart: [string, string][]; stages: Stage[]; scan_targets?: boolean;
};

function fraction(s: string): Fraction {
  if (typeof s !== "string" || !/^\d{1,400}(?:\/[1-9]\d{0,399})?$/.test(s)) throw Error("Invalid prepared quantity.");
  return exactOf(s);
}

type Point = ReturnType<typeof bounds>;
function proof(r: Point) {
  if (!r.melt_window) throw Error("Missing heating curve.");
  const { at_ceiling: at, sufficient_by, earlier } = r.melt_window;
  return {
    verdict: r.verdict, limits: r.limits, required_J_m2: r.required_J_m2, contact_drop_K: r.contact_drop_K,
    duration_upper_s: r.duration_upper_s, duration_shortfall_lower_s: r.duration_shortfall_lower_s,
    positive_drive: r.positive_drive, sensible_only_rise_upper_K: r.source_rise_sufficient_K,
    comparison_depth_mm: r.comparison_depth_mm, sufficient_by,
    ...(earlier && { earlier }),
    ...(r.melt_window.heat_targets && { heat_targets: r.melt_window.heat_targets }),
    at_ceiling: at && {
      face_rise_K: at.face_rise_K, across_pad_drop_upper_K: at.across_pad_drop_upper_K,
      accessible_latent_upper_J_m2: at.accessible_latent_upper_J_m2,
      sensible_lower_J_m2: at.sensible_at_ceiling_lower_J_m2, latent_lower_J_m2: at.latent_at_ceiling_lower_J_m2,
      total_lower_J_m2: at.total_at_ceiling_lower_J_m2,
    },
  };
}

type Evaluated = { row: Article; solve: (q: Fraction) => Point; point: Point };

function controller(q: Fraction, step: Fraction | null, models: Evaluated[]) {
  const covered = (at: Fraction) => models.map(({ row, solve }) => {
    const result = solve(at);
    if (result.verdict !== "Sufficient") throw Error("Restored duty failed replay.");
    return { source: row.source, ...proof(result) };
  });
  if (!step) {
    // Without a dial, use the least sufficient sensible-only limit of the articles still in question.
    let lower: Fraction | null = null;
    for (const { point } of models) {
      if (point.verdict === "Sufficient") continue;
      const candidate = exactOf(point.sufficient_flux_W_m2);
      if (!lower || cmp(candidate, lower) < 0n) lower = candidate;
    }
    return { lower_duty: lower === null ? null : { flux_W_m2: text(lower), proofs: covered(lower) } };
  }
  const [n, d] = reduced(over(q, step));
  if (d !== 1n || n < 1n || n > 1_000_000_000_000n) throw Error("Invalid prepared dial.");
  const ticks = Number(n);
  const at = (i: number) => times(step, [BigInt(i), 1n]);
  // Both predicates apply to the same setting on every article. Bounds can
  // be controlled by different articles. Counts never relax either condition.
  const through = (test: (point: Point) => boolean) => models.every(m => test(m.point)) ? ticks :
    lastTick(ticks - 1, i => models.every(m => test(m.solve(at(i)))));
  const safe = through(p => p.verdict === "Sufficient");
  const possible = through(p => p.verdict !== "Excluded");
  if (safe > possible) throw Error("Inconsistent common controller limits.");
  const excluded = possible < ticks ? models.flatMap(({ row, solve }) => {
    const result = solve(at(possible + 1));
    return result.verdict === "Excluded" ? [{ source: row.source, ...proof(result) }] : [];
  }) : null;
  if (excluded && !excluded.length) throw Error("Excluded duty failed replay.");
  return { dial: {
    requested_tick: ticks, step_W_m2: text(step),
    sufficient_through: safe ? { tick: safe, flux_W_m2: text(at(safe)), proofs: covered(at(safe)) } : null,
    unresolved_ticks: safe < possible ? [safe + 1, possible] : null,
    excluded_from: excluded && { tick: possible + 1, flux_W_m2: text(at(possible + 1)), failures: excluded },
    necessary_decrease_ticks: ticks - possible,
    sufficient_decrease_ticks: safe ? ticks - safe : null,
    minimum_decrease_ticks: safe && safe === possible ? ticks - safe : null,
  } };
}

export function assessReheat(doc: ReheatInput) {
  const common = {
    area_m2: fraction(doc.area_m2), depth_mm: fraction(doc.depth_mm), cp_J_kgK: fraction(doc.cp_J_kgK),
    k_W_mK: fraction(doc.k_W_mK), resistance_m2K_W: fraction(doc.resistance_m2K_W),
    duration_s: fraction(doc.duration_s),
  };
  const q = fraction(doc.flux_W_m2), step = doc.step_W_m2 === null ? null : fraction(doc.step_W_m2);
  const ceiling = fraction(doc.ceiling_K);
  const chart = doc.chart.map(([t, f]) => ({ t: fraction(t), f: fraction(f) }));
  if ([q, step ?? q, common.area_m2, common.depth_mm, common.k_W_mK, common.cp_J_kgK,
       common.duration_s].some(x => x[0] <= 0n) || !doc.stages.length)
    throw Error("Expected a positive duty and at least one bath endpoint.");
  const stages = doc.stages.map(({ label, elapsed_s, articles }) => {
    if (!articles.length) throw Error("Expected at least one article at each bath endpoint.");
    const models = articles.map(row => {
      const start = fraction(row.initial_K);
      if (start[0] <= 0n || cmp(start, ceiling) >= 0n || !Number.isSafeInteger(row.count) ||
          row.count < 1 || row.count > 0xffff_ffff)
        throw Error("Invalid article count or initial temperature.");
      const source_rise_K = minus(ceiling, start);
      const melt = chart.map(({ t, f }) => ({ rise: minus(t, start), low: f, high: f }));
      const mass = { lo: row.mass_g, hi: row.mass_g, unit: "g" };
      const latent = { lo: row.available_J[0], hi: row.available_J[1], unit: "J/article" };
      const solve = (flux_W_m2: Fraction, targets = false) =>
        bounds({ ...common, source_rise_K, melt, flux_W_m2 }, mass, latent, "linear-reheat", targets);
      return { row, solve, point: solve(q, doc.scan_targets === true) };
    });
    const counts = { Excluded: 0, Indeterminate: 0, Sufficient: 0 };
    const observations = models.map(({ row, point }) => {
      counts[point.verdict as keyof typeof counts] += row.count;
      return { ...row, ...proof(point) };
    });
    const cover_all = counts.Excluded ? "Excluded" : counts.Indeterminate ? "Indeterminate" : "Sufficient";
    return { label, elapsed_s, cover_all, counts, observations, ...controller(q, step, models) };
  });
  // A later bath can be warmer. Never infer a crossing time or assume monotonic improvement.
  const first = (test: (s: typeof stages[number]) => boolean) => {
    const row = stages.find(test);
    return row ? { label: row.label, elapsed_s: row.elapsed_s } : null;
  };
  const first_not_excluded = first(s => s.cover_all !== "Excluded");
  const first_sufficient = first(s => s.cover_all === "Sufficient");
  return { first_not_excluded, first_sufficient,
    earliest_established: first_sufficient && first_sufficient.label === first_not_excluded?.label ? first_sufficient : null,
    stages };
}

if (import.meta.main) {
  const result = assessReheat(JSON.parse(await Bun.stdin.text()));
  console.log(JSON.stringify(result));
}
