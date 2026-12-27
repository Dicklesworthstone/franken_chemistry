import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { assessReheat, type ReheatInput } from "./reheat-duty";
import { bounds } from "./heat-duty";
import { exactOf } from "./figures/shared";

type Article = ReheatInput["stages"][number]["articles"][number];

function article(changes: Partial<Article> = {}): Article {
  return { source: "light", origin: "illustrative", count: 1, mass_g: "50", initial_K: "295",
    recovered_fraction: "1/2", available_J: ["260", "290"], ...changes };
}

function duty(flux: string, rows = [article()]): ReheatInput {
  return { area_m2: "1/10", depth_mm: "10", cp_J_kgK: "1500", k_W_mK: "1/25",
    resistance_m2K_W: "1/200", ceiling_K: "340", duration_s: "1200", flux_W_m2: flux, step_W_m2: "1",
    chart: [["330", "0"], ["335", "1"]], stages: [{ label: "rest", elapsed_s: "120", articles: rows }] };
}

function value(s: string) {
  const [a, b] = exactOf(s);
  return Number(a) / Number(b);
}

test("a late bath can warm the body again, and an unresolved earlier rest precludes a minimum", () => {
  const task = duty("28");
  const heavy = article({ source: "heavy", count: 4_294_967_295, mass_g: "75", available_J: ["400", "450"] });
  task.stages = [
    { label: "warm", elapsed_s: "60", articles: [article({ initial_K: "1476/5", available_J: ["93", "105"] }), heavy] },
    { label: "cooled", elapsed_s: "120", articles: [article(), heavy] },
    { label: "warmed", elapsed_s: "180", articles: [article({ initial_K: "329" }), heavy] },
  ];
  // A smaller duty is already established at the earlier reported rest,
  // even though the first-arrival lower bound alone is too small.
  const less = assessReheat({ ...task, flux_W_m2: "27" });
  expect(less.earliest_established?.elapsed_s).toBe("60");
  expect(less.stages[0]!.observations[0]!.sufficient_by).toBe("earlier absorption");
  const answer = assessReheat(task);
  expect(answer.stages.map(s => s.cover_all)).toEqual(["Excluded", "Sufficient", "Excluded"]);
  expect(answer.first_not_excluded?.elapsed_s).toBe("120");
  expect(answer.first_sufficient?.elapsed_s).toBe("120");
  expect(answer.earliest_established?.elapsed_s).toBe("120");
  const early = answer.stages[0]!.observations[0]!;
  expect(early.limits).toEqual(["diffusion"]);
  expect(value(early.positive_drive!.capacity_time_upper_s)).toBeGreaterThan(1200);
  expect(value(early.positive_drive!.late_diffusion!.duration_upper_s)).toBeLessThan(1200);
  expect(answer.stages[2]!.counts).toEqual({ Excluded: 1, Indeterminate: 0, Sufficient: 4_294_967_295 });
  expect(answer.stages[2]!.dial?.excluded_from?.failures.map(r => r.source)).toContain("light");
  expect(answer.stages[1]!.observations.map(r => r.sufficient_by)).toEqual(["earlier absorption", "sensible"]);
  for (const r of [less.stages[0]!.observations[0]!, answer.stages[1]!.observations[0]!]) {
    expect(value(r.at_ceiling!.total_lower_J_m2)).toBeLessThan(value(r.required_J_m2));
    expect(value(r.sensible_only_rise_upper_K)).toBeGreaterThan(340 - value(r.initial_K));
    expect(r.earlier!.lag_s).toBe("250/3");
    expect(r.earlier!.by_s).toBe("3350/3");
    expect(r.earlier!.kernel_lower).toBe("19/20");
    expect(value(r.earlier!.latent_lower_if_mean_at_least_J_m2))
      .toBeGreaterThan(value(r.earlier!.required_early_absorption_J_m2));
  }
  expect(answer.stages[0]!.dial?.unresolved_ticks).toBeNull();
  expect(answer.stages[0]!.dial?.minimum_decrease_ticks).toBe(1);
  expect(answer.stages[1]!.dial?.minimum_decrease_ticks).toBe(0);

  // A wider early inventory interval leaves 28 genuinely open.
  task.stages[0]!.articles[0]!.available_J[1] = "145";
  const wider = assessReheat(task);
  expect(wider.stages.map(s => s.cover_all)).toEqual(["Indeterminate", "Sufficient", "Excluded"]);
  expect(wider.first_not_excluded?.elapsed_s).toBe("60");
  expect(wider.first_sufficient?.elapsed_s).toBe("120");
  expect(wider.earliest_established).toBeNull();
  expect(wider.stages[0]!.dial?.unresolved_ticks).toEqual([28, 28]);
  expect(wider.stages[0]!.dial?.minimum_decrease_ticks).toBeNull();
});

