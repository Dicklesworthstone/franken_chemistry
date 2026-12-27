import { expect, test } from "bun:test";
import { probeReader, type ProbeModel } from "./probe-fit";

function trial(): ProbeModel {
  const grid = () => ({
    gain_J_m2: [-10, 10],
    front_J_m2: [[10, 20], [30, 20]] as [number, number][],
    pairs_K: Array.from({ length: 3 }, () => [[300, 300], [302, 302]] as [number, number][]),
  });
  return {
    archive_sha256: "test", pairs: [[0, 1]], resistance_m2K_W: [.03, .04],
    uniform_face_m2K_W: .005, interface_m2K_W: [0, 0],
    protocol: { specimen: "trial", profile: "trial", pressure_Pa: 50_000, contact_s: 300, rest_s: 300 },
    channels: [
      { use: 1, channel: "probe_center", time_s: 60 }, { use: 2, channel: "probe_center", time_s: 60 },
      { use: 1, channel: "rest_face", time_s: 300 },
    ],
    grids: [grid(), grid()],
  };
}

const pair = (index: number, layered: string, uniform = layered) => ({ index, layered, uniform });
const refusal = "FCHEM-RUNG-OUT-OF-DOMAIN";

test("one exact fraction between knots survives both closed cuts, including when temperatures decrease", () => {
  const model = trial();
  model.grids[1].pairs_K[0]!.reverse();
  const read = probeReader(model);
  const result = read([pair(0, "300.99", "301.01")], " trial ");
  expect(result.readings.source).toBe("trial");
  expect(result.readings.samples).toEqual([{ ...model.channels[0]!, candidate_K: 300.99, uniform_K: 301.01 }]);
  expect([result.colour, result.admitted, result.grants]).toEqual(["Estimated", false, []]);
  for (const { points, between } of [result.free, result.stable]) {
    expect(points.refusal).toBe(refusal);
    expect(between.last_use).toBe("nonpositive");
    expect(between.matches).toEqual([1, 1]);
    expect(between.min).toEqual(between.max!);
    expect(between.min).toMatchObject({ gain_J_m2: "0", fraction: "1/2", resistance_m2K_W: "7/200" });
  }
  const apart = read([pair(0, "300.99", "301.0100000000001")], "trial");
  expect(apart.free.between.refusal).toBe(refusal);
  expect(apart.stable.between.min).toBeUndefined();
  expect(apart.stable.between.last_use).toBeUndefined();
});

test("the fit chooses one history on each grid and keeps both heat predictions at each fit", () => {
  const model = trial();
  model.grids[1].pairs_K[0]!.reverse();
  model.grids[0].gain_J_m2 = [8, -3];
  model.grids[1].gain_J_m2 = [-4, 7];
  model.grids[0].front_J_m2 = [[18, 10], [7, 10]];
  model.grids[1].front_J_m2 = [[6, 10], [17, 10]];
  const together = probeReader(model)([pair(0, "300")], "trial");
  expect(together.stable.points.matches).toEqual([1, 1]);
  expect(together.stable.points.last_use).toBe("ambiguous");
  expect(together.stable.points.min).toMatchObject({ gain_J_m2: "-4", fit_cells: 24, heat_cells: 48, fraction: "0" });
  expect(together.stable.points.max?.gain_J_m2).toBe("8");
  const missing = probeReader(model)([pair(0, "300"), pair(1, "300")], "trial");
  expect(missing.free.between.matches).toEqual([1, 0]);
  expect(missing.free.between.refusal).toBe(refusal);
  expect(missing.free.points.reason).toContain("48");
  const spliced = probeReader(trial())([pair(0, "300"), pair(1, "302")], "trial");
  expect(spliced.free.between.matches).toEqual([0, 0]);
  expect(spliced.free.between.refusal).toBe(refusal);
});

