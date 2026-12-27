import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { cards, chart, checkChoice, checkForecastScopes, checkPublishedChoices, gallery, readNotebookRecord, reports, study, type Choice, type Trial } from "./notebook";

const archive = join(import.meta.dir, "../../docs/lab-notebook");
const { trial } = Bun.TOML.parse(readFileSync(join(archive, "FREEZES.toml"), "utf8")) as { trial: Trial[] };
const choices = Bun.TOML.parse(readNotebookRecord("TRIALS.toml").toString()) as Record<string, Choice>;

test("a published comparison keeps its denominator, selection rule, controls and endpoint", () => {
  const index = gallery();
  checkPublishedChoices(index);
  expect(Object.keys(choices).sort()).toEqual(cards.filter(c => c.method.masked).map(c => c.slug).sort());
  for (const card of cards) {
    const page = study(card);
    checkPublishedChoices(page, card.slug);
    const choice = choices[card.slug];
    if (!choice) {
      expect(page).toMatch(/Calculation only|Retrospective simulation/);
      continue;
    }
    expect(page).toContain(choice.n + " comparisons");
    expect(page).toContain(choice.rule);
    for (const name of card.headline.variants!) expect(page).toContain(name + " · headline");
  }
  const surface = cards.find(c => c.slug === "surface")!;
  const html = study(surface);
  expect(() => checkPublishedChoices(html.replace(choices.surface!.rule, ""), "surface")).toThrow("selection rule");
  expect(() => checkPublishedChoices(html.replace("9.698</b>", "0.001</b>"), "surface")).toThrow("scores");
  expect(() => checkPublishedChoices(index.replace(surface.headline.value, "30 mN/m"))).toThrow("headline");
});

test("reject unlisted, retrospective and unsupported headline claims before rendering", () => {
  const card = cards.find(c => c.slug === "pressure")!;
  const comparison = choices.pressure!;
  const report = (name: string) => checkChoice({ ...card, headline: { ...card.headline, variants: [name] } }, comparison);
  expect(() => report("Another model")).toThrow("unlisted");
  expect(() => report("Log approximation")).toThrow("fresh confirmation");
  expect(() => checkChoice(card, { ...comparison, rule: " " })).toThrow("selection rule");
  expect(() => checkChoice(card, { ...comparison, sources: ["surface/scores.json"] })).toThrow("foreign score");
  expect(() => checkChoice(card, { ...comparison, value: "5 / 6" })).toThrow("changed headline");
  const fewer = { ...comparison.scores };
  delete fewer["Ignore pressure"];
  expect(() => checkChoice(card, { ...comparison, scores: fewer })).toThrow("incomplete comparison");
});

test("surface comparisons include every scored model, even the weaker averaging controls", () => {
  const { surface } = JSON.parse(readNotebookRecord("surface/scores.json").toString());
  const names = { ideal: "Ideal Butler", unifac: "UNIFAC Butler", mole: "Mole average", volume: "Volume average", fourth: "Fourth power" };
  expect(Object.keys(surface.pooled.scores).sort()).toEqual(Object.keys(names).sort());
  expect(surface.pooled.n).toBe(225);
  expect(choices.surface!.scores).toEqual(Object.fromEntries(
    Object.entries(names).map(([id, label]) => [label, surface.pooled.scores[id].mae.toFixed(3)]),
  ));
});