test("the shared controller handles equality, strict storage exclusion and a trillion settings", () => {
  const task = duty("8", [article({ initial_K: "300", mass_g: "1000", recovered_fraction: "0", available_J: ["0", "0"] })]);
  Object.assign(task, { area_m2: "1", cp_J_kgK: "1000", duration_s: "1000", resistance_m2K_W: "0",
    depth_mm: "6", k_W_mK: "1", ceiling_K: "76503/250" });
  // The comparison solution at 6 W/m² reaches exactly 306.012 K. Seven fails even storage.
  const result = () => assessReheat(task).stages[0]!;
  expect(result().dial?.sufficient_through?.tick).toBe(6);
  expect(result().dial?.excluded_from?.tick).toBe(7);
  expect(result().dial?.minimum_decrease_ticks).toBe(2);
  task.ceiling_K = "306";
  const atStorage = result().dial?.excluded_from?.failures[0]!;
  expect(atStorage.limits).toEqual(["diffusion"]);
  expect(atStorage.positive_drive!.capacity_time_upper_s).toBe("1000");
  // Now the diffusion time bound is exactly 1000 s. No strict exclusion.
  task.ceiling_K = "306009/1000";
  expect(result().dial?.unresolved_ticks).toEqual([6, 6]);
  expect(result().dial?.necessary_decrease_ticks).toBe(2);
  expect(result().dial?.sufficient_decrease_ticks).toBe(3);
  task.step_W_m2 = "1/125000000000";
  const fine = result().dial!;
  expect(fine.requested_tick).toBe(1e12);
  expect(fine.sufficient_through?.tick).toBe(Number(750_000_000_000n * 6009n / 6012n));
  expect(fine.excluded_from?.tick).toBe(750_000_000_001);
  task.step_W_m2 = "8";
  expect(result().dial?.sufficient_through).toBeNull();
  expect(result().dial?.sufficient_decrease_ticks).toBeNull();
  task.ceiling_K = "306";
  task.resistance_m2K_W = "3/4";
  expect(result().observations[0]!.limits).toEqual(["contact"]);
  expect(result().observations[0]!.positive_drive).toBeNull();
});

test("a continuous setting comes with a proof on every article, including the article that was already covered", () => {
  const task = duty("32", [article(), article({ mass_g: "75", source: "heavy" })]);
  task.step_W_m2 = null;
  const r = assessReheat(task).stages[0]!;
  expect(r.observations.map(o => o.verdict)).toEqual(["Excluded", "Sufficient"]);
  expect(r.lower_duty?.proofs.map(p => p.verdict)).toEqual(["Sufficient", "Sufficient"]);
  task.flux_W_m2 = r.lower_duty!.flux_W_m2;
  expect(assessReheat(task).stages[0]!.lower_duty).toBeNull();
});

test("chart points alone do not entitle the original window model to interpolate", () => {
  const x = article();
  const m = { unit: "g", lo: x.mass_g, hi: x.mass_g };
  const heat = { unit: "J/article", lo: x.available_J[0], hi: x.available_J[1] };
  const cfg = {
    area_m2: exactOf("1/10"), depth_mm: exactOf("10"), cp_J_kgK: exactOf("1500"), k_W_mK: exactOf("1/25"),
    resistance_m2K_W: exactOf("1/200"), source_rise_K: exactOf("45"), flux_W_m2: exactOf("27"),
    duration_s: exactOf("1200"), melt: [["35", "0"], ["40", "1"]].map(([rise, f]) =>
      ({ rise: exactOf(rise!), low: exactOf(f!), high: exactOf(f!) })),
  };
  const window = bounds(cfg, m, heat);
  const continuous = bounds(cfg, m, heat, "linear-reheat");
  expect(() => bounds(cfg, m, heat, "window", true)).toThrow();
  expect(() => bounds(cfg, { ...m, hi: "51" }, heat, "linear-reheat", true)).toThrow();
  const usage = assessReheat(duty("27")).stages[0]!.observations[0]!;
  expect(usage.verdict).toBe(continuous.verdict);
  expect(usage.at_ceiling?.total_lower_J_m2).toBe(continuous.melt_window?.at_ceiling?.total_at_ceiling_lower_J_m2);
  expect(value(usage.at_ceiling!.latent_lower_J_m2)).toBeGreaterThan(
    value(window.melt_window!.at_ceiling!.latent_at_ceiling_lower_J_m2));
  cfg.melt[1]!.low = exactOf("3/4");
  expect(() => bounds(cfg, m, heat, "linear-reheat")).toThrow();
  expect(() => bounds(cfg, m, heat)).not.toThrow();
});

// Independent integral. Split the pad at each temperature knot and integrate
// the enthalpy itself by trapezoids. Each resulting piece is exactly linear.
function compare(row: Article, q: number, test: ReheatInput) {
  const T0 = value(row.initial_K), H = value(test.ceiling_K) - T0;
  const area = value(test.area_m2), C = value(row.mass_g) / 1000 * value(test.cp_J_kgK) / area;
  const R = value(test.resistance_m2K_W), k = value(test.k_W_mK), L = value(test.depth_mm) / 1000;
  const h = H - q * R, dt = value(test.duration_s), gradient = q * L / k;
  if (h <= 0) return { verdict: "Excluded" };
  const knots = test.chart.map(([t, f]) => ({ t: value(t) - T0, f: value(f) }));
  const fraction = (rise: number) => {
    if (rise <= knots[0]!.t) return 0;
    for (let i = 1; i < knots.length; i++) {
      const a = knots[i - 1]!, b = knots[i]!;
      if (rise <= b.t) return a.f + (b.f - a.f) * (rise - a.t) / (b.t - a.t);
    }
    return 1;
  };
  const x = [0, ...[0, ...knots.map(p => p.t)].map(t => (h - t) / gradient)
    .filter(x => x > 0 && x < 1).sort((a, b) => a - b), 1];
  const energy = (i: number) => {
    const rise = Math.max(0, h - gradient * x[i]!);
    return C * rise + value(row.available_J[0]) / area * fraction(rise);
  };
  let lower = 0;
  for (let i = 1; i < x.length; i++)
    lower += (energy(i) + energy(i - 1)) * (x[i]! - x[i - 1]!) / 2;
  const cap = C * h + value(row.available_J[1]) / area * fraction(h);
  const M = C + value(row.available_J[1]) / area * Math.max(0, ...knots.slice(1).flatMap((b, i) =>
    knots[i]!.t < h ? [(b.f - knots[i]!.f) / (b.t - knots[i]!.t)] : []));
  const elapsed = M * L / (6 * k);
  const floor = q * (elapsed / M + L / (4 * k));
  // Work back from the warmest possible earlier average.
  const previous = (C * (h - floor) + cap - C * h) / q;
  const upper = Math.min(cap / q, 2 * k * h * cap / (L * q * q), elapsed + Math.max(0, previous));
  const sensible = Math.min(...Array.from({ length: 40 }, (_, i) =>
    q * (R + (i + 1) * dt / C + L / (3 * k * (i + 1)))));
  // Separate solution for the earlier-absorption bound. At the earlier
  // energy, solve for the highest possible mean by bisection. Integrate
  // each affine extension below its onset and flat portion above its end
  // by trapezoids on the maximum-slope profile, then clip its integral.
  const lag = 4 * L * C / (9 * k);
  const early = q * (dt - lag);
  function cost(mean: number) {
    const top = mean + gradient / 2, bottom = mean - gradient / 2;
    let melt = 0;
    for (let i = 1; i < knots.length; i++) {
      const a = knots[i - 1]!, b = knots[i]!;
      const cut = Math.max(bottom, Math.min(top, b.t));
      const line = (r: number) => (r - a.t) / (b.t - a.t);
      const area = top - cut + (cut - bottom) * (line(cut) + line(bottom)) / 2;
      melt += (b.f - a.f) * Math.max(0, area / gradient);
    }
    return C * mean + value(row.available_J[0]) * melt / area;
  }
  let lo = 0, hi = early / C;
  if (early > 0) {
    for (let i = 0; i < 60; i++) {
      const mid = (lo + hi) / 2;
      if (cost(mid) > early) hi = mid;
      else lo = mid;
    }
  }
  const prior = q * dt / C + gradient / 3 - 0.95 * (early / C - hi);
  const verdict = dt > upper + 1e-8 ? "Excluded" :
    sensible <= H + 1e-10 || q * dt <= lower + 1e-8 || (early > 0 && prior <= h + 1e-10) ?
      "Sufficient" : "Indeterminate";
  return { lower, upper, verdict };
}

