import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { root, rustAtBuild } from "./facts";

const engine = rustAtBuild();
const dir = "docs/delivery/BD-554";
const fixture = dir + "/counted";
const read = (file: string) => readFileSync(join(root, file), "utf8");
const recipe = read("docs/lab-notebook/melting/variant.toml");
const full = read(fixture + "/finished-weighing.toml");
// Keep the same feed and calibration, with half of each decanoic charge lost.
const partial = full.split("[article.retained]")[0]!.replace('["95", "95.9"]', '["59", "60"]') + `
[article.retained]
A_dodecanoic = "synthetic intact"
[article.partial_retention.A_decanoic]
fraction = "1/2"
source = "synthetic selective loss"
[article.partial_retention.B_decanoic]
fraction = "1/2"
source = "synthetic selective loss"
`;

function weigh(record: string, args: string[]) {
  const input = [recipe, "%%RECORD%%", record];
  if (args.length) input.push("%%ARGS%%", ...args);
  return engine.weighed(input.join("\n"));
}

function thermal(args: string[], input: string, code = 0) {
  const cmd = Bun.spawnSync(["python3", "-IB", "-Werror", ...args], { cwd: root, stdin: Buffer.from(input) });
  let out;
  try {
    out = JSON.parse(cmd.stdout.toString());
  } catch (cause) {
    // Import and argument errors reach stderr before the model can write a report.
    const detail = cmd.stderr.toString().trim() || String(cause);
    throw new Error(`${args[0]} (exit ${cmd.exitCode}) returned invalid JSON: ${detail}`, { cause });
  }
  expect(cmd.exitCode, out.cause || out.reason || cmd.stderr.toString()).toBe(code);
  expect(out.colour).toBe("Estimated");
  expect(out.admitted).toBe(false);
  expect(out.grants).toEqual([]);
  return out;
}

test("a thermal command that fails before writing its report preserves the Python diagnostic", () => {
  // The expected refusal exit code alone cannot substitute for a JSON report.
  expect(() => thermal([dir + "/melt_window.py"], "", 2))
    .toThrow(/melt_window\.py \(exit 2\).*usage:[\s\S]*recipe_report/);
});

test("the Rust recipe matches the input to the thermal replay", () => {
  const original = engine.recipe(recipe);
  expect(original.status).toBe(0);
  expect(original.json).toEqual(JSON.parse(read(fixture + "/recipe.json")));
});

for (const [label, record] of [["full retention", full], ["half the decanoic charge lost", partial]] as const) {
  test(`${label} · both thermal extrema need the final article reading`, () => {
    const window = [dir + "/melt_window.py", fixture + "/recipe.json", fixture + "/synthetic-cards.json",
      "295", "307", "--weighed", "-"];
    const support = weigh(record, []);
    expect(support.status, support.line).toBe(0);
    const { weighed } = thermal(window, support.line);
    for (const end of [weighed.min, weighed.max]) {
      const args: string[] = end.recipe_args;
      expect(args.at(-2)).toBe("--article-reading");
      const missing = weigh(record, args.slice(0, -2));
      expect(missing.status).toBe(2);
      expect(missing.line).toContain("missing final article reading");
      const point = weigh(record, args);
      expect(point.status, point.line).toBe(0);
      const { selected, weighing_record_blake3 } = thermal(window, point.line);
      expect(weighing_record_blake3).toEqual(support.json.weighing_record_blake3);
      expect(selected.window_J_g).toBeCloseTo(end.window_J_g, 7);
      expect(selected.window_J_g).toBe(end.replay_J_g);
    }
  });
}

