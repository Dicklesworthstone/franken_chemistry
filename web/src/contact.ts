/** Retrospective robot transfer, evaluated from the published score summaries.
 * Each trace contributes 1,000 readings. Within a condition all trials have equal weight. */
import { isDeepStrictEqual } from "node:util";
import { cards, chart, readNotebookRecord } from "./notebook";
import { keep } from "./html";
import { figure, icon, seg } from "./parts";
import { blob } from "./layout";

const models = {
  primary: "Calibrated sensor model",
  unchanged: "Unchanged reading",
  metal: "Metal response for all materials",
  nominal: "Nominal sensor",
  rough: "Rough property estimates",
  ideal: "Perfect contact",
};
const methods = Object.keys(models) as (keyof typeof models)[];
const samples = { M: 60, W: 90, CW: 90 };
const conditions = Object.keys(samples) as (keyof typeof samples)[];
const views = { all: "Pooled", M: "Metal", W: "Pine", CW: "Cold pine" };
type Condition = keyof typeof samples;
type Row = Record<keyof typeof models, { n: number; mae: number }> & { passes: boolean | null };
type Scores = Record<keyof typeof views, Row>;

export function contactLimit(key: Condition, row: Row) {
  // On wood the tighter of the two relative limits and the absolute limit applies.
  return key === "M" ? 0.5 : Math.min(0.5, 0.75 * Math.min(row.unchanged.mae, row.metal.mae));
}

export function contactDecision(scores: Scores) {
  const total = conditions.reduce((n, k) => n + samples[k], 0);
  if (!isDeepStrictEqual(Object.keys(scores).sort(), Object.keys(views).sort()) || scores.all.passes !== null)
    throw Error("Robot contact requires three conditions and a descriptive pool");
  for (const key of [...conditions, "all"] as const) {
    const row = scores[key];
    if (!isDeepStrictEqual(Object.keys(row).sort(), [...methods, "passes"].sort()))
      throw Error(`Unexpected forecasts for ${key}`);
    for (const method of methods) {
      const { n, mae } = row[method];
      if (n !== (key === "all" ? total : samples[key]) || !Number.isFinite(mae) || mae < 0)
        throw Error(`Invalid robot contact score for ${key}/${method}`);
    }
  }
  for (const method of methods) {
    const pooled = conditions.reduce((sum, k) => sum + samples[k] * scores[k][method].mae, 0) / total;
    // Check only summation roundoff here. Never apply this tolerance to a pass threshold.
    if (Math.abs(pooled - scores.all[method].mae) > 1e-12)
      throw Error(`Inconsistent pooled score for ${method}`);
  }
  const results = conditions.map(k => {
    const passed = scores[k].primary.mae <= contactLimit(k, scores[k]);
    if (passed !== scores[k].passes) throw Error(`Robot contact decision disagrees with archive for ${k}`);
    return passed;
  });
  return { passed: results.every(Boolean), total };
}

function archive() {
  const lock = readNotebookRecord("contact/original/frozen.sha256").toString().trimEnd().split("\n");
  function frozen(file: string) {
    const rows = lock.filter(line => line.endsWith("  " + file));
    if (rows.length !== 1 || !/^[a-f0-9]{64}  /.test(rows[0]!)) throw Error("Missing or ambiguous robot lock for " + file);
    return rows[0]!.slice(0, 64);
  }
  readNotebookRecord("contact/precontact.md", frozen("precontact.md"));
  const report = JSON.parse(readNotebookRecord("contact/robot.json").toString());
  const fit = JSON.parse(readNotebookRecord("contact/fit.json", frozen("fit.json")).toString());
  if (report.colour !== "Estimated" || report.admitted !== false || !isDeepStrictEqual(report.grants, []) ||
      report.forecast_sha256 !== frozen("quarantine/blind.json") ||
      report.matches_frozen_bytes !== true || !isDeepStrictEqual(report.calibration, fit) ||
      fit.sources.length !== 30 || new Set(fit.sources).size !== 30)
    throw Error("Unexpected robot calibration or evidence status");
  const scores: Scores = report.scores;
  return { scores, ...contactDecision(scores) };
}

/** Check the bars and their copyable table after page generation. */
export function checkContactChart(html: string) {
  const { scores } = archive();
  const card = cards.find(card => card.slug === "contact")!;
  const first = card.charts[0]!;
  if (first.kind !== "grouped" || first.source !== "docs/lab-notebook/contact/robot.json#scores")
    throw Error("Missing contact comparison");
  const expected = chart({
    ...first, unit: "K", categories: ["Aluminum (60)", "Ambient pine (90)", "Cold pine (90)"],
    series: methods.map(m => ({
      label: models[m], values: conditions.map(k => Number(scores[k][m].mae.toFixed(3))),
    })),
  }, 0);
  if (card.headline.value !== scores.all.primary.mae.toFixed(3) + " K" || !html.includes(keep(expected)))
    throw Error("Published contact comparison differs from the archived results");
}

export function nulls() {
  const { scores, passed, total } = archive();
  const keys = ["all", ...conditions] as const;
  const max = Math.ceil(Math.max(...keys.flatMap(k => methods.map(m => scores[k][m].mae)), 0.5));
  const panels = keys.map(key => {
    const row = scores[key];
    const limit = key === "all" ? null : contactLimit(key, row);
    const caption = limit === null
      ? `The pooled average summarizes ${total} contacts. The model ${passed ? "met" : "missed"} the transfer test, which checks each condition separately.`
      : `${views[key]} · ${row.primary.n} contacts. The model ${row.passes ? "met" : "missed"} the ${limit.toFixed(3)} K limit${key === "M" ? "." : " after comparison with both controls."}`;
    const bars = methods.map(m => {
      const value = row[m].mae;
      const tone = m === "primary" ? ((row.passes ?? passed) ? "pass" : "fail") :
        (m === "metal" || m === "unchanged") ? "control" : "neutral";
      return `<div class="hb ${tone}" data-method="${m}"><p><span>${models[m]}</span><b>${value.toFixed(3)} K</b></p><span class="tk"><i style="left:0;width:${100 * value / max}%"></i>${limit === null ? "" : `<s style="left:${100 * limit / max}%" aria-hidden="true"></s>`}</span></div>`;
    }).join("");
    return `<div class="nl-panel" data-condition="${key}"><div class="nl-bars">${bars}</div><p class="nl-take">${caption}</p></div>`;
  }).join("");
  return figure({
    name: "nulls",
    todo: "Compare the forecast with both controls",
    kind: "live",
    body: `<div class="nl"><div class="nl-steps"><p class="nl-step on"><b>Mean absolute error</b> · 1,000 readings per contact</p><button type="button" class="btn sm go" data-reveal aria-expanded="false" aria-controls="contact-scores">Show scores${icon("right")}</button></div>
${seg("contacts", "Contact condition", keys.map(k => [k, views[k]]), "all")}
<div id="contact-scores" aria-live="polite">${panels}</div>
<p class="ch-th">At most 0.5 K in each condition. On both pine tests the error must also be at least 25% below each control. The dashed line shows the applicable limit.</p></div>`,
    note: `One session, 30 metal contacts for calibration and ${total} for testing. Analyst-reported masking. [Study](/notebook/contact/) · [Scoring rule](${blob("docs/lab-notebook/contact/precontact.md")})`,
  });
}