test("multi-segment melting, flat segments and all dial cutoffs match direct per-article enumeration", () => {
  let partial = 0;
  for (const duration of ["8", "75", "800", "1200"]) {
    for (const k of ["1/25", "1/5", "1/250"]) {
      const rows = [
        article({ source: "hot", initial_K: "299", mass_g: "65", available_J: ["50", "180"] }),
        article({ source: "cold", initial_K: "288", mass_g: "44", count: 3 }),
      ];
      const doc = duty("60", rows);
      Object.assign(doc, { duration_s: duration, k_W_mK: k, ceiling_K: "311", resistance_m2K_W: "1/10",
        chart: [["300", "0"], ["303", "1/4"], ["305", "1/4"], ["309", "3/4"], ["312", "1"]] });
      const dial = assessReheat(doc).stages[0]!.dial!;
      let safe = 0, possible = 0;
      for (let tick = 1; tick <= 60; tick++) {
        const individual = rows.map(r => compare(r, tick, doc));
        const full = assessReheat({ ...doc, flux_W_m2: String(tick), step_W_m2: null }).stages[0]!;
        for (const [i, expected] of individual.entries()) {
          const proof = full.observations[i]!;
          expect(proof.verdict).toBe(expected.verdict);
          if (expected.lower !== undefined) {
            expect(value(proof.at_ceiling!.total_lower_J_m2)).toBeCloseTo(expected.lower, 7);
            expect(value(proof.duration_upper_s)).toBeCloseTo(expected.upper!, 7);
            if (value(proof.at_ceiling!.latent_lower_J_m2) > 0) partial++;
          }
        }
        if (individual.every(x => x.verdict === "Sufficient")) safe = tick;
        if (individual.every(x => x.verdict !== "Excluded")) possible = tick;
      }
      expect(dial.sufficient_through?.tick ?? 0).toBe(safe);
      expect(dial.excluded_from?.tick ?? 61).toBe(possible + 1);
      expect(dial.unresolved_ticks).toEqual(safe === possible ? null : [safe + 1, possible]);
    }
  }
  expect(partial).toBeGreaterThan(100);
});

test("inverting the heat tests preserves strict, closed and unreachable boundaries", () => {
  const row = article();
  let exclusions = 0, proven = 0, late = 0, early = 0, neither = 0;
  for (const duration_s of ["1", "75", "1200", "12000"]) {
    for (const q of ["1/100000", "10", "27", "28", "29", "30", "45", "72", "9000", "9001"]) {
      for (const chart of [
        [["330", "0"], ["335", "1"]],
        [["300", "0"], ["301", "1/4"], ["304", "1/4"], ["308", "1"]],
        [["317", "0"], ["31700001/100000", "1/2"], ["344", "1"]],
        [["341", "0"], ["342", "1"]],
      ] as ReheatInput["chart"][]) {
        const doc = { ...duty(q), step_W_m2: null, duration_s, chart };
        const res = assessReheat({ ...doc, scan_targets: true }).stages[0]!.observations[0]!;
        const { heat_targets, ...original } = res;
        expect(original).toEqual(assessReheat(doc).stages[0]!.observations[0]!);
        const { necessary_J: n, sufficient_J: s } = heat_targets!;
        const at = (energy: string) => {
          const input = { ...row, available_J: [energy, energy] as [string, string] };
          return assessReheat({ ...doc, stages: [{ ...doc.stages[0]!, articles: [input] }] })
            .stages[0]!.observations[0]!;
        };
        const justBelow = (v: string) => {
          const [a, b] = exactOf(v);
          const scale = 10n ** 28n;
          return at(`${a * (scale-1n)}/${b * scale}`);
        };
        if (n === null) {
          expect(s).toBeNull();
          expect(at("100000000000000000").verdict).toBe("Excluded");
          neither++;
        } else {
          expect(at(n).verdict).not.toBe("Excluded");
          if (n !== "0") {
            const below = justBelow(n);
            expect(below.verdict).toBe("Excluded");
            if (below.limits.length === 1 && below.limits[0] === "diffusion") late++;
            exclusions++;
          }
        }
        if (s === null) expect(at("100000000000000000").verdict).not.toBe("Sufficient");
        else {
          const tie = at(s);
          expect(tie.verdict).toBe("Sufficient");
          if (tie.sufficient_by === "earlier absorption") early++;
          if (s !== "0") {
            expect(justBelow(s).verdict).not.toBe("Sufficient");
            proven++;
          }
        }
      }
    }
  }
  for (const n of [exclusions, proven, late, early, neither]) expect(n).toBeGreaterThan(0);
});