test("Rust conditional retention reaches the counted contact model on the exact same draws", () => {
  const draws = JSON.parse(read(fixture + "/finished-observations.json"));
  const args = ["--empirical", "synthetic selective loss"];
  for (const [i, report] of draws.sample.reports.entries()) {
    const point = report.balance_point;
    args.push("--count", String(draws.counts[point.source]), "--balance-point", point.scale, point.offset_g, point.source);
    for (const s of point.slots) args.push("--feed-reading", s.slot, s.indicated_g);
    args.push("--article-reading", i === 0 ? "59" : "60");
  }
  const sample = weigh(partial, args);
  expect(sample.status, sample.line).toBe(0);
  const report = thermal([dir + "/cycles.py", "blend", fixture + "/recipe.json", fixture + "/synthetic-cards.json",
    fixture + "/finished.json", fixture + "/protocol.json", "--freeze-shift-K", "4", "--empirical", "-"], sample.line);
  expect(report.empirical.counts).toEqual(draws.counts);
  expect(report.empirical.weighing_record_blake3).toEqual(JSON.parse(sample.line).sample.weighing_record_blake3);
  const article = report.empirical.article;
  expect(article.conditional_retention).toEqual({ A_decanoic: "1/2", B_decanoic: "1/2" });
  expect(article.mean_net_loss_g).toBe("161067/4000");
  expect(article.mean_assigned_outgoing_g).toBe("29399893/800000");
  expect(article.mean_unassigned_net_loss_g).toBe("2813507/800000");
}, 15000);

function twoCellSample() {
  const split = read("docs/lab-notebook/thermal-memory/split.toml");
  const record = read(fixture + "/split-weighing.toml");
  const compiled = engine.recipe(split);
  expect(compiled.status, compiled.line).toBe(0);
  const args = ["--empirical", "synthetic two-cell counts"];
  for (const [count, label, offset, grams] of [
    ["1", "lower-acid", "-0.002", ["3.596", "45.851", "40.001", "10.552"]],
    ["3", "higher-acid", "0.002", ["3.996", "45.451", "40.401", "10.152"]],
  ] as const) {
    args.push("--count", count, "--balance-point", "1", offset, label);
    for (const [i, slot] of ["A_acid", "A_alcohol", "B_acid", "B_alcohol"].entries())
      args.push("--feed-reading", slot, grams[i]!);
  }
  const sample = engine.weighed([split, "%%RECORD%%", record, "%%ARGS%%", ...args].join("\n"));
  expect(sample.status, sample.line).toBe(0);
  expect(sample.json).toEqual(JSON.parse(read(fixture + "/split-observations.json")));
  const pair = JSON.parse(read("docs/lab-notebook/thermal-memory/routes.json")).split.species;
  const inputs = { recipe: compiled.json, packages: ["A", "B"], pair, hold_s: 60,
    exchange_g_s: 0.96, acid_window: [0.293, 0.476] };
  return { inputs, receipt: JSON.parse(sample.line), split, record };
}

test("a selected balance point can reverse the nominal two-cell result", () => {
  const { inputs, receipt } = twoCellSample();
  const run = (extra: object, code = 0) => thermal([dir + "/thermal.py", "-"],
    JSON.stringify({ operation: "exchange", inputs: { ...inputs, ...extra } }), code);
  const nominal = run({});
  const weighed = receipt.sample.reports[1];
  const selected = run({ weighed });
  expect(selected.command).toEqual(nominal.command);
  expect(selected.selected.grams).toEqual([[3.998, 45.453], [40.403, 10.154]]);
  expect(selected.selected.origin).toBe("illustrative");
  expect(nominal.contact.status).toBe("inside");
  expect(selected.contact.status).toBe("outside");
  weighed.balance_point.slots[0].corrected_g = "10";
  expect(run({ weighed }, 2).cause).toBe("inconsistent balance reading");
});

test("a counted two-cell sample preserves failed rows and rejects a partial receipt", () => {
  const { inputs, receipt } = twoCellSample();
  const run = (code = 0) => thermal([dir + "/thermal.py", "-"],
    JSON.stringify({ operation: "exchange", inputs: { ...inputs, empirical: receipt } }), code);
  const { empirical, observations } = run();
  expect(empirical.contact).toEqual({ inside: "1/4", outside: "3/4", unresolved: "0" });
  expect(empirical.weighing_record_blake3).toBe(receipt.sample.weighing_record_blake3);
  expect(empirical.max_entry_g_s).toBe(observations["higher-acid"].contact.entry_g_s);
  expect(observations["lower-acid"].contact.status).toBe("inside");
  expect(observations["higher-acid"].contact.status).toBe("outside");
  receipt.sample.reports.pop();
  const refusal = run(2);
  expect(refusal.refusal).toBe("FCHEM-DATA-COMPOSITION-ENCLOSURE");
  expect(refusal.empirical).toBeUndefined();
});

