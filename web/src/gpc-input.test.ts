import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { enginePins } from "./engine-pin";
import { wrap } from "./figures/engine";
import { compareGpc, inspectGpc, readGpc } from "./gpc-input";

const rust = wrap(new WebAssembly.Instance(new WebAssembly.Module(readFileSync(enginePins().path))));
const trace = (source: string, cutoff: string) => {
  const answer = readGpc(rust, source, cutoff);
  expect(answer.status, answer.line).toBe(0);
  return answer.json.below as { cutoff_g_mol: string; number_fraction: string; mass_fraction: string };
};

test("the two Rust moments cannot determine how much material is below a cutoff", () => {
  const a = "number\nPS\n100 1\n300 3\n";
  const b = "weight\nPS\n100 0\n200 3\n400 2";
  for (const input of [a, b]) {
    expect(readGpc(rust, input)).toEqual(rust.mwd(input));
    expect(readGpc(rust, input).json).toMatchObject({ mn: { lo: "250" }, mw: { lo: "280" }, dispersity: { lo: "28/25" } });
  }
  expect(trace(a, "200")).toEqual({ cutoff_g_mol: "200", number_fraction: "1/4", mass_fraction: "1/10" });
  expect(trace(b, "200")).toEqual({ cutoff_g_mol: "200", number_fraction: "0", mass_fraction: "0" });
  expect(trace(b, "300")).toEqual({ cutoff_g_mol: "300", number_fraction: "3/4", mass_fraction: "3/5" });
  expect(trace(a, "300").number_fraction).toBe("1/4");
  expect(trace(a, "400").mass_fraction).toBe("1");
  expect(trace(b, "400").mass_fraction).toBe("3/5");
});

test("every cutoff agrees with direct chain counts for 80 distributions on both bases", () => {
  // Direct integer counts, no Mn, decimal parser or fraction library from the calculator.
  const masses = [100, 200, 300, 400];
  const sum = (a: number[]) => a.reduce((s, x) => s + x, 0);
  const part = (a: number[], below: number) => {
    const num = sum(a.filter((_, i) => masses[i]! < below)), den = sum(a);
    let i = num, j = den;
    while (j) [i, j] = [j, i % j];
    return den === i ? String(num / i) : String(num / i) + "/" + String(den / i);
  };
  for (let r = 1; r < 81; r++) {
    const n = masses.map((_, i) => Math.floor(r / 3 ** i) % 3);
    const w = masses.map((m, i) => m * n[i]!);
    const rows = (xs: number[]) => xs.map((v, i) => String(masses[i]) + "\u0085" + String(v)).join("\r\n");
    for (const cutoff of [10, 100, 101, 200, 201, 300, 301, 400, 401]) {
      const expected = { cutoff_g_mol: String(cutoff), number_fraction: part(n, cutoff), mass_fraction: part(w, cutoff) };
      expect(trace("number\nPS\n" + rows(n), String(cutoff))).toEqual(expected);
      expect(trace("weight\r\nPS\r\n\r\n" + rows(w), String(cutoff) + ".")).toEqual(expected);
    }
  }
}, 60_000);

test("strict equality survives decimal cutoffs and masses indistinguishable as doubles", () => {
  const source = "number\nPS lot 2\n100000. 0.25\n\n100000.000000000001 0.75";
  expect(Number("100000.000000000001")).toBe(100000);
  expect(trace(source, "100000").number_fraction).toBe("0");
  expect(trace(source, "100000.000000000001").number_fraction).toBe("1/4");
  expect(trace(source, "100000.000000000002").mass_fraction).toBe("1");
  expect(trace("weight\nMALS\n10 0.0001\n20.500 0.0009", "20.50"))
    .toEqual({ cutoff_g_mol: "41/2", number_fraction: "41/221", mass_fraction: "1/10" });
});