test("a malformed prepared request cannot produce an empty or vacuous success", () => {
  const doc = duty("1");
  expect(() => assessReheat({ ...doc, stages: [] })).toThrow();
  expect(() => assessReheat(duty("1", []))).toThrow();
  expect(() => assessReheat(duty("1", [article({ count: 0 })]))).toThrow();
  expect(() => assessReheat(duty("0"))).toThrow();
  expect(() => assessReheat(duty("1/2"))).toThrow();
  expect(() => assessReheat(duty("1", [article({ initial_K: "340" })]))).toThrow();
  expect(() => assessReheat({ ...doc, chart: [["330", "0"], ["330", "1"]] })).toThrow();
  expect(() => assessReheat({ ...doc, chart: [["330", "0"], ["3301/10", "1/2"]] })).toThrow();
});

test("the published overnight command can exclude one rest and establish the next", () => {
  const root = resolve(import.meta.dir, "../..");
  const dir = "docs/delivery/BD-554";
  const golden = readFileSync(resolve(root, "annex/fchem-cli/tests/golden/meso-foam-coupled-recharge.example.json"), "utf8");
  const payload = JSON.parse(golden.split("\n")[1]!).payload;
  const run = (code: number, report: unknown, ...options: string[]) => {
    const res = Bun.spawnSync(["python3", "-IB", "-Werror", dir + "/exposure.py", "duty", "-",
      dir + "/counted/overnight-use.json", "22", "--flux-step", "1", ...options],
    { cwd: root, stdin: Buffer.from(JSON.stringify(report)) });
    expect(res.exitCode, res.stderr.toString() || res.stdout.toString().slice(0, 300)).toBe(code);
    const out = JSON.parse(res.stdout.toString());
    expect(out.admitted).toBe(false);
    expect(out.grants).toEqual([]);
    return out;
  };
  const answer = run(0, payload);
  expect(answer.colour).toBe("Estimated");
  expect(answer.product_verdict).toBe("Indeterminate");
  expect(answer.earliest_established).toEqual({ label: "rest of the night", elapsed_s: "28800" });
  const [first, night] = answer.stages;
  expect(first.cover_all).toBe("Excluded");
  expect(first.observations[0].limits).toEqual(["storage"]);
  expect(first.dial.sufficient_through.tick).toBe(19);
  expect(first.dial.unresolved_ticks).toEqual([20, 21]);
  expect(night.cover_all).toBe("Sufficient");
  expect(night.observations[0].sufficient_by).toBe("first reaching the face ceiling");
  const scan = run(0, payload, "--scan-targets");
  expect(answer.scan).toBeUndefined();
  expect(scan.scan.retained).toEqual(["190", "210"]);
  expect(scan.stages[0].scan_targets.excluded.at_hundredths).toEqual(["190.00", "210.00"]);
  expect(scan.stages[1].scan_targets.sufficient.at_hundredths).toEqual(["190.00", "210.00"]);
  expect(scan.stages[1].dial).toEqual(night.dial);
  expect(scan.report_sha256).toBe(answer.report_sha256);
  payload.coupled.stages[0].boundary_heat_into_specimen_j += 1;
  const invalid = run(2, payload);
  expect(invalid.refusal).toBe("FCHEM-RUNG-OUT-OF-DOMAIN");
  expect(invalid.stages).toBeUndefined();
}, 60000);