test("recorded comparisons reproduce the archived counts, units, and incomplete alternatives", () => {
  const source = (slug: string, i = 0) => readNotebookRecord(choices[slug]!.sources[i]!).toString();
  const result = (slug: string, i = 0) => JSON.parse(source(slug, i));
  const scores = (slug: string) => choices[slug]!.scores;
  const values = (slug: string) => Object.values(scores(slug));
  const hits = result("acoustic").scores.pooled;
  expect(values("acoustic")).toEqual([hits.pure.joint, hits.stock.joint].map(String));
  const gel = result("coating-kinetics").temperature;
  const transfer = result("coating-kinetics", 1).complete_pairs;
  expect(gel.one_day.missing).toBe(2);
  expect(transfer.n).toBe(20);
  expect(values("coating-kinetics")).toEqual([
    [gel.T_ramp_C.mae, transfer.mae].map(x => x.toFixed(3)).join(" → "),
    [gel.T_eq_C.mae, transfer.eq_mae].map(x => x.toFixed(3)).join(" → "),
    ...[gel.one_day, gel.soak, gel.imposed].map(row => row.mae.toFixed(3)),
  ]);
  const contact = result("contact").scores.all;
  expect(values("contact")).toEqual(["primary", "unchanged", "ideal", "rough", "nominal", "metal"].map(k => contact[k].mae.toFixed(3)));
  const split = result("ice").selected;
  expect(Object.keys(split)).toHaveLength(choices.ice!.n);
  for (const [name, score] of Object.entries(scores("ice")))
    expect(Math.min(...split[name === "Ideal" || name === "UNIFAC" ? name.toLowerCase() : name]).toFixed(2)).toBe(score);
  const liquid = result("liquid-response").pooled;
  expect(liquid.n).toBe(702);
  expect(values("liquid-response")).toEqual(["reduced", "linear", "direct", "additive", "volume", "mole"].map(k => String(liquid.joint[k])));
  const pairs = result("optics").choices;
  for (const [i, family] of ["Ethylene", "Diethylene", "Triethylene"].entries()) {
    const row = pairs[i + 1];
    expect(scores("optics")[`${family} glycol (${row.total} pairs)`])
      .toBe(Math.max(...row.gaps).toFixed(5) + " vs " + row.median.toFixed(6));
  }
  const pressure = result("phase")["8-14"].full;
  expect(pressure.n).toBe(42);
  expect(values("phase")).toEqual(["predicted", "flat", "linear", "extrapolated", "original"].map(k => pressure.mae[k].toFixed(3)));
  const speed = result("ternary-response").transfer.pooled;
  expect(values("ternary-response")).toEqual(["compression", "volume", "offset", "ratio"].map(k => speed[k].speed.mae.toFixed(3)));
  const survey = result("thermal-memory").survey["all/liquidus"].models;
  expect(values("thermal-memory")).toEqual(["ideal", "size", "high", "linear"].map(k => String(survey[k].within3)));
  const extension = result("thermal-memory-extension").summary["fresh/last_K"];
  expect(extension.n).toBe(31);
  expect(values("thermal-memory-extension")).toEqual([extension.card.within, extension.nearest.within].map(String));
});