test("the worst sampled calibration corner replays through Rust and defeats the counted screen", () => {
  const { inputs, receipt, split, record } = twoCellSample();
  const run = (operation: string, feed: object) => thermal([dir + "/thermal.py", "-"],
    JSON.stringify({ operation, inputs: { ...inputs, exchange_g_s: 1.003, ...feed } }));
  expect(run("exchange", { empirical: receipt }).empirical.contact.inside).toBe("1");
  const batch = [split, "%%RECORD%%", record];
  const support = engine.weighed(batch.join("\n"));
  expect(support.status, support.line).toBe(0);
  const screen = run("exchange_support", { support: support.json });
  expect(screen.status).toBe("counterexample");
  const point = engine.weighed([...batch, "%%ARGS%%", ...screen.worst_corner.recipe_args].join("\n"));
  expect(point.status, point.line).toBe(0);
  const replay = run("exchange", { weighed: point.json });
  expect(replay.selected.weighing_record_blake3).toBe(screen.weighing_record_blake3);
  expect(replay.selected.grams).toEqual(screen.worst_corner.grams);
  expect(replay.contact).toEqual(screen.worst_corner.contact);
  expect(replay.contact.status).toBe("outside");
});

const assay = (fraction: number, error = 0) => ({ fraction, error, unrecovered_g: 0 });
for (const [name, assays, expected] of [
  ["one recovered assay", [null, assay(.41, .001)], "unresolved"],
  ["both recovered assays", [assay(.47), assay(.41)], "inside"],
] as const) {
  test(`${name} · constrain the same Rust balance in both cells, even away from corners`, () => {
    const { inputs: { recipe, pair, packages, acid_window }, split, record } = twoCellSample();
    const batch = [split, "%%RECORD%%", record];
    const support = engine.weighed(batch.join("\n"));
    expect(support.status, support.line).toBe(0);
    const run = (feed: object) => thermal([dir + "/thermal.py", "-"], JSON.stringify({
      operation: "assay_window", inputs: { recipe, pair, packages, acid_window, assays, inventory_error_g: 0,
        source: "synthetic test", ...feed },
    }));
    if (assays[0] === null) expect(run({}).status).toBe("inside");
    const result = run({ support: support.json });
    expect(result.status).toBe(expected);
    for (const witness of [...result.extrema.flat(), result.joint]) {
      const point = engine.weighed([...batch, "%%ARGS%%", ...witness.recipe_args].join("\n"));
      expect(point.status, point.line).toBe(0);
      const replay = run({ weighed: point.json });
      expect(replay.selected.weighing_record_blake3).toBe(result.weighing_record_blake3);
      expect(replay.selected.grams).toEqual(witness.grams);
      for (const [i, [lo, hi]] of replay.acid_fractions.entries()) {
        expect(witness.acid_fractions[i]).toBeGreaterThanOrEqual(lo);
        expect(witness.acid_fractions[i]).toBeLessThanOrEqual(hi);
      }
    }
  }, 15000);
}

test("a coded composition comparison carries every Rust weighing through the blind score", () => {
  const { inputs: { recipe, pair }, split, record } = twoCellSample();
  const panel = JSON.parse(read(fixture + "/readout.json"));
  const { specimens } = panel.inputs;
  Object.assign(panel.inputs, { pair, max_acid_spread: .003 });
  const roles = { K17: "opened", K29: "partial", K41: "intact", K68: "pooled" };
  const run = (status = 0) => thermal([dir + "/thermal.py", "-"], JSON.stringify(panel), status);
  const batches = { K17: record, K29: record.replace("synthetic two-cell feed", "second illustrative feed") };
  for (const [code, text] of Object.entries(batches)) {
    const support = engine.weighed([split, "%%RECORD%%", text].join("\n"));
    expect(support.status, support.line).toBe(0);
    specimens[code].inventory = { recipe, support: support.json, inventory_error_g: 0 };
  }
  const blind = run();
  expect(blind.comparison).toBeUndefined();
  panel.inputs.reveal = { blind_sha256: blind.blind_sha256, roles };
  const comparison = run().comparison;
  expect(comparison.acid_spread.status).toBe("meets");
  expect(comparison.acid_spread.tight).toBe(false);
  expect(comparison.acid_spread.minimum_example).toBeNull();
  expect(comparison.acid_spread.weighed_codes).toEqual(["K17"]);
  roles.K29 = "opened";
  const adverse = run().comparison;
  expect(adverse.thermal_optical_status).toBe("meets");
  expect(adverse.acid_spread.status).toBe("misses");
  expect(adverse.acid_spread.bounds[0]).toBeGreaterThan(.35);
  expect(adverse.acid_spread.weighed_codes).toEqual(["K17", "K29"]);
  for (const [code, text] of Object.entries(batches)) {
    const recovery = blind.specimens[code].recovery;
    for (const example of recovery.extrema.flat()) {
      const selected = engine.weighed([split, "%%RECORD%%", text, "%%ARGS%%", ...example.recipe_args].join("\n"));
      expect(selected.status, selected.line).toBe(0);
      expect(selected.json.weighing_record_blake3).toBe(recovery.weighing_record_blake3);
    }
  }
  specimens.K29.inventory = specimens.K17.inventory;
  expect(run(2).cause).toContain("weighing record reused");
}, 15000);