test("inaccessible melting slopes above the face ceiling do not mask late diffusion exclusions or thresholds", () => {
  // 1. Unreachable onset (F(head) = 0): an arbitrarily steep unreachable melting curve matches zero latent heat.
  const base = duty("27");
  const unreachableMild: ReheatInput["chart"] = [["341", "0"], ["342", "1"]];
  const unreachableSteep: ReheatInput["chart"] = [["341", "0"], ["341000001/1000000", "1"]];
  const zeroLatent = assessReheat({
    ...duty("27", [article({ available_J: ["0", "0"] })]),
    chart: unreachableMild, step_W_m2: null, scan_targets: true,
  }).stages[0]!.observations[0]!;
  for (const [flux, capTime, diffTime] of [
    ["27", "4985/4", "9595/8"],
    ["28", "33645/28", "64665/56"],
  ] as const) {
    const mild = assessReheat({ ...base, flux_W_m2: flux, chart: unreachableMild, step_W_m2: null, scan_targets: true })
      .stages[0]!.observations[0]!;
    const steep = assessReheat({ ...base, flux_W_m2: flux, chart: unreachableSteep, step_W_m2: null, scan_targets: true })
      .stages[0]!.observations[0]!;
    expect(steep).toEqual(mild);
    expect(mild.verdict).toBe("Excluded");
    expect(mild.limits).toEqual(["diffusion"]);
    expect(mild.positive_drive!.capacity_time_upper_s).toBe(capTime);
    expect(mild.positive_drive!.late_diffusion!.duration_upper_s).toBe(diffTime);
    expect(mild.heat_targets).toEqual({ necessary_J: null, sufficient_J: null });
    const huge = assessReheat({
      ...duty(flux, [article({ available_J: ["100000000000000000", "100000000000000000"] })]),
      chart: unreachableSteep, step_W_m2: null,
    }).stages[0]!.observations[0]!;
    expect(huge.verdict).toBe("Excluded");
    expect(huge.limits).toEqual(["diffusion"]);
  }
  const at27 = assessReheat({ ...base, flux_W_m2: "27", chart: unreachableSteep, step_W_m2: null, scan_targets: true })
    .stages[0]!.observations[0]!;
  expect(at27.positive_drive).toEqual(zeroLatent.positive_drive);
  expect(at27.heat_targets).toEqual(zeroLatent.heat_targets);

  // 2. Partially accessible segment [300, 304] with an arbitrarily steep vs gentle tail starting at 304 K.
  const pad = (ceiling_K: string, chart: ReheatInput["chart"], flux_W_m2 = "20"): ReheatInput => ({
    area_m2: "3/20", depth_mm: "10", cp_J_kgK: "1500", k_W_mK: "1/25", resistance_m2K_W: "1/50",
    ceiling_K, duration_s: "1200", flux_W_m2, step_W_m2: null, chart, scan_targets: true,
    stages: [{ label: "rest", elapsed_s: "120", articles: [
      article({ mass_g: "150", initial_K: "290", available_J: ["3000", "3000"] }),
    ] }],
  });
  const steepTail: ReheatInput["chart"] = [["300", "0"], ["304", "1/5"], ["3040001/10000", "1"]];
  const gentleTail: ReheatInput["chart"] = [["300", "0"], ["304", "1/5"], ["320", "1"]];
  const checkInverse = (doc: ReheatInput, expectedNecessary: string | null) => {
    const obs = assessReheat(doc).stages[0]!.observations[0]!;
    expect(obs.heat_targets!.necessary_J).toBe(expectedNecessary);
    const evalAt = (energy: string) => assessReheat({
      ...doc, scan_targets: false,
      stages: [{ ...doc.stages[0]!, articles: [
        { ...doc.stages[0]!.articles[0]!, available_J: [energy, energy] as [string, string] },
      ] }],
    }).stages[0]!.observations[0]!;
    if (expectedNecessary === null) {
      expect(evalAt("100000000000000000").verdict).toBe("Excluded");
    } else {
      expect(evalAt(expectedNecessary).verdict).not.toBe("Excluded");
      const [n, d] = exactOf(expectedNecessary);
      const scale = 10n ** 28n;
      const below = evalAt(`${n * (scale - 1n)}/${d * scale}`);
      expect(below.verdict).toBe("Excluded");
      expect(below.limits).toContain("diffusion");
    }
    return obs;
  };

  // (a) Strictly inside the partially accessible segment (T_face = 303.7 K, head = 137/10 K).
  const partialSteep = checkInverse(pad("3041/10", steepTail), "239625/68");
  const partialGentle = assessReheat(pad("3041/10", gentleTail)).stages[0]!.observations[0]!;
  expect(partialSteep).toEqual(partialGentle);
  expect(partialSteep.verdict).toBe("Excluded");
  expect(partialSteep.limits).toEqual(["diffusion"]);
  expect(partialSteep.positive_drive!.capacity_time_upper_s).toBe("2425/2");
  expect(partialSteep.positive_drive!.late_diffusion).toEqual({
    capacity_upper_J_m2K: "2500", lag_s: "625/6", duration_upper_s: "13925/12",
  });

  // (b) Exact equality at the knot 304 K (T_face = 304.4 - 20/50 = 304 K, zero-width overlap ignored).
  const knotSteep = checkInverse(pad("1522/5", steepTail), "87750/29");
  const knotGentle = assessReheat(pad("1522/5", gentleTail)).stages[0]!.observations[0]!;
  expect(knotSteep).toEqual(knotGentle);
  expect(knotSteep.verdict).toBe("Excluded");
  expect(knotSteep.limits).toEqual(["diffusion"]);
  expect(knotSteep.positive_drive!.capacity_time_upper_s).toBe("1250");
  expect(knotSteep.positive_drive!.late_diffusion).toEqual({
    capacity_upper_J_m2K: "2500", lag_s: "625/6", duration_upper_s: "14375/12",
  });

  // (c) Tiny positive-width overlap past 304 K (T_face = 304 + 10^-7 K): crossing segment keeps its full slope unchanged.
  const overlap = assessReheat(pad("3044000001/10000000", steepTail)).stages[0]!.observations[0]!;
  expect(overlap.verdict).toBe("Indeterminate");
  expect(overlap.limits).toEqual([]);
  expect(overlap.positive_drive!.late_diffusion).toBeUndefined();
  expect(overlap.positive_drive!.capacity_time_upper_s).toBe("500320003/400000");
  const overlapNec = overlap.heat_targets!.necessary_J!;
  expect(overlapNec).toBe("179999991/80320");
  expect(value(overlapNec)).toBeLessThan(3000);
  const [on, od] = exactOf(overlapNec);
  const evalOverlap = (energy: string) => assessReheat({
    ...pad("3044000001/10000000", steepTail), scan_targets: false,
    stages: [{ label: "rest", elapsed_s: "120", articles: [
      article({ mass_g: "150", initial_K: "290", available_J: [energy, energy] }),
    ] }],
  }).stages[0]!.observations[0]!;
  expect(evalOverlap(overlapNec).verdict).not.toBe("Excluded");
  expect(evalOverlap(`${on * (10n ** 28n - 1n)}/${od * 10n ** 28n}`).verdict).toBe("Excluded");

  // (d) Flat reachable initial segment with steep unreachable tail behaves as zero reachable slope.
  const flatInitial: ReheatInput["chart"] = [["300", "0"], ["304", "0"], ["3040001/10000", "1"]];
  const flatObs = checkInverse(pad("3041/10", flatInitial), null);
  expect(flatObs.verdict).toBe("Excluded");
  expect(flatObs.limits).toEqual(["storage", "diffusion"]);
  expect(flatObs.positive_drive!.late_diffusion).toEqual({
    capacity_upper_J_m2K: "1500", lag_s: "125/2", duration_upper_s: "3735/4",
  });
});