test("the text archives preserve the losing controls and the correct vapor column", () => {
  const lines = (slug: string) => readNotebookRecord(choices[slug]!.sources[0]!).toString().split("\n");
  const values = (slug: string) => Object.values(choices[slug]!.scores);
  const alkane = lines("melting").find(s => s.startsWith("alkane "))!;
  expect(values("melting")).toEqual(JSON.parse(alkane.slice(7)).map((row: number[]) => String(row[2])));
  const pooled = lines("coexistence").find(s => s.startsWith("pooled 738 "))!;
  expect(values("coexistence")).toEqual(pooled.split(" | ").map(s => s.split(" ")[s.startsWith("pooled") ? 3 : 0]!));
  expect(values("heat-flow")).toEqual(lines("heat-flow").filter(s => /^None \w+ 1040 /.test(s)).map(s => s.split(" ")[3]!));
  expect(values("reversible-coating")).toEqual(lines("reversible-coating").filter(Boolean)
    .map(s => s.match(/(?:rho \[|max )([\d.]+)/)![1]!));
  const pressure = lines("pressure").join(" ");
  const alternatives = pressure.slice(pressure.indexOf("Applying the rule to alternative"), pressure.indexOf("Do not assume"));
  const primary = pressure.match(/2\.35 K, (\d)\/6 correct/)?.[1];
  if (!primary) throw Error("Missing pressure result for the published pair");
  expect(values("pressure")).toEqual([primary, ...[...alternatives.matchAll(/(\d)\/6/g)].map(m => m[1]!)]);
  const table = lines("vapor").find(s => s.includes("Worst departure from target in pp"))!;
  const rows = table.split("<tbody>")[1]!.split("</tbody>")[0]!.split("<tr>").slice(1);
  const gaps = rows.map(row => [...row.matchAll(/<t[hd][^>]*>([^<]+)<\/t[hd]>/g)].map(m => m[1]));
  expect(choices.vapor!.scores).toEqual(Object.fromEntries(gaps.map(row => [row[0], row[3]])));
});

test("the extra settings and error margins in the next experiment come from the public calculator", () => {
  const run = Bun.spawnSync(["python3", "-IB", "-Werror", "docs/delivery/BD-554/surface_trial.py", "compare"],
    { cwd: join(archive, "../..") });
  expect(run.exitCode).toBe(0);
  const { supplementary_points, joint_screen_after_reveal: grid } = JSON.parse(run.stdout.toString());
  const page = study(cards.find(c => c.slug === "surface")!);
  expect(supplementary_points).toHaveLength(2);
  for (const { fraction_B } of supplementary_points) expect(page).toContain(`${+(100 * fraction_B).toFixed(1)}% feed B`);
  expect(page).toContain(`±${grid.slack_mN_m.toFixed(3)} mN/m`);
  expect(page).toContain(`±${grid.slack_kg_m3.toFixed(3)} kg/m³`);
  expect(page).toMatch(/href="[^"]+BD-554\/README\.md#two-feed-surface-trial"/);
});

test("the gallery leads to each study and distinguishes scored outcomes from exposed inputs", () => {
  const index = gallery();
  const slugs = new Set(cards.map((card) => card.slug));
  expect(slugs.size).toBe(cards.length);
  expect(new Set(cards.map((card) => card.method.masked))).toEqual(new Set([true, false]));
  for (const card of cards) {
    expect(index).toContain(`href="/notebook/${card.slug}/"`);
    const article = study(card);
    const masked = "Timing was not independently verified.";
    const exposed = "No masked trial reported.";
    expect(article).toContain(card.method.masked ? masked : exposed);
    expect(article).not.toContain(card.method.masked ? exposed : masked);
    expect(article.includes('class="st-forecasts"')).toBe(card.method.masked);
    expect(article).not.toContain("Forecasts were frozen before the outcomes were opened.");
  }
});

test("the three candidate studies distinguish published results from their proposed experiments", () => {
  for (const [slug, source, question] of [
    ["surface", "10.1111/jace.70654", "after seeing results"],
    ["acoustic", "10.1016/j.jct.2018.07.013", "ternary midpoint"],
    ["thermal-memory", "S1359431111000172", "visible signal"],
  ] as const) {
    const html = study(cards.find((c) => c.slug === slug)!);
    const comparison = html.match(/<aside class="st-prior".*?<\/aside>/s)?.[0];
    expect(comparison).toContain(source);
    expect(comparison).toContain(question);
    expect(comparison).toContain("NOVELTY_LOG.md");
  }
});

test("the public archive rejects mismatched scores and unpublished prediction paths", () => {
  const { score, prediction } = trial.find((t) => t.id === "surface/tension")!;
  expect(() => readNotebookRecord(score.path, prediction.sha256)).toThrow(/SHA-256 mismatch/);
  expect(() => readNotebookRecord(prediction.path, score.sha256)).toThrow(/SHA-256 mismatch/);
  for (const { prediction } of trial.filter((t) => t.prediction.lock)) {
    expect(() => readNotebookRecord(prediction.path)).toThrow(/No public notebook checksum/);
  }
  const files = reports();
  for (const card of cards) {
    if (card.interactive) expect(files.has(card.interactive.replace("docs/lab-notebook/", "notebook/files/"))).toBe(true);
  }
  for (const path of files.keys()) {
    expect(readNotebookRecord(path.slice("notebook/files/".length)).length).toBeGreaterThan(0);
  }
});

test("each trial links to its own public forecast or lock and its scored result", () => {
  const rendered = new Map<string, string>();
  for (const card of cards) {
    const page = study(card);
    checkForecastScopes(card.slug, page);
    for (const [, id, html] of page.matchAll(/<li data-trial="([^"]+)">([\s\S]*?)<\/li>/g)) {
      expect(rendered.has(id!)).toBe(false);
      rendered.set(id!, html!);
    }
  }
  expect(rendered.size).toBe(trial.length);
  for (const { id, prediction, score, score_kind } of trial) {
    const row = rendered.get(id)!;
    expect(row).toContain(`/docs/lab-notebook/${prediction.lock ?? prediction.path}"`);
    expect(row).toContain(`/docs/lab-notebook/${score.path}"`);
    expect(row).toContain(`Score ${score_kind}`);
    expect(row).toContain(`check_freezes.py --trial ${id}<`);
    if (prediction.lock) {
      expect(row).toContain("Digest only");
      expect(row).not.toContain(prediction.path);
    }
  }
});

test("dropping compounds or narrowing the temperature range cannot inherit the full-trial score", () => {
  const page = study(cards.find((c) => c.slug === "surface")!);
  const check = (html: string) => checkForecastScopes("surface", html);
  const fewer = page.replace(", plus ethanol with glycerol", "");
  expect(() => check(fewer)).toThrow("surface/tension: changed scope");
  expect(() => check(page.replace("294–328.15 K", "320–328.15 K"))).toThrow("changed scope");
  const post = fewer.replace('<p class="st-scope">', '<p class="st-scope">Post hoc · ');
  expect(() => check(post)).toThrow("cannot reuse");
  expect(() => check(post.replace(" data-score", ""))).toThrow("cannot reuse");
  expect(() => check(post.replace(/<a data-score [^>]*>Score summary<\/a>/, ""))).not.toThrow();
  expect(() => check(page.replace(/<li data-trial="surface\/tension">[\s\S]*?<\/li>/, ""))).toThrow("missing forecast scope");
  expect(() => check(page.replace("surface/scores.json", "surface/transfer_scores.json"))).toThrow("foreign score");
});