function brightControls(shortestK29: number) {
  const { inputs: { recipe, pair, packages }, split, record } = twoCellSample();
  const { specimens, acid_window } = JSON.parse(read(fixture + "/readout.json")).inputs;
  const batch = [split, "%%RECORD%%", record];
  const support = engine.weighed(batch.join("\n"));
  expect(support.status, support.line).toBe(0);
  const trial = (code: string) => ({
    liquid_s: [59, 61], assays: packages.map(p => specimens[code].cells[p].assay),
  });
  const trials = { K17: trial("K17"), K29: trial("K29") };
  trials.K29.liquid_s[0] = shortestK29;
  const run = (operation: string, args: object) => thermal([dir + "/thermal.py", "-"],
    JSON.stringify({ operation, inputs: { recipe, packages, pair, acid_window, ...args } }));
  function replay(answer: ReturnType<typeof run>, other: string[]) {
    expect(answer.status).toBe("witnessed");
    const { exchange_g_s } = answer.witness;
    for (const [code, trial] of Object.entries(trials)) {
      const { recipe_args, grams, liquid_s: hold_s } = answer.witness.trials[code];
      const source = code === "K17" ? batch : other;
      const point = engine.weighed([...source, "%%ARGS%%", ...recipe_args].join("\n"));
      expect(point.status, point.line).toBe(0);
      const digest = answer.trials[code].weighing_record_blake3 ?? answer.weighing_record_blake3;
      expect(point.json.weighing_record_blake3).toBe(digest);
      const fixed = run("exchange_series", { trials: { [code]: trial }, weighed: point.json });
      expect(fixed.status).toBe("compatible");
      expect(fixed.selected.grams).toEqual(grams);
      expect(exchange_g_s).toBeGreaterThanOrEqual(fixed.common_g_s[0]);
      if (fixed.common_g_s[1] !== null) expect(exchange_g_s).toBeLessThanOrEqual(fixed.common_g_s[1]);
      expect(hold_s).toBeGreaterThanOrEqual(trial.liquid_s[0]!);
      expect(hold_s).toBeLessThanOrEqual(trial.liquid_s[1]!);
      const replay = run("exchange", { weighed: point.json, hold_s, exchange_g_s });
      // Allow the residue to hold any amount of acid from zero to its total mass.
      for (const [i, assay] of trial.assays.entries()) {
        const [a, b] = replay.mixed_g[i];
        const recovered = a + b - assay.unrecovered_g;
        expect(a).toBeGreaterThanOrEqual(recovered * (assay.fraction - assay.error));
        expect(a).toBeLessThanOrEqual(recovered * (assay.fraction + assay.error) + assay.unrecovered_g);
      }
    }
  }
  return { split, record, batch, support, trials, run, replay };
}

test("two bright controls cannot share one rate at the same liquid time", () => {
  const { run, trials, support } = brightControls(59);
  const conflict = run("exchange_series", { trials, support: support.json });
  expect(conflict.status).toBe("incompatible");
  expect(conflict.witness).toBeNull();
  expect(conflict.trials.K29.necessary_max_liquid_s).toBeLessThan(7.74);
}, 15000);