test("controller dial cutoffs stay monotone and match enumeration across interior and onset knot crossings", () => {
  // Case 1: Interior knot crossing at q = 20 (T_face = 305 - 20/20 = 304 K), where the steep [304, 304.0001]
  // segment drops out and late_diffusion activates.
  const steepTail: ReheatInput["chart"] = [["300", "0"], ["304", "1/5"], ["3040001/10000", "1"]];
  const interior: ReheatInput = {
    area_m2: "3/20", depth_mm: "10", cp_J_kgK: "1500", k_W_mK: "1/25", resistance_m2K_W: "1/20",
    ceiling_K: "305", duration_s: "1200", flux_W_m2: "25", step_W_m2: "1", chart: steepTail,
    stages: [{ label: "rest", elapsed_s: "120", articles: [
      article({ mass_g: "150", initial_K: "290", available_J: ["3000", "3000"] }),
    ] }],
  };
  const interiorDial = assessReheat(interior).stages[0]!.dial!;
  let safe = 0, possible = 0, prevUpper = Infinity;
  for (let tick = 1; tick <= 25; tick++) {
    const obs = assessReheat({ ...interior, flux_W_m2: String(tick), step_W_m2: null }).stages[0]!.observations[0]!;
    const expected = compare(interior.stages[0]!.articles[0]!, tick, interior);
    expect(obs.verdict).toBe(expected.verdict);
    expect(value(obs.duration_upper_s)).toBeCloseTo(expected.upper!, 6);
    expect(value(obs.duration_upper_s)).toBeLessThanOrEqual(prevUpper);
    prevUpper = value(obs.duration_upper_s);
    if (obs.verdict === "Sufficient") safe = tick;
    if (obs.verdict !== "Excluded") possible = tick;
  }
  expect(safe).toBe(17);
  expect(possible).toBe(19);
  expect(interiorDial.sufficient_through?.tick).toBe(17);
  expect(interiorDial.unresolved_ticks).toEqual([18, 19]);
  expect(interiorDial.excluded_from?.tick).toBe(20);
  expect(interiorDial.excluded_from?.failures[0]!.limits).toEqual(["diffusion"]);
  expect(interiorDial.necessary_decrease_ticks).toBe(6);
  expect(interiorDial.sufficient_decrease_ticks).toBe(8);
  expect(interiorDial.minimum_decrease_ticks).toBeNull();

  // Case 2: Onset crossing at q = 20 (T_face = 340 - 20/200 = 339.9 K), dropping reachable slope to zero.
  const onsetDoc: ReheatInput = {
    ...duty("30"),
    chart: [["3399/10", "0"], ["3399001/10000", "1"]],
  };
  const onsetDial = assessReheat(onsetDoc).stages[0]!.dial!;
  let onsetSafe = 0, onsetPossible = 0, prevOnsetUpper = Infinity;
  for (let tick = 1; tick <= 30; tick++) {
    const obs = assessReheat({ ...onsetDoc, flux_W_m2: String(tick), step_W_m2: null }).stages[0]!.observations[0]!;
    expect(value(obs.duration_upper_s)).toBeLessThanOrEqual(prevOnsetUpper);
    prevOnsetUpper = value(obs.duration_upper_s);
    if (obs.verdict === "Sufficient") onsetSafe = tick;
    if (obs.verdict !== "Excluded") onsetPossible = tick;
  }
  expect(onsetSafe).toBe(26);
  expect(onsetPossible).toBe(26);
  expect(onsetDial.sufficient_through?.tick).toBe(26);
  expect(onsetDial.excluded_from?.tick).toBe(27);
  expect(onsetDial.excluded_from?.failures[0]!.limits).toEqual(["diffusion"]);
  expect(onsetDial.unresolved_ticks).toBeNull();
  expect(onsetDial.minimum_decrease_ticks).toBe(4);
});