test("the published cooling table preserves the controls, unit conversion and reversal on reuse", () => {
  const source = "docs/lab-notebook/cooling-rate/study3.jsonl";
  const cases = readFileSync(join(import.meta.dir, "../..", source), "utf8").trim().split("\n")
    .map((line) => JSON.parse(line))
    .filter((row) => row.refinement === 1 && row.rest === 300 && row.freeze === 600);
  const page = study(cards.find((card) => card.slug === "cooling-rate")!);
  const rows: string[][] = [];
  new HTMLRewriter()
    .on('figure[aria-labelledby="chart-0"] tr', { element() { rows.push([]); } })
    .on('figure[aria-labelledby="chart-0"] tr > *', {
      element() { rows.at(-1)!.push(""); },
      text(chunk) {
        const row = rows.at(-1)!;
        row[row.length - 1] += chunk.text;
      },
    })
    .transform(page);
  expect(page).toContain(`/${source}"`);
  expect(rows[0]).toEqual(["", "PW05 − P05", "PW1 − P1", "PUF-PCM5.0 − PUF"]);
  expect(rows.slice(1).map((row) => row[0])).toEqual(["Use 1", "Use 2", "Use 3"]);
  for (const [column, name] of ["PW05", "PW1", "PUF-PCM5.0"].entries()) {
    const matches = cases.filter((row) => row.material === name);
    expect(matches).toHaveLength(1);
    const values = rows.slice(1).map((row) => Number(row[column + 1]!.replace("−", "-")));
    expect(values).toEqual(matches[0].foil.map((joules: number) => Number((joules / 1000).toFixed(2))));
  }
});

function tallyRows(html: string) {
  const rows: { tone: string; label: string; count: string; barLeft: string | null }[] = [];
  new HTMLRewriter()
    .on(".nb-chart.tally .ty", {
      element(el) {
        const tone = (el.getAttribute("class") ?? "").split(/\s+/).find((name) => name !== "ty") ?? "";
        rows.push({ tone, label: "", count: "", barLeft: null });
      },
    })
    .on(".nb-chart.tally .ty p > span", { text(t) { rows.at(-1)!.label += t.text; } })
    .on(".nb-chart.tally .ty p > b", { text(t) { rows.at(-1)!.count += t.text; } })
    .on(".nb-chart.tally .ty .tk s", {
      element(el) {
        rows.at(-1)!.barLeft = /left:([^;]+)/.exec(el.getAttribute("style") ?? "")?.[1] ?? "";
      },
    })
    .transform(html);
  return rows;
}