test("a shorter liquid time allows both controls on the same calibration", () => {
  // No midpoint pair works. An interior recovery balance and a corner do.
  const { run, trials, support, batch, replay } = brightControls(7.6);
  const tight = run("exchange_series", { trials, support: support.json, shared_calibration: true });
  replay(tight, batch);
  expect(tight.shared_calibration).toBe(true);
  expect(tight.witness.trials.K17.recipe_args.slice(1, 3)).toEqual(tight.witness.trials.K29.recipe_args.slice(1, 3));
  expect(tight.witness.trials.K17.selection).toBe("recovery");
  expect(tight.witness.trials.K29.selection).toBe("corner");
}, 15000);

test("separate calibrations require each bright control to replay on its own weighing", () => {
  const { split, record, run, trials, support, batch, replay } = brightControls(5);
  // K29 uses a second illustrative calibration. Replaying it on K17's record must fail.
  const other = [split, "%%RECORD%%", record.replace("synthetic two-cell feed", "second synthetic feed")
    .replace('["0.999", "1.001"]', '["1.009", "1.011"]')];
  const second = engine.weighed(other.join("\n"));
  expect(second.status, second.line).toBe(0);
  const answer = run("exchange_series", { trials, support_by_trial: { K29: second.json, K17: support.json } });
  replay(answer, other);
  expect(answer.shared_calibration).toBe(false);
  expect(engine.weighed([...batch, "%%ARGS%%", ...answer.witness.trials.K29.recipe_args].join("\n")).status).toBe(2);
}, 15000);

function* permutations<T>(rows: T[]): Generator<T[]> {
  if (!rows.length) yield [];
  for (const [i, row] of rows.entries()) {
    for (const rest of permutations(rows.filter((_, j) => j !== i))) yield [row, ...rest];
  }
}

test("FW-60.02 exact gram commands and selected feed survive equivalent order and spelling", () => {
  const { split, record, receipt } = twoCellSample();
  const canonical = JSON.parse(read("docs/lab-notebook/thermal-memory/extension/split-report.json"));
  const point = receipt.sample.reports[1];
  const slots = split.split("\n").filter(line => line.includes("amount = "));
  expect(slots.length).toBe(4);
  const readings = new Map<string, string>(point.balance_point.slots.map(
    (r: { slot: string; indicated_g: string }) => [r.slot, r.indicated_g]));
  const digests = new Set<string>();
  const { input: originalInput, ...expected } = canonical;
  let orderAlarms = 0;
  // All 4! declarations, three exact representations per mass, no change in premix operations.
  for (const rows of permutations(slots)) {
    const ordered = rows.map(line => line.match(/name = "([^"]+)"/)![1]!);
    const bySlot = new Map(ordered.map(slot => [slot, readings.get(slot)!]));
    const args = ["--balance-point", "1", "0.002", "higher-acid"];
    for (const [name, value] of bySlot) args.push("--feed-reading", name, value);
    for (let i = 0; i < 3 ** 4; i++) {
      const equivalent = rows.map((line, j) => {
        const spelling = Math.floor(i / 3 ** j) % 3;
        if (spelling === 0) return line;
        return line.replace(/amount = "(\d+)\.(\d{3})"/, (_, whole, part) =>
          spelling === 1 ? `amount = "${whole}.${part}0"` : `amount = "${whole}${part}/1000"`);
      });
      const doc = split.replace(slots.join("\n"), equivalent.join("\n"));
      const recipe = engine.recipe(doc);
      expect(recipe.status, recipe.line).toBe(0);
      const { input, ...output } = JSON.parse(recipe.line);
      expect(output).toEqual(expected);
      expect({ ...input, document_blake3: originalInput.document_blake3 }).toEqual(originalInput);
      digests.add(input.document_blake3);
      const weighed = engine.weighed([doc, "%%RECORD%%", record, "%%ARGS%%", ...args].join("\n"));
      expect(weighed.status, weighed.line).toBe(0);
      expect(weighed.json).toEqual({ ...point, recipe_blake3: input.document_blake3 });
      // Planted faulty gate binds the first iterated reading to A_acid, ignoring the slot name.
      if (bySlot.values().next().value !== readings.get("A_acid")) orderAlarms++;
    }
  }
  expect(digests.size).toBe(1944);
  expect(orderAlarms).toBe(1458);
  const negative = engine.recipe(split.replace('amount = "3.796"', 'amount = "-3.796"'));
  expect(negative.status).toBe(2);
  expect(negative.json.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
}, 30000);