test("two calibrated records expose the strongest reversals even when both averages agree", () => {
  const a = "number\nPS\n100 1\n300 3", b = "weight\nPS\n100 0\n200 3\n400 2";
  const paired = readGpc(rust, a, "200", b);
  expect(paired.status, paired.line).toBe(0);
  expect(paired.json).toEqual({
    ...readGpc(rust, a, "200").json,
    comparison: {
      second: { basis: "weight", calibration: "PS", slices: 3, unit: "g/mol",
        mn: { lo: "250", hi: "250" }, mw: { lo: "280", hi: "280" }, dispersity: { lo: "28/25", hi: "28/25" },
        below: { cutoff_g_mol: "200", number_fraction: "0", mass_fraction: "0" } },
      number: { order: "crosses",
        first_leads: { cutoff_g_mol: "200", first_fraction: "1/4", second_fraction: "0", gap: "1/4" },
        second_leads: { cutoff_g_mol: "300", first_fraction: "1/4", second_fraction: "3/4", gap: "1/2" } },
      mass: { order: "crosses",
        first_leads: { cutoff_g_mol: "400", first_fraction: "1", second_fraction: "3/5", gap: "2/5" },
        second_leads: { cutoff_g_mol: "300", first_fraction: "1/10", second_fraction: "3/5", gap: "1/2" } },
    },
  });
  for (const bad of [b.replace("PS", "ps"), b.replace("200 3", "1 3"), b.replace("PS", "200 1"), ""]) {
    const result = readGpc(rust, a, "200", bad);
    expect(result.status).toBe(2);
    expect(result.json.comparison).toBeUndefined();
    expect(result.json.mn).toBeUndefined();
  }
});

test("each strict interval matches direct counts for every pair of 80 small distributions", () => {
  // Four masses, counts in {0,1,2}. No moments, WASM division or production fraction helpers in the oracle.
  const rows = [100, 200, 300, 400];
  const sum = (xs: number[]) => xs.reduce((s, n) => s + n, 0);
  const fraction = (x: number, y: number) => {
    let a = x, b = y;
    while (b) [a, b] = [b, a % b];
    return a === y ? String(x / a) : String(x / a) + "/" + String(y / a);
  };
  const cases = Array.from({ length: 80 }, (_, k) => {
    const n = rows.map((_, j) => Math.floor((k + 1) / 3 ** j) % 3);
    const w = n.map((v, i) => v * rows[i]!);
    const input = (base: string, xs: number[]) => inspectGpc(rust,
      base + "\nPS\n" + xs.map((v, j) => rows[j] + " " + String(v * (k + 1))).join("\n"));
    return { n, w, first: input("number", n), second: input("weight", w) };
  });
  for (const a of cases) for (const b of cases) {
    const pair = compareGpc(a.first, b.second);
    const sweep = pair.sweep!;
    const limits = rows.filter((_, j) => a.n[j] || b.n[j]);
    expect(sweep.steps.map(s => s.cutoff)).toEqual(limits.map(String));
    for (const key of ["number", "mass"] as const) {
      const x = key === "number" ? a.n : a.w, y = key === "number" ? b.n : b.w;
      const A = sum(x), B = sum(y);
      const gaps = limits.map((limit, i) => {
        const p = sum(x.filter((_, j) => rows[j]! < limit)), q = sum(y.filter((_, j) => rows[j]! < limit));
        const gap = p * B - q * A;
        const [u, v] = sweep.steps[i]![key];
        if (u * BigInt(A * B) !== v * BigInt(gap)) throw Error("Wrong interval at " + limit);
        return { gap, value: { cutoff_g_mol: String(limit), first_fraction: fraction(p, A),
          second_fraction: fraction(q, B), gap: fraction(Math.abs(gap), A * B) } };
      });
      const first = gaps.find(g => g.gap === Math.max(0, ...gaps.map(r => r.gap)) && g.gap > 0);
      const second = gaps.find(g => g.gap === Math.min(0, ...gaps.map(r => r.gap)) && g.gap < 0);
      expect(sweep[key]).toEqual({
        order: first && second ? "crosses" : first ? "first_never_lower" : second ? "second_never_lower" : "equal",
        ...(first && { first_leads: first.value }), ...(second && { second_leads: second.value }),
      });
    }
  }
}, 60_000);

test("two decimal supports closer than a double stay distinct and zero slices do not supply cutoffs", () => {
  const a = inspectGpc(rust, "number\nPS\n100000 1\n100000.000000000001 3");
  const b = inspectGpc(rust, "weight\nPS\n10 0\n100000 1\n100001 0");
  const result = compareGpc(a, b);
  expect(result.answer.status, result.answer.line).toBe(0);
  expect(result.sweep!.steps.map(r => r.cutoff)).toEqual(["100000", "100000.000000000001"]);
  expect(result.sweep!.number.second_leads).toEqual({
    cutoff_g_mol: "100000000000000001/1000000000000", first_fraction: "1/4", second_fraction: "1", gap: "3/4",
  });
  expect(result.answer.json.below).toBeUndefined();
});

