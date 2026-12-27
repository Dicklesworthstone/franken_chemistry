import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { enginePins } from "./engine-pin";
import { wrap } from "./figures/engine";
import { gpcAnswers, gpcHtml, gpcText } from "./figures/shared";
import { compareGpc, inspectGpc, readGpc } from "./gpc-input";

const rust = wrap(new WebAssembly.Instance(new WebAssembly.Module(readFileSync(enginePins().path))));
const trace = (source: string, cutoff: string) => {
  const answer = readGpc(rust, source, cutoff);
  expect(answer.status, answer.line).toBe(0);
  return answer.json.below as { cutoff_g_mol: string; number_fraction: string; mass_fraction: string };
};

test("a declared slice unit scales masses before the minimum, strict prefix and both sweeps", () => {
  const grams = "weight\nPS\n10000 1\n20000 3\n50000 4\n100000 3\n200000 1\n";
  const file = "weight kDa\r\nPS\r\n10 1\r\n20 3\r\n50 4\r\n100 3\r\n200 1\r\n";
  const expected = readGpc(rust, grams, "1000");
  expect(expected.json).toMatchObject({
    mn: { lo: "2400000/73" }, mw: { lo: "192500/3" }, dispersity: { lo: "5621/2880" },
    below: { cutoff_g_mol: "1000", number_fraction: "0", mass_fraction: "0" },
  });
  expect(readGpc(rust, file, "1000")).toEqual(expected);
  expect(readGpc(rust, grams.replace("weight", "weight g/mol"), "1000")).toEqual(expected);
  expect(trace(file.replace("kDa", "kg/mol"), "20000"))
    .toEqual({ cutoff_g_mol: "20000", number_fraction: "20/73", mass_fraction: "1/12" });
  const mixed = compareGpc(inspectGpc(rust, file), inspectGpc(rust, grams));
  expect(mixed.sweep?.steps.map(s => s.cutoff)).toEqual(["10000", "20000", "50000", "100000", "200000"]);
  expect(mixed.sweep?.number.order).toBe("equal");
  expect(mixed.sweep?.mass.order).toBe("equal");

  const a = "number\u0085kDa\nPS\n0.0100 0\n\n0.1 1\n0.100000000001 2\n";
  const b = "number\nPS\n10 0\n100 1\n100.000000001 2\n";
  for (const k of ["10", "100", "100.000000001", "100.000000001001"])
    expect(readGpc(rust, a, k)).toEqual(readGpc(rust, b, k));
  expect(trace(a, "100.000000001").number_fraction).toBe("1/3");
});

test("declaring a mass unit cannot hide malformed slices, unsupported precision or calibration errors", () => {
  const file = "weight kDa\nPS\n0.01 1\n0.1 1";
  for (const input of [
    ...["kg", "kda", "Da", "log10(M)", "g/mol kDa", "kDa kDa"].map(unit => file.replace("kDa", unit)),
    ...["0.009999999999", ".01", "-0.01", "1e-2", "0.0100000000000", "0.01kDa", "0".repeat(257) + "1"]
      .map(mass => file.replace("0.01", mass)),
    file.replace("PS", ""), file.replace("PS", "10 1"), file.replace("1\n0.1", "1 2\n0.1"),
    file.replace("0.1 1", "0.010 1"), file.replace("0.01 1", "0.009 0"),
  ]) {
    const one = inspectGpc(rust, input, "50");
    expect(one.answer.status, input).toBe(2);
    expect(one.answer.json.code).toBe("FCHEM-IO-MWD-INVALID");
    expect(one.points).toHaveLength(0);
    const pair = readGpc(rust, file, "50", input);
    expect(pair.status, input).toBe(2);
    expect(pair.json.mn).toBeUndefined();
    expect(pair.json.comparison).toBeUndefined();
  }
});

test("converted traces give the normalized minimum and distinguish conversion overflow", () => {
  for (const unit of ["kDa", "kg/mol"]) {
    const low = inspectGpc(rust, "number " + unit + "\nPS\n0.009 0\n0.1 1", "50");
    expect(low.answer.json.code).toBe("FCHEM-IO-MWD-INVALID");
    expect(low.answer.json.reason).toContain("9 g/mol");
    expect(low.answer.json.reason).not.toContain("likely kDa");
    expect((low.answer.json.next_actions as string[])[0]).toContain("already been converted");
    expect(low.points).toEqual([]);
    const huge = readGpc(rust, "number " + unit + "\nPS\n" + ((1n << 127n) - 1n) + " 1");
    expect(huge.json.code).toBe("FCHEM-NUM-OVERFLOW");
    expect(huge.json.mn).toBeUndefined();
  }
});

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