test("each article and channel gets its own bias, held across uses at the exact residual boundary", () => {
  const model = trial();
  for (const g of model.grids) for (const column of g.pairs_K) column[1] = [300, 300];
  const read = probeReader(model);
  const first = pair(0, "300.010", "299.990"), rest = pair(2, "299.990", "300.010");
  const edge = read([first, rest, pair(1, "300.006", "299.994")], "trial");
  expect(edge.stable.between.last_use).toBe("ambiguous");
  expect(edge.stable.points.matches).toEqual([2, 2]);
  for (const next of [pair(1, "300.00599999", "299.994"), pair(1, "300.006", "299.99400001")]) {
    const drift = read([first, next, rest], "trial");
    expect(drift.free.points.last_use).toBe("ambiguous");
    expect(drift.stable.between.refusal).toBe(refusal);
    expect(drift.stable.points.refusal).toBe(refusal);
  }
  expect(read([pair(0, "300.0100001")], "trial").free.between.refusal).toBe(refusal);
});

test("a shared offset also clips the interior of a segment when the slopes disagree", () => {
  const model = trial();
  for (const g of model.grids) g.pairs_K[1]!.reverse();
  const answer = probeReader(model)([pair(0, "301"), pair(1, "301")], "trial");
  expect(answer.free.between.min?.fraction).toBe("99/200");
  expect(answer.stable.between.min?.fraction).toBe("499/1000");
  expect(answer.stable.between.max?.fraction).toBe("501/1000");
  expect(answer.stable.between.outward_J_m2).toEqual(["-0.02", "0.02"]);
});

test("a knot shared by two adjacent intervals counts once and tiny signed gains keep their sign", () => {
  const model = trial();
  model.resistance_m2K_W.push(.05);
  model.interface_m2K_W.push(0);
  model.pairs.push([1, 2]);
  for (const g of model.grids) {
    g.gain_J_m2 = [1, 1e-8, 1];
    g.front_J_m2 = [[1, 0], [1e-8, 0], [1, 0]];
    for (const c of g.pairs_K) c.push([304, 304]);
  }
  const answer = probeReader(model)([pair(1, "302")], "trial");
  expect(answer.stable.points.matches).toEqual([1, 1]);
  expect(answer.stable.between.matches).toEqual([2, 2]);
  expect(answer.stable.between.last_use).toBe("positive");
  expect(answer.stable.between.min?.gain_J_m2).toBe("1/100000000");
  expect(answer.stable.between.outward_J_m2).toEqual(["0.00", "0.01"]);
});

test("one layered face is shared across all times, even at 18 decimals and on an exact zero", () => {
  const read = probeReader(trial()), rows = [pair(0, "301")];
  const base = read(rows, "trial");
  const zero = read(rows, "trial", [".035", "0.035"]);
  expect(zero.free.between).toEqual(base.free.between);
  expect(zero.stable.points).toEqual(base.stable.points);
  const edge = zero.free.conditioned!;
  expect(edge.last_use).toBe("nonpositive");
  expect(edge.min?.gain_J_m2).toBe("0");
  expect(edge.max?.fraction).toBe("1/2");
  expect(edge.by_interface[0]?.matches).toEqual([1, 1]);
  const over = read(rows, "trial", [".035", "0.035000000000000001"]);
  expect(over.stable.conditioned!.last_use).toBe("ambiguous");
  expect(over.free.conditioned!.max?.gain_J_m2).toBe("1/500000000000000");
  expect(over.readings.layered_face_m2K_W).toEqual([".035", "0.035000000000000001"]);
  expect(read(rows, "trial", [".030", ".040"]).stable.conditioned!.min).toEqual(base.stable.between.min);
  expect(read(rows, "trial", [".04", ".04"]).stable.conditioned!.refusal).toBe(refusal);
  for (const value of ["", ".", "0.03 K", "03", "3e-2", ".029999999999999999", ".039", "0.0300000000000000000"])
    expect(() => read(rows, "trial", [value, ".035"])).toThrow("limit");
  expect(() => read(rows, "trial", [".03", ".040000000000000001"])).toThrow("limit");
});