test("exposure.py duty paired controls and scan targets exclude unreachable steep tails while keeping overlaps", () => {
  const root = resolve(import.meta.dir, "../..");
  const dir = "docs/delivery/BD-554";
  const golden = readFileSync(resolve(root, "annex/fchem-cli/tests/golden/meso-foam-coupled-recharge.example.json"), "utf8");
  const payload = JSON.parse(golden.split("\n")[1]!).payload;
  const template = JSON.parse(readFileSync(resolve(root, dir, "counted/overnight-use.json"), "utf8"));
  const base = process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir();
  mkdirSync(base, { recursive: true });
  const scratch = mkdtempSync(join(base, "fchem-reheat-duty-"));
  const writeHeating = (name: string, changes: Record<string, unknown>) => {
    const path = join(scratch, name);
    writeFileSync(path, JSON.stringify({ ...template, k_W_mK: 0.02, ...changes }));
    return path;
  };
  const steepChart = [[300, 0], [303, 0.1], [303.05, 1]];
  const gentleChart = [[300, 0], [303, 0.1], [339, 1]];
  const steepBelowPath = writeHeating("steep-below.json", { hot_K: 303, melt_fraction: steepChart });
  const gentleBelowPath = writeHeating("gentle-below.json", { hot_K: 303, melt_fraction: gentleChart });
  const steepKnotPath = writeHeating("steep-knot.json", { hot_K: 303.072, melt_fraction: steepChart });
  const steepOverlapPath = writeHeating("steep-overlap.json", { hot_K: 303.1, melt_fraction: steepChart });

  const runDuty = (heatingPath: string, flux: string, step: string) => {
    const res = Bun.spawnSync(["python3", "-IB", "-Werror", dir + "/exposure.py", "duty", "-",
      heatingPath, flux, "--flux-step", step, "--scan-targets"],
    { cwd: root, stdin: Buffer.from(JSON.stringify(payload)) });
    expect(res.exitCode, res.stderr.toString() || res.stdout.toString().slice(0, 300)).toBe(0);
    const out = JSON.parse(res.stdout.toString());
    expect(out.admitted).toBe(false);
    expect(out.grants).toEqual([]);
    expect(out.colour).toBe("Estimated");
    expect(out.product_verdict).toBe("Indeterminate");
    return out;
  };

  // At 9 W/m² (T_face = 302.928 K < 303 K), the steep tail above 303 K is unreachable: first hour is newly
  // excluded by diffusion, establishing rest of the night and matching the gentle-tail positive control identically.
  const steepBelow = runDuty(steepBelowPath, "9", "1");
  const gentleBelow = runDuty(gentleBelowPath, "9", "1");
  expect(steepBelow.earliest_established).toEqual({ label: "rest of the night", elapsed_s: "28800" });
  expect(steepBelow.stages).toEqual(gentleBelow.stages);
  expect(steepBelow.earliest_established).toEqual(gentleBelow.earliest_established);
  expect(steepBelow.scan).toEqual(gentleBelow.scan);
  expect(steepBelow.stages[0].cover_all).toBe("Excluded");
  expect(steepBelow.stages[0].observations[0].limits).toEqual(["diffusion"]);
  expect(value(steepBelow.stages[0].observations[0].positive_drive.capacity_time_upper_s)).toBeGreaterThan(1200);
  expect(value(steepBelow.stages[0].observations[0].positive_drive.late_diffusion.duration_upper_s)).toBeLessThan(1200);
  expect(steepBelow.stages[0].dial.sufficient_through.tick).toBe(8);
  expect(steepBelow.stages[0].dial.excluded_from.tick).toBe(9);
  expect(steepBelow.stages[0].dial.unresolved_ticks).toBeNull();
  expect(steepBelow.stages[0].dial.minimum_decrease_ticks).toBe(1);
  expect(steepBelow.stages[0].scan_targets.excluded.at_hundredths).toEqual(["190.00", "210.00"]);
  expect(steepBelow.stages[0].scan_targets.unresolved).toBeNull();
  expect(steepBelow.stages[0].scan_targets.sufficient).toBeNull();
  expect(steepBelow.stages[1].cover_all).toBe("Sufficient");
  expect(steepBelow.stages[1].scan_targets.sufficient.at_hundredths).toEqual(["190.00", "210.00"]);

  // Exact knot equality at T_face = 303.072 - 9*0.008 = 303.000 K still excludes the zero-width steep tail.
  const steepKnot = runDuty(steepKnotPath, "9", "1");
  expect(steepKnot.earliest_established).toEqual({ label: "rest of the night", elapsed_s: "28800" });
  expect(steepKnot.stages[0].cover_all).toBe("Excluded");
  expect(steepKnot.stages[0].observations[0].limits).toEqual(["diffusion"]);
  expect(steepKnot.stages[0].dial.excluded_from.tick).toBe(9);
  expect(steepKnot.stages[0].scan_targets.excluded.at_hundredths).toEqual(["190.00", "210.00"]);

  // Overlapping control (T_face = 303.1 - 9*0.008 = 303.028 K > 303 K): steep segment overlaps with positive
  // width, keeping its full slope unchanged so late_diffusion is absent and first hour stays Indeterminate.
  const steepOverlap = runDuty(steepOverlapPath, "9", "1");
  expect(steepOverlap.earliest_established).toBeNull();
  expect(steepOverlap.stages[0].cover_all).toBe("Indeterminate");
  expect(steepOverlap.stages[0].observations[0].positive_drive.late_diffusion).toBeUndefined();
  expect(steepOverlap.stages[0].dial.unresolved_ticks).toEqual([9, 9]);
  expect(steepOverlap.stages[0].dial.excluded_from).toBeNull();
  expect(steepOverlap.stages[0].scan_targets.excluded).toBeNull();
  expect(steepOverlap.stages[0].scan_targets.unresolved.at_hundredths).toEqual(["190.00", "210.00"]);

  // Split scan-target partition at 8.8 W/m²: reachable slope excludes [190.00, 193.54] J/g-core and leaves
  // [193.55, 210.00] unresolved, matching the gentle-tail control while the overlapping control excludes none.
  const splitSteep = runDuty(steepBelowPath, "8.8", "0.2");
  const splitGentle = runDuty(gentleBelowPath, "8.8", "0.2");
  const splitOverlap = runDuty(steepOverlapPath, "8.8", "0.2");
  expect(splitSteep.stages).toEqual(splitGentle.stages);
  expect(splitSteep.stages[0].cover_all).toBe("Indeterminate");
  expect(splitSteep.stages[0].scan_targets.excluded.at_hundredths).toEqual(["190.00", "193.54"]);
  expect(splitSteep.stages[0].scan_targets.unresolved.at_hundredths).toEqual(["193.55", "210.00"]);
  expect(splitSteep.stages[0].scan_targets.sufficient).toBeNull();
  expect(splitOverlap.stages[0].scan_targets.excluded).toBeNull();
  expect(splitOverlap.stages[0].scan_targets.unresolved.at_hundredths).toEqual(["190.00", "210.00"]);
}, 90000);