test("full trace valid but declared cutoff prefix overflows refuses without keeping slices or opposite arm", () => {
  const full = "number\npolystyrene\n2000000000000000000 5\n2000000000000000001 3\n3999999999999999997 1";
  const cutoff = "3000000000000000000";
  const healthy = "number\npolystyrene\n100 1\n300 3";

  const whole = readGpc(rust, full);
  expect(whole.status, whole.line).toBe(0);
  expect(whole.json).toMatchObject({
    ok: true,
    basis: "number",
    calibration: "polystyrene",
    slices: 3,
    unit: "g/mol",
    mn: { lo: "20000000000000000000/9", hi: "20000000000000000000/9" },
  });
  expect(whole.json.below).toBeUndefined();

  const healthyCut = readGpc(rust, healthy, cutoff);
  expect(healthyCut.status, healthyCut.line).toBe(0);
  expect(healthyCut.json.unit).toBe("g/mol");

  const cut = readGpc(rust, full, cutoff);
  expect(cut.status).toBe(2);
  expect(cut.json).toMatchObject({ ok: false, code: "FCHEM-NUM-OVERFLOW" });
  expect(cut.json.mn).toBeUndefined();
  expect(cut.json.mw).toBeUndefined();
  expect(cut.json.dispersity).toBeUndefined();
  expect(cut.json.below).toBeUndefined();
  expect(cut.json.unit).toBeUndefined();
  expect(inspectGpc(rust, full, cutoff)).toEqual({ answer: cut, points: [] });

  for (const [first, second] of [[full, healthy], [healthy, full]] as const) {
    const paired = readGpc(rust, first, cutoff, second);
    expect(paired.status).toBe(2);
    expect(paired.json).toMatchObject({ ok: false, code: "FCHEM-NUM-OVERFLOW" });
    expect(paired.json.mn).toBeUndefined();
    expect(paired.json.mw).toBeUndefined();
    expect(paired.json.dispersity).toBeUndefined();
    expect(paired.json.below).toBeUndefined();
    expect(paired.json.comparison).toBeUndefined();
    expect(paired.json.unit).toBeUndefined();
    const compared = compareGpc(inspectGpc(rust, first, cutoff), inspectGpc(rust, second, cutoff));
    expect(compared.answer).toEqual(paired);
    expect(compared.sweep).toBeUndefined();
  }
});