test("both editable inputs refuse the same missing provenance, unit mistakes and malformed text", () => {
  const numeric = "number\n100 1\n300 1";
  for (const raw of [numeric, "weight\nPS\tlot\n300 3", "number\nPS\n2 0\n100 1"]) {
    const refusal = rust.mwd(raw);
    expect(refusal.status).toBe(2);
    expect(refusal.json.code).toBe("FCHEM-IO-MWD-INVALID");
    expect(refusal.json.mn).toBeUndefined();
    expect(readGpc(rust, raw)).toEqual(refusal);
    expect(readGpc(rust, raw, "200")).toEqual(refusal);
    expect(inspectGpc(rust, raw, "200")).toEqual({ answer: refusal, points: [] });
  }
  expect(rust.mwd(numeric).json.reason).toContain("line 2 needs a calibration standard");
  for (const source of [numeric, "weight\n\n100 2", "weight\n1e200 0\n100 2", "number\nPS\n2 0\n100 1",
    "number\nPS\n100 1\n100.0 2", "weight\nPS\n200 1\n10 0", "weight\nPS\n100 0",
    "number\nPS\n100 3.1.4", "number\nPS\0lot\n100 1", "number\n\ud800\n200 1", " ".repeat(262145)]) {
    const refused = readGpc(rust, source, "200");
    expect(refused.status).toBe(2);
    expect(refused.json.mn).toBeUndefined();
    expect(refused.json.below).toBeUndefined();
  }
  for (const cutoff of ["", " 20", "2", "-30", "3e1", "1/2", "100 g/mol", "9".repeat(40), "10.0000000000001"])
    expect(readGpc(rust, "number\nPS\n10 1", cutoff).status).toBe(2);
});

test("representable cutoffs padded with zeros match unpadded equivalents while bounds and overprecision still refuse", () => {
  const linear = "number\nPS\n100 1\n300 3\n";
  const weight = "weight\nMALS\n10 0.0001\n20.500 0.0009";
  const unit = "number\nPS\n10 1\n20 1";

  // Ordinary equivalences: leading zeros, trailing decimal point and trailing fractional zeros.
  for (const cut of ["200", "0200", "200.", "200.0", "200.000000000000"])
    expect(trace(linear, cut)).toEqual({ cutoff_g_mol: "200", number_fraction: "1/4", mass_fraction: "1/10" });
  for (const cut of ["20.5", "020.5", "20.50", "20.500000000000"])
    expect(trace(weight, cut)).toEqual({ cutoff_g_mol: "41/2", number_fraction: "41/221", mass_fraction: "1/10" });
  for (const cut of ["10", "10.", "10.0", "10.000000000000", "0010.000000000000", "0".repeat(254) + "10"])
    expect(trace(unit, cut)).toEqual({ cutoff_g_mol: "10", number_fraction: "0", mass_fraction: "0" });

  // Representable large decimals padded with zeros match native Rational::from_str bounds.
  const maxI128 = "170141183460469231731687303715884105727";
  const largeCases: [spellings: string[], exact: string][] = [
    [["1000000000000000000000000000", "1000000000000000000000000000.000000000000"], "1000000000000000000000000000"],
    [[maxI128, `${maxI128}.`, `${maxI128}.000000000000`, `0000${maxI128}.000000000000`], maxI128],
    [["17014118346046923173168730371588410572.5", "17014118346046923173168730371588410572.500000000000"],
      "34028236692093846346337460743176821145/2"],
    [["17014118346046923173168730371588410572.8", "17014118346046923173168730371588410572.800000000000"],
      "85070591730234615865843651857942052864/5"],
    [["34028236692093846346337460743176821145.5", "34028236692093846346337460743176821145.500000000000"],
      "68056473384187692692674921486353642291/2"],
  ];
  for (const [spellings, exact] of largeCases) {
    for (const cut of spellings)
      expect(trace(unit, cut)).toEqual({ cutoff_g_mol: exact, number_fraction: "1", mass_fraction: "1" });
  }

  // Overprecision (>12 places, even all zeros), bounds (<10 or >i128/u128), length (>256) and malformed controls refuse.
  const refused = [
    "10.0000000000000", "10.0000000000001",
    "1000000000000000000000000000.0000000000000", "17014118346046923173168730371588410572.5000000000000",
    "0", "0.000000000000", "9.999999999999",
    "170141183460469231731687303715884105728", "170141183460469231731687303715884105728.0",
    "17014118346046923173168730371588410572.9", "34028236692093846346337460743176821145.6",
    "0".repeat(255) + "10", ".5", ".", "10..0", "+10", "10 ", "10_0", "10,5",
  ];
  for (const cut of refused) {
    const answer = readGpc(rust, unit, cut);
    expect(answer.status, cut).toBe(2);
    expect(answer.json.code, cut).toBe("FCHEM-IO-MWD-INVALID");
    expect(answer.json.mn, cut).toBeUndefined();
    expect(answer.json.below, cut).toBeUndefined();
  }
});