test("tally charts apply declared bars, draw track bar marks, and reject invalid thresholds", () => {
  const bySlug = (slug: string) => tallyRows(study(cards.find((c) => c.slug === slug)!));
  expect(bySlug("thermal-memory")).toEqual([
    { tone: "pass", label: "Survey, three papers", count: "130 of 135", barLeft: "75.000%" },
    { tone: "pass", label: "Transfer, three papers", count: "122 of 149", barLeft: "75.000%" },
    { tone: "part", label: "High pressure, 40–80 MPa", count: "76 of 117", barLeft: null },
  ]);
  expect(bySlug("phase").map((r) => [r.label, r.tone])).toEqual([
    ["Fan 2022 eutectics (primary)", "pass"],
    ["Zhou 2023 eutectics", "pass"],
    ["Sarı 2005 eutectics", "part"],
    ["Sarı 2004 eutectics", "part"],
    ["Ambient curve, liquid compositions", "pass"],
    ["Pressure, octanoic and myristic", "pass"],
    ["Pressure, lauric and myristic", "pass"],
  ]);
  expect(bySlug("thermal-memory-extension").map((r) => [r.label, r.tone, r.barLeft])).toEqual([
    ["Octadecane with decanoic or dodecanoic acid", "part", null],
    ["Butyl stearate with 1-tetradecanol", "pass", null],
    ["Octanol with decanol, scored separately", "neutral", null],
    ["C8 and C10 acids with alcohols", "neutral", null],
  ]);

  // Non-75% bars prove the threshold comes from item.bar rather than a hardcoded 0.75 cutoff.
  const custom = tallyRows(chart({
    kind: "tally",
    title: "Threshold controls",
    caption: "Synthetic",
    source: "synthetic",
    items: [
      { label: "Below 80% bar", hit: 76, total: 100, bar: 0.8 },
      { label: "At 80% bar", hit: 80, total: 100, bar: 0.8 },
      { label: "Above 50% bar", hit: 60, total: 100, bar: 0.5 },
      { label: "Zero on barred item", hit: 0, total: 20, bar: 0.5 },
      { label: "Empty barred item", hit: 0, total: 0, bar: 0.5 },
      { label: "Track at 80% bar", hit: 160, total: 200, bar: 0.8 },
    ],
  }, 0));
  expect(custom.map((r) => [r.label, r.tone, r.barLeft])).toEqual([
    ["Below 80% bar", "part", null],
    ["At 80% bar", "pass", null],
    ["Above 50% bar", "pass", null],
    ["Zero on barred item", "fail", null],
    ["Empty barred item", "neutral", null],
    ["Track at 80% bar", "pass", "80.000%"],
  ]);

  for (const bad of [0, -0.1, 1.05, Number.NaN]) {
    expect(() => chart({ kind: "tally", title: "Bad", caption: "Bad", source: "synthetic", items: [{ label: "x", hit: 1, total: 2, bar: bad }] }, 0))
      .toThrow("Invalid tally bar");
  }
  for (const [hit, total] of [[3, 2], [-1, 2], [0, Number.MAX_SAFE_INTEGER + 1], [1.5, 2]] as const) {
    expect(() => chart({ kind: "tally", title: "Bad", caption: "Bad", source: "synthetic", items: [{ label: "x", hit, total }] }, 0))
      .toThrow("Invalid tally count");
  }
});

test("unbarred tallies stay neutral even at high shares or zero controls", () => {
  const css = readFileSync(join(import.meta.dir, "../static/notebook.css"), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
  const neutralRule = /\.ty\.neutral\s*\{([^}]*)\}/.exec(css)?.[1] ?? "";
  expect(neutralRule).toMatch(/(?:^|;)\s*--k\s*:\s*var\(\s*--estimated\s*\)\s*(?:;|$)/);
  for (const slug of ["liquid-response", "ternary-response", "reversible-coating", "acoustic", "contact"]) {
    const rows = tallyRows(study(cards.find((c) => c.slug === slug)!));
    expect(rows.length).toBeGreaterThan(0);
    for (const row of rows) expect([slug, row.label, row.tone, row.barLeft]).toEqual([slug, row.label, "neutral", null]);
  }
});

test("post-hoc and unmasked tally charts cannot imply a pass bar while masked cards keep declared bars", () => {
  const coexistence = cards.find((c) => c.slug === "coexistence")!;
  expect(coexistence.tags).toContain("Post-hoc design");
  expect(tallyRows(study(coexistence))).toEqual([
    { tone: "neutral", label: "Selection scenarios", count: "120 of 120", barLeft: null },
    { tone: "neutral", label: "DSC-only inputs, ±0.75 K shift", count: "2 of 4", barLeft: null },
    { tone: "neutral", label: "Historical pure inputs, zero shift", count: "48 of 128", barLeft: null },
  ]);

  const probes = cards.find((c) => c.slug === "cooling-probes")!;
  expect(probes.method.masked).toBe(false);
  expect(tallyRows(study(probes)).every((r) => r.tone === "neutral" && r.barLeft === null)).toBe(true);
  const barredProbes = structuredClone(probes);
  const first = barredProbes.charts[0]!;
  if (first.kind !== "tally") throw Error("Expected tally chart on cooling-probes");
  first.items[0]!.bar = 0.5;
  expect(() => study(barredProbes)).toThrow("unmasked tally chart cannot carry a pass bar");

  // Cards with a post-hoc revision elsewhere still preserve their declared masked tally bars.
  const melting = cards.find((c) => c.slug === "melting")!;
  expect(melting.tags).toContain("Post-hoc design");
  expect(tallyRows(study(melting)).map((r) => [r.label, r.tone])).toEqual([
    ["Hexadecane, ideal", "part"],
    ["Hexadecane, UNIFAC", "pass"],
    ["Alcohol and acid, ideal", "pass"],
    ["Alcohol and acid, UNIFAC", "pass"],
    ["Three acids, ideal", "part"],
    ["Three acids, UNIFAC", "part"],
  ]);
});