test("reachable melting charts with zero or zero-lower enthalpy fabricate no latent credit and keep finite sensible fallbacks (fc-bd-001-7unao)", () => {
  // Reachable chart [330, 335] K below ceiling 340 K (head = 44.865 K > 40 K, F(head) = 1) with positive recovered_fraction "1/2".
  const runReheat = (available_J: [string, string], step_W_m2: string | null = null, flux = "27") =>
    assessReheat({
      ...duty(flux, [article({ recovered_fraction: "1/2", available_J })]),
      step_W_m2, scan_targets: true,
    }).stages[0]!;

  const positive = runReheat(["260", "290"]);
  const positiveObs = positive.observations[0]!;
  expect(positiveObs.verdict).toBe("Sufficient");
  expect(positiveObs.sufficient_by).toBe("first reaching the face ceiling");
  expect(value(positiveObs.at_ceiling!.latent_lower_J_m2)).toBeGreaterThan(0);
  expect(positive.lower_duty).toBeNull();

  const interval = runReheat(["0", "290"]);
  const intervalObs = interval.observations[0]!;
  expect(intervalObs.verdict).toBe("Indeterminate");
  expect(intervalObs.limits).toEqual([]);
  expect(intervalObs.sufficient_by).toBeNull();
  expect(intervalObs.earlier).toBeUndefined();
  expect(intervalObs.at_ceiling).toMatchObject({
    sensible_lower_J_m2: "62235/2", latent_lower_J_m2: "0", total_lower_J_m2: "62235/2",
    accessible_latent_upper_J_m2: "2900",
  });
  expect(interval.lower_duty?.flux_W_m2).toBe("27000/1013");
  expect(interval.lower_duty?.proofs[0]).toMatchObject({ verdict: "Sufficient", sufficient_by: "sensible" });

  const zero = runReheat(["0", "0"]);
  const zeroObs = zero.observations[0]!;
  expect(zeroObs.verdict).toBe("Excluded");
  expect(zeroObs.limits).toEqual(["diffusion"]);
  expect(zeroObs.sufficient_by).toBeNull();
  expect(zeroObs.earlier).toBeUndefined();
  expect(zeroObs.duration_upper_s).toBe("9595/8");
  expect(zeroObs.positive_drive!.late_diffusion!.capacity_upper_J_m2K).toBe("750");
  expect(zeroObs.at_ceiling).toMatchObject({
    sensible_lower_J_m2: "62235/2", latent_lower_J_m2: "0", total_lower_J_m2: "62235/2",
    accessible_latent_upper_J_m2: "0",
  });
  expect(zero.lower_duty?.flux_W_m2).toBe("27000/1013");
  expect(zero.lower_duty?.proofs[0]).toMatchObject({ verdict: "Sufficient", sufficient_by: "sensible" });

  // Sensible fallback replays cleanly as Sufficient without latent credit; inverted heat targets stay exact across all three.
  for (const range of [["0", "0"], ["0", "290"]] as [string, string][]) {
    const replay = runReheat(range, null, "27000/1013");
    expect(replay.observations[0]).toMatchObject({ verdict: "Sufficient", sufficient_by: "sensible" });
    expect(replay.lower_duty).toBeNull();
  }
  expect(zeroObs.heat_targets).toEqual(intervalObs.heat_targets);
  expect(intervalObs.heat_targets).toEqual(positiveObs.heat_targets);
  expect(zeroObs.heat_targets!.necessary_J).toBe("135/98");
  expect(value(zeroObs.heat_targets!.sufficient_J!)).toBeGreaterThan(value("135/98"));
  expect(value(zeroObs.heat_targets!.sufficient_J!)).toBeLessThanOrEqual(260);

  // Controller dial cutoffs reflect exact sensible sufficiency (26) and diffusion exclusion only for [0, 0] (27).
  expect(runReheat(["260", "290"], "1").dial).toMatchObject({
    sufficient_through: { tick: 27 }, unresolved_ticks: null, excluded_from: null, minimum_decrease_ticks: 0,
  });
  expect(runReheat(["0", "290"], "1").dial).toMatchObject({
    sufficient_through: { tick: 26 }, unresolved_ticks: [27, 27], excluded_from: null, minimum_decrease_ticks: null,
  });
  expect(runReheat(["0", "0"], "1").dial).toMatchObject({
    sufficient_through: { tick: 26 }, unresolved_ticks: null, excluded_from: { tick: 27 }, minimum_decrease_ticks: 1,
  });

  // Window-mode heating duty with a positive melt-window fraction: no zero denominator on [0, 0] or [0, 290], and no opposing_curves.
  const mass = { lo: "50", hi: "50", unit: "g" };
  const baseCfg = {
    area_m2: exactOf("1/10"), depth_mm: exactOf("10"), cp_J_kgK: exactOf("1500"), k_W_mK: exactOf("1/25"),
    resistance_m2K_W: exactOf("1/200"), source_rise_K: exactOf("45"), flux_W_m2: exactOf("29"), duration_s: exactOf("1200"),
  };
  const winCfg = { ...baseCfg, melt: [{ rise: exactOf("35"), low: exactOf("3/10"), high: exactOf("1") }] };
  const winPos = bounds(winCfg, mass, { lo: "1300", hi: "1500", unit: "J/article" });
  expect(winPos).toMatchObject({ verdict: "Sufficient", lower_duty: null,
    melt_window: { sufficient_by: "first reaching the face ceiling" } });
  const winInterval = bounds(winCfg, mass, { lo: "0", hi: "290", unit: "J/article" });
  expect(winInterval).toMatchObject({
    verdict: "Indeterminate", limits: [], opposing_curves: null, lower_duty: { flux_W_m2: "27000/1013" },
    melt_window: { sufficient_by: null, at_ceiling: {
      latent_at_ceiling_lower_J_m2: "0", accessible_latent_upper_J_m2: "2900",
      necessary_fraction_at_face_ceiling: "927/2320", one_sufficient_reading: null,
    } },
  });
  const winZero = bounds(winCfg, mass, { lo: "0", hi: "0", unit: "J/article" });
  expect(winZero).toMatchObject({
    verdict: "Excluded", limits: ["storage"], opposing_curves: null, lower_duty: { flux_W_m2: "27000/1013" },
    melt_window: { sufficient_by: null, at_ceiling: {
      latent_at_ceiling_lower_J_m2: "0", accessible_latent_upper_J_m2: "0",
      necessary_fraction_at_face_ceiling: null, one_sufficient_reading: null,
    } },
  });
  expect(bounds({ ...baseCfg, melt: undefined }, mass, { lo: "0", hi: "290", unit: "J/article" }).opposing_curves).toBeNull();
});