test("a join supported on one grid stays in the pool without getting its own sign", () => {
  const m = trial();
  m.resistance_m2K_W.push(.03, .04);
  m.interface_m2K_W.push(.01, .01);
  m.pairs.push([2, 3]);
  m.grids.forEach((g, i) => {
    g.gain_J_m2 = i ? [2, 2, -1, -1] : [1, 1, -2, -2];
    g.front_J_m2 = g.gain_J_m2.map(n => [n + 20, 20]);
    for (const column of g.pairs_K) {
      column.push([302, 302], [300, 300]);
      if (i) column.push(...column.splice(0, 2));
    }
  });
  const result = probeReader(m)([pair(0, "300")], "trial", [".03", ".03"]).stable.conditioned!;
  expect(result.min).toMatchObject({ gain_J_m2: "-2", fit_cells: 48, heat_cells: 24 });
  expect(result.max).toMatchObject({ gain_J_m2: "2", fit_cells: 24, heat_cells: 48 });
  expect(result.by_interface.map(g => [g.interface_m2K_W, g.matches, g.refusal])).toEqual([
    [0, [1, 0], refusal], [.01, [0, 1], refusal],
  ]);
  for (const column of m.grids[1].pairs_K) column[2] = [301, 300];
  const missing = probeReader(m)([pair(0, "300")], "trial", [".03", ".03"]).free.conditioned!;
  expect(missing.refusal).toBe(refusal);
  expect(missing.by_interface).toEqual([]);
});

test("unfinished rows, duplicate times, unknown slots and lossy readings cannot be exported", () => {
  const read = probeReader(trial());
  const row = pair(0, "300");
  expect(() => read([], "trial")).toThrow("at least one");
  expect(() => read([row], " ")).toThrow("source");
  for (const index of [0, .5, -1, 3]) expect(() => read([row, pair(index, "300")], "trial")).toThrow("distinct");
  for (const value of ["", ".", "0", "-3", "300.", "300 K", "300,1", "3e2", "Inf", "NaN", "300.000000000000001"])
    expect(() => read([pair(0, "300", value)], "trial")).toThrow("uniform foam");
});

const heat = (layered: string, uniform: string, separate = "0", common = "0") =>
  ({ layered, uniform, separate, common });

test("a closed common correction and two independent errors produce one exact witness", () => {
  const read = probeReader(trial());
  const rows = [pair(0, "301")], face = [".035", ".035"] as const;
  const early = read(rows, "trial", face);
  const check = (a: string, b: string, e: string, z: string) => read(rows, "trial", face, heat(a, b, e, z));
  const answer = check("23.1", "22.9", "0.1", "3");
  expect(answer.third_contact).toMatchObject({ difference_J_m2: ["0", "2/5"], sign: "ambiguous", face_limits_applied: true });
  expect(answer.readings).toEqual(early.readings);
  for (const k of ["free", "stable"] as const) {
    expect({ ...answer[k], heat_check: undefined }).toEqual({ ...early[k], heat_check: undefined });
    expect(early[k].heat_check).toBeUndefined();
    expect(answer[k].heat_check).toEqual({
      sign_check: "unresolved_measurement", joint_check: "compatible", matching_segments: 4,
      witness: { fit_cells: 24, heat_cells: 24, cases: [0, 1], fraction: "1/2", resistance_m2K_W: "7/200",
        front_J_m2: { layered: "20", uniform: "20" }, common_correction_J_m2: "-3",
        errors_J_m2: { layered: "-1/10", uniform: "1/10" } },
    });
  }
  // Each heat by itself could use ±3. Opposite errors cannot share that offset.
  expect(check("23", "17", "0", "3").free.heat_check).toMatchObject({ sign_check: "wrong", joint_check: "incompatible" });
  expect(check("23.100000000001", "22.9", "0.1", "3").stable.heat_check).toMatchObject({ joint_check: "incompatible" });
  expect(check("-1", "-1", "0", "21").free.heat_check).toMatchObject({ joint_check: "compatible", sign_check: "agrees" });
  expect(check("20", "20", "0", "0").third_contact!.sign).toBe("nonpositive");
  expect(read(rows, "trial", undefined, heat("20.05", "20")).free.heat_check)
    .toMatchObject({ sign_check: "ambiguous_forecast", joint_check: "compatible", witness: { fraction: "201/400" } });
  expect(check("20.05", "20", "0", "0").free.heat_check).toMatchObject({ joint_check: "incompatible" });
  expect(read(rows, "trial", [".04", ".04"], heat("30", "20")).stable.heat_check)
    .toMatchObject({ sign_check: "no_fit", joint_check: "no_fit" });
  expect(read(rows, "trial", face)).toEqual(early);
  expect(JSON.stringify(early)).not.toContain("heat_check");
});