test("asymmetric basis overflow preserves valid selected readout, shows opposite FCHEM-NUM-OVERFLOW and blocks stale opposite arms", () => {
  // Normal both-valid control keeps exact readout and opposite-basis comparison.
  const symmetric = gpcAnswers(rust, [[100, 1], [300, 1]], "MALS");
  expect(symmetric.number).toMatchObject({ ok: true, unit: "g/mol", mn: { lo: "200" }, mw: { lo: "250" } });
  expect(symmetric.weight).toMatchObject({ ok: true, unit: "g/mol", mn: { lo: "150" }, mw: { lo: "200" } });
  const bothNumber = gpcHtml(symmetric.number, symmetric.weight, "number");
  expect(bothNumber).toContain('data-ok="1"');
  expect(bothNumber).toContain('<span class="cs verified">Exact · number basis</span>');
  expect(bothNumber).toContain(
    '<p class="gpc-other">Read as <b>weight fractions</b> instead, the same trace gives Mn <b>150</b> and Mw <b>200</b> g/mol.</p>',
  );
  expect(bothNumber).not.toContain("FCHEM-");
  const bothWeight = gpcHtml(symmetric.number, symmetric.weight, "weight");
  expect(bothWeight).toContain('data-ok="1"');
  expect(bothWeight).toContain('<span class="cs verified">Exact · weight basis</span>');
  expect(bothWeight).toContain(
    '<p class="gpc-other">Read as <b>number fractions</b> instead, the same trace gives Mn <b>200</b> and Mw <b>250</b> g/mol.</p>',
  );
  expect(bothWeight).not.toContain("FCHEM-");

  // 13 distinct 4-digit primes: number basis succeeds; weight basis harmonic denominator exceeds i128.
  const primes: [number, number][] = [1009, 1013, 1019, 1021, 1031, 1033, 1039, 1049, 1051, 1061, 1063, 1069, 1087]
    .map((m): [number, number] => [m, 1]);
  const primePair = gpcAnswers(rust, primes, "polystyrene");
  expect(primePair.number).toMatchObject({
    ok: true,
    basis: "number",
    calibration: "polystyrene",
    slices: 13,
    unit: "g/mol",
    mn: { lo: "13545/13", hi: "13545/13" },
  });
  expect(primePair.weight).toMatchObject({ ok: false, code: "FCHEM-NUM-OVERFLOW" });
  expect(primePair.weight.mn).toBeUndefined();
  expect(primePair.weight.unit).toBeUndefined();

  // Reverse basis asymmetry (10^20, 2*10^20): exact as JS doubles and plain decimals; weight succeeds while number s2 overflows.
  const highMass: [number, number][] = [[1e20, 1], [2e20, 1]];
  expect(gpcText("weight", "polystyrene", highMass))
    .toBe("weight\npolystyrene\n100000000000000000000 1\n200000000000000000000 1");
  const highPair = gpcAnswers(rust, highMass, "polystyrene");
  expect(highPair.weight).toMatchObject({
    ok: true,
    basis: "weight",
    calibration: "polystyrene",
    slices: 2,
    unit: "g/mol",
    mn: { lo: "400000000000000000000/3", hi: "400000000000000000000/3" },
    mw: { lo: "150000000000000000000", hi: "150000000000000000000" },
    dispersity: { lo: "9/8", hi: "9/8" },
  });
  expect(highPair.number).toMatchObject({ ok: false, code: "FCHEM-NUM-OVERFLOW" });
  expect(highPair.number.mn).toBeUndefined();
  expect(highPair.number.unit).toBeUndefined();

  const cases = [
    {
      trace: primes,
      pair: primePair,
      validBasis: "number" as const,
      refusedBasis: "weight" as const,
      exactMn: "13545/13",
      cutoff: "1050",
    },
    {
      trace: highMass,
      pair: highPair,
      validBasis: "weight" as const,
      refusedBasis: "number" as const,
      exactMn: "400000000000000000000/3",
      cutoff: "150000000000000000000",
    },
  ];
  for (const c of cases) {
    // Valid basis selected: preserve its Exact badge and readout, show opposite FCHEM-NUM-OVERFLOW in lieu of opposite Mn/Mw, no throw.
    const validHtml = gpcHtml(c.pair.number, c.pair.weight, c.validBasis);
    expect(validHtml).toContain('data-ok="1"');
    expect(validHtml).toContain(`<span class="cs verified">Exact · ${c.validBasis} basis</span>`);
    expect(validHtml).toContain(`= ${c.exactMn}`);
    expect(validHtml).toContain("FCHEM-NUM-OVERFLOW");
    expect(validHtml).not.toContain("the same trace gives Mn");
    expect(validHtml).not.toMatch(/gpc-other[\s\S]*\bM[nw]\s*<b>/);
    expect(validHtml).not.toContain("undefined");
    expect(validHtml).not.toContain("NaN");

    // Refused basis selected: render refusal only, with no stale successful opposite arm readout.
    const refusedHtml = gpcHtml(c.pair.number, c.pair.weight, c.refusedBasis);
    expect(refusedHtml).toContain('data-ok="0"');
    expect(refusedHtml).toContain('data-code="FCHEM-NUM-OVERFLOW"');
    expect(refusedHtml).toContain('<span class="cs refused">Refused</span>');
    expect(refusedHtml).toContain("FCHEM-NUM-OVERFLOW");
    expect(refusedHtml).not.toContain("gpc-read");
    expect(refusedHtml).not.toContain("gpc-other");
    expect(refusedHtml).not.toContain(c.exactMn);

    // Paired trace comparison refuses in both arm orders with no stale opposite arm moments, cutoff or sweep.
    const validSource = gpcText(c.validBasis, "polystyrene", c.trace);
    const refusedSource = gpcText(c.refusedBasis, "polystyrene", c.trace);
    for (const [first, second] of [[validSource, refusedSource], [refusedSource, validSource]] as const) {
      const paired = readGpc(rust, first, c.cutoff, second);
      expect(paired.status).toBe(2);
      expect(paired.json).toMatchObject({ ok: false, code: "FCHEM-NUM-OVERFLOW" });
      expect(paired.json.mn).toBeUndefined();
      expect(paired.json.mw).toBeUndefined();
      expect(paired.json.dispersity).toBeUndefined();
      expect(paired.json.below).toBeUndefined();
      expect(paired.json.comparison).toBeUndefined();
      expect(paired.json.unit).toBeUndefined();
      const compared = compareGpc(inspectGpc(rust, first, c.cutoff), inspectGpc(rust, second, c.cutoff));
      expect(compared.answer).toEqual(paired);
      expect(compared.sweep).toBeUndefined();
    }
  }
});