test("do not interpolate between heat grids or pool marginal fits from different fractions", () => {
  const m = trial();
  m.grids[1].front_J_m2 = [[20, 30], [40, 30]];
  const read = probeReader(m);
  const at = (a: string, b: string) => read([pair(0, "302")], "trial", undefined, heat(a, b)).free.heat_check;
  expect(at("40", "30")).toMatchObject({ joint_check: "compatible", witness: { fit_cells: 24, heat_cells: 48 } });
  expect(at("35", "25")).toMatchObject({ joint_check: "incompatible", sign_check: "agrees" });
  for (const grid of m.grids) {
    grid.front_J_m2 = [[10, 20], [30, 40]];
    grid.gain_J_m2 = [-10, -10];
  }
  const joint = probeReader(m);
  const sample = [pair(0, "301")];
  const gap = joint(sample, "trial", undefined, heat("19.91", "30.09"));
  expect(gap.free.heat_check).toMatchObject({ joint_check: "incompatible", sign_check: "agrees" });
  for (const [a, b] of [["19.91", "29.91"], ["20.09", "30.09"]] as const)
    expect(joint(sample, "trial", undefined, heat(a, b)).free.heat_check?.joint_check).toBe("compatible");
});

test("refuse damaged totals and partial or invalid meter entries", () => {
  const m = trial();
  m.grids[1].front_J_m2[1]![1]++;
  expect(() => probeReader(m)).toThrow("archived gain");
  const read = probeReader(trial());
  for (const h of [heat("", "20"), heat("30", "2e1"), heat("30.", "20"), heat("30", "20", "-0.01"),
    heat("30", "20", "0", "-3"), heat("30", "20", "0", ""), heat("30.0000000000001", "20")])
    expect(() => read([pair(0, "302")], "trial", undefined, h)).toThrow("J/m²");
});

test("a changed channel or grid fails before the first calculation", () => {
  for (const damage of [
    (m: ProbeModel) => { m.channels[0]!.use = 3; },
    (m: ProbeModel) => { m.channels[0]!.time_s = 7; },
    (m: ProbeModel) => { m.channels[1] = { ...m.channels[0]! }; },
    (m: ProbeModel) => { m.grids[0].pairs_K[0]!.pop(); },
    (m: ProbeModel) => { m.grids[1].gain_J_m2.pop(); },
    (m: ProbeModel) => { m.grids[0].front_J_m2.pop(); },
    (m: ProbeModel) => { m.pairs.push([0, 1]); },
    (m: ProbeModel) => { m.pairs[0]!.reverse(); },
    (m: ProbeModel) => { m.resistance_m2K_W[0] = -.03; },
    (m: ProbeModel) => { m.interface_m2K_W[0] = .01; },
    (m: ProbeModel) => { m.interface_m2K_W.pop(); },
    (m: ProbeModel) => { m.uniform_face_m2K_W = .03; },
  ]) {
    const model = trial();
    damage(model);
    expect(() => probeReader(model)).toThrow("grids");
  }
});
