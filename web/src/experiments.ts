/** What changes if we take different measurements? Only public, checksummed simulations enter here. */
import { blob } from "./layout";
import { batchTools } from "./batch";
import { CATALOG_PATH } from "./catalog";
import { SCAN_PATH } from "./scan-model";
import { FOAM_PATH } from "./foam-decision";
import { icon, title } from "./parts";
import { checkPlates, plateExercise, type Plates } from "./plate";
import { checkJointHeat, heatExercise, type JointHeat } from "./joint-heat";
import { checkPulls, pullExercise, type Pulls } from "./pull";
import { escape } from "./html";
import { outward } from "./figures/shared";
import { channelLabel, probeReader, type ProbeModel } from "./probe-fit";

type Reader = (path: string) => Buffer;

function parseRecord<T>(raw: string | undefined, source: string): T {
  if (!raw) throw Error(`Missing record in ${source}`);
  try {
    return JSON.parse(raw);
  } catch (cause) {
    throw Error(`Invalid JSON in ${source}`, { cause });
  }
}

type Contact = {
  trace: { time_s: number; probe_center_K: number; cell_scale_unresolved: boolean }[];
  after_rest_face_K: number;
  rest_unresolved: boolean;
};
type Grid = {
  base_test: { cells: number };
  study: { error_K: number };
  cases: { contacts: Contact[]; uniform_index: number; gain_J_m2: number[]; face_resistance_m2K_W: number }[];
  uniform: { contacts: Contact[]; freeze_s: number }[];
};

function temperatures(contacts: Contact[]) {
  return contacts.slice(0, 2).flatMap((contact) => {
    const usable = contact.trace.filter((t) => !t.cell_scale_unresolved);
    if (usable.map((t) => t.time_s).join() !== "10,60,300" || contact.rest_unresolved)
      throw Error("Unexpected probe schedule");
    return [...usable.map((t) => t.probe_center_K), contact.after_rest_face_K];
  });
}

function histories(grid: Grid, cells: number) {
  if (grid.base_test.cells !== cells || grid.study.error_K !== 0.01 || grid.cases.length !== 132)
    throw Error("Unexpected probe grid");
  return grid.cases.map((c) => {
    const control = grid.uniform[c.uniform_index];
    if (!control || !Number.isFinite(control.freeze_s)) throw Error("Missing uniform control");
    const readings = [...temperatures(c.contacts), ...temperatures(control.contacts)];
    const gain = c.gain_J_m2[2];
    if (readings.length !== 16 || !readings.every(Number.isFinite) || gain === undefined || !Number.isFinite(gain))
      throw Error("Incomplete contact history");
    return { readings, gain, resistance: c.face_resistance_m2K_W, freezing: control.freeze_s };
  });
}

const schedules = [
  { name: "Probe only", slots: [0, 1, 2], detail: "Probe centers at 10, 60 and 300 s during contact one." },
  { name: "Probe + rest", slots: [1, 3], detail: "Probe centers at 60 s and both foam surfaces after the 300 s rest." },
  { name: "Full set", slots: [0, 1, 2, 3, 4, 5, 6, 7], detail: "All three probe times and the rest surface on each of two contacts." },
];

type Range = {
  gain_range_J_m2: [number, number];
  last_use: "positive" | "nonpositive" | "ambiguous";
};
type Sample = { use: number; channel: string; time_s: number };
type Comparison = {
  samples: Sample[];
  fixed_offset_K: number;
  lost: number[];
  cases: { index: number; points: Range; between: Range }[];
};
type Plan = {
  case_indices: number[];
  minimum_gain_J_m2: number;
  maximum_gain_J_m2: number;
  last_use: Range["last_use"];
  between: Range;
  opposite_pairs: number;
  indistinguishable_pairs: number;
  sign_changes: number[];
  samples: Sample[];
};
type Reading = { candidate_K: number; uniform_K: number };
type ProbePlans = {
  replay: ProbeModel;
  colour: "Estimated"; admitted: false; grants: [];
  cases: { index: number; readings: [Reading, Reading]; probe: Plan; rest: Plan }[];
  error_K: number;
  schedules: { free: Comparison; stable: Comparison }[];
};

function planReadings(records: string[], path: string): ProbePlans {
  // Pass the very same checksum-verified bytes used by the cross-grid comparison.
  const run = Bun.spawnSync(["python3", "-IB", "-Werror", "probe_plans.py"], {
    cwd: import.meta.dir, stdin: Buffer.from(records.slice(3, 5).join("\n")), timeout: 30_000,
  });
  if (run.exitCode !== 0) throw Error(`Probe planning failed for ${path}:4-5 (exit ${run.exitCode}): ${run.stderr}`);
  const result = parseRecord<ProbePlans>(run.stdout.toString(), path);
  if (result.colour !== "Estimated" || result.admitted !== false || result.grants.length || result.error_K !== 0.01 ||
      result.schedules.length !== 3 ||
      result.cases.length !== 132 || result.cases.some((row, i) => row.index !== i))
    throw Error("Unexpected probe planner scope");
  for (const [i, schedule] of result.schedules.entries()) {
    if (schedule.free.fixed_offset_K !== 0 || schedule.stable.fixed_offset_K !== 0.008)
      throw Error("Recheck thermometer assumptions");
    for (const comparison of [schedule.free, schedule.stable]) {
      if (comparison.samples.length !== [3, 5, 8][i] || comparison.cases.length !== result.cases.length ||
          comparison.cases.some((row, k) => row.index !== k))
        throw Error("Unexpected resistance comparison");
    }
  }
  const replay = result.replay;
  if (replay.protocol.specimen !== "PUF-PCM5.0" || replay.protocol.profile !== "loaded-front" ||
      replay.protocol.pressure_Pa !== 50_000 || replay.protocol.contact_s !== 300 || replay.protocol.rest_s !== 300 ||
      replay.pairs.length !== 120 || replay.resistance_m2K_W.length !== result.cases.length ||
      JSON.stringify(replay.channels) !== JSON.stringify(result.schedules[2]!.free.samples))
    throw Error("Recheck the 50 kPa input and thermometers");
  probeReader(replay);
  return result;
}

function compareProbes(read: Reader) {
  const path = "cooling-rate/probe.jsonl";
  const records = read(path).toString().trimEnd().split("\n");
  const base = histories(parseRecord<Grid>(records[3], `${path}:4`), 24);
  const fine = histories(parseRecord<Grid>(records[4], `${path}:5`), 48);
  const error_K = 0.01;
  const comparisons = schedules.map(({ name, slots, detail }) => {
    // A single base case must match both articles at every selected time. Never match on gain.
    const paired = slots.flatMap((i) => [i, i + 8]);
    const cases = fine.map(({ readings, gain, resistance }, index) => {
      const matches = base.filter((b) => paired.every((i) => Math.abs(b.readings[i]! - readings[i]!) <= error_K));
      if (!matches.length) throw Error(`No compatible history for case ${index}`);
      const gains = matches.map((b) => b.gain);
      const low = Math.min(...gains), high = Math.max(...gains);
      const outcome = low <= 0 && high > 0 ? "ambiguous" : (low > 0) === (gain > 0) ? "correct" : "wrong";
      return { index, resistance, outcome, matches: matches.length, outside: gain < low || gain > high };
    });
    return {
      name, detail, readings: paired.length, cases,
      correct: cases.filter((c) => c.outcome === "correct").length,
      ambiguous: cases.filter((c) => c.outcome === "ambiguous").length,
      wrong: cases.filter((c) => c.outcome === "wrong").length,
      outside: cases.filter((c) => c.outside).length,
    };
  });
  function exampleCase(index: number) {
    const item = fine[index];
    if (!item || item.readings[1] === undefined || item.readings[3] === undefined)
      throw Error(`Incomplete probe example ${index}`);
    return { index, freezing_s: item.freezing, probe_60s_K: item.readings[1], rested_K: item.readings[3], third_gain_J_m2: item.gain };
  }
  const example = [exampleCase(49), exampleCase(51)] as const;
  const plans = planReadings(records, path);
  return { path, records: [4, 5], error_K, resistanceUnit: "m² K/W", comparisons, example, plans };
}

type Layer = {
  model: string; initial: boolean; off: boolean;
  body_share: number | number[]; skin_share: number | number[];
};

function coatingScreen(read: Reader, program: "redistribute" | "warm") {
  const path = `coating-mechanics/${program}.json`;
  const rows = parseRecord<Layer[]>(read(path).toString(), path);
  const layered = rows.filter((r) => r.model === "layered");
  const atTwoHours = (value: number | number[]) => {
    const share = Array.isArray(value) ? value[3] : value;
    if (share === undefined || !Number.isFinite(share) || share < 0) throw Error(`Missing strand fraction in ${path}`);
    return share;
  };
  const points = layered.filter((r) => r.initial && r.off).map((r) => ({
    body: atTwoHours(r.body_share), skin: atTwoHours(r.skin_share),
  }));
  const retained = points.filter((p) => p.body >= 0.1);
  if (!retained.length || points.some((p) => p.body > 0.25 || p.skin > 0.6))
    throw Error(`Recheck coating plot scale for ${path}`);
  return {
    path, name: program === "warm" ? "Warm recovery" : "Mass split",
    total: layered.length, points, retained: retained.length,
    bestSkin: Math.max(...retained.map((p) => p.skin)), both: retained.filter((p) => p.skin >= 0.5).length,
  };
}

// Aggregate and per-panel design calculations from ROUTE_PRESSURE.md and BATH.md. No measured density or heat capacity rows.
const precision = [
  { density: 0, capacity: 0, separated: 744 },
  { density: 0.04, capacity: 0, separated: 4 },
  { density: 0.05, capacity: 0, separated: 0 },
  { density: 0.005, capacity: 0.01, separated: 104 },
];
const pressurePanels = [
  { panel: "Cyclohexane, 313.15 K", total: 504, sharedOnly: 504, r005: 0, r004: 0, r0005Cp001: 55 },
  { panel: "1-Hexene, 293.15 K", total: 60, sharedOnly: 60, r005: 0, r004: 0, r0005Cp001: 27 },
  { panel: "1-Hexene, 313.15 K", total: 60, sharedOnly: 60, r005: 0, r004: 0, r0005Cp001: 0 },
  { panel: "1-Hexene, paired baths", total: 120, sharedOnly: 120, r005: 0, r004: 4, r0005Cp001: 22 },
];
for (const [field, expected] of [
  ["total", 744], ["sharedOnly", 744], ["r004", 4], ["r005", 0], ["r0005Cp001", 104],
] as const) {
  if (pressurePanels.reduce((sum, row) => sum + row[field], 0) !== expected)
    throw Error(`Pressure panel sum mismatch for ${field}`);
}

export function plateCases() {
  const run = Bun.spawnSync(["python3", "-IB", "-Werror", "plate_cases.py"], { cwd: import.meta.dir, timeout: 30_000 });
  if (run.exitCode !== 0) throw Error("Synthetic plate comparison failed: " + run.stderr);
  return checkPlates(parseRecord<Plates>(run.stdout.toString(), "plate_cases.py"));
}

export function heatCases() {
  const run = Bun.spawnSync(["python3", "-IB", "-Werror", "joint_heat_cases.py"], { cwd: import.meta.dir, timeout: 30_000 });
  if (run.exitCode !== 0) throw Error("Synthetic heat comparison failed: " + run.stderr);
  const cases = parseRecord<JointHeat>(run.stdout.toString(), "joint_heat_cases.py");
  return checkJointHeat(cases, Bun.SHA256.hash(JSON.stringify(cases), "hex"));
}

export function pullCases() {
  const run = Bun.spawnSync(["python3", "-IB", "-Werror", "pull_cases.py"], { cwd: import.meta.dir, timeout: 30_000 });
  if (run.exitCode !== 0) throw Error("Synthetic pull-off comparison failed: " + run.stderr);
  return checkPulls(parseRecord<Pulls>(run.stdout.toString(), "pull_cases.py"));
}

export function experimentData(read: Reader) {
  return {
    scope: "Estimated. Simulated foam and coating cases, synthetic plate, heat and pull-off comparisons, plus post-reveal pressure sensitivity. No measured outcomes.",
    foam: compareProbes(read),
    plate: plateCases(),
    heat: heatCases(),
    pulls: pullCases(),
    coatings: [coatingScreen(read, "redistribute"), coatingScreen(read, "warm")],
    pressure: { source: "ROUTE_PRESSURE.md", sharedOffset_kg_m3: 0.65, densityUnit: "kg/m³", capacityUnit: "J/(mol·K)", total: 744, precision, panels: pressurePanels },
  };
}

type Data = ReturnType<typeof experimentData>;


function selector(name: string, legend: string, options: { name: string; body: string }[]) {
  return `<fieldset class="rn-lab${options.length === 2 ? " rn-duo" : ""}"><legend>${legend}</legend>
    ${options.map(({name: label, body}, i) => {
      const id = `${name}-${i}`;
      return `<input class="sr" type="radio" name="${name}" id="${id}" aria-controls="${id}-view"${i === 0 ? " checked" : ""}><label for="${id}">${label}</label>
      <div class="rn-view" id="${id}-view">${body}</div>`;
    }).join("")}</fieldset>`;
}

function probeChart(foam: Data["foam"]) {
  return selector("schedule", "Choose the readings", foam.comparisons.map((s) => {
    const rows = Array.from(new Set(s.cases.map((c) => c.resistance))).sort((a, b) => a - b);
    if (rows.length !== 11 || s.wrong) throw Error("Revisit probe chart and legend");
    const dots = rows.map((r, y) => {
      const group = s.cases.filter((c) => c.resistance === r);
      if (group.length !== 12) throw Error("Unexpected resistance group");
      return `<g transform="translate(0 ${16 + y * 18})"><text x="0" y="4">${r.toFixed(3)}</text>${group.map((c, i) =>
        `<circle class="${c.outcome}" cx="${66 + i * 24}" r="5.4"/>`).join("")}</g>`;
    }).join("");
    return { name: s.name, body: `<p class="rn-score"><strong>${s.correct}</strong> / ${s.cases.length} correct calls</p>
      <p>${s.readings} temperatures · ${s.detail}</p>
      <svg viewBox="0 0 344 208" class="rn-dots" role="img" aria-label="${s.correct} filled dots for correct calls, ${s.ambiguous} open dots for ambiguous cases. Rows group cases by contact resistance.">${dots}</svg>
      <p class="rn-key">● ${s.correct} correct &nbsp; ○ ${s.ambiguous} unclear &nbsp; ${s.wrong} wrong</p>
      <p class="rn-fine">Each dot is one simulation. Rows show contact resistance on the filled face in m² K/W. In ${s.outside} cases the heat difference fell outside the range of the matching simulations.</p>` };
  }));
}

function planStage(plan: Plan, reading: Reading) {
  const { opposite_pairs: pairs, indistinguishable_pairs: overlap, samples, last_use: sign } = plan;
  const next = samples[0];
  // The text below is specific to the possible next steps on these two grids.
  if (samples.length > 1 || (next && (next.use !== 1 || next.channel !== "rest_face" || next.time_s !== 300))
      || (pairs > overlap) !== Boolean(next) || (pairs > 0) !== (sign === "ambiguous"))
    throw Error("Revisit the measurement choices for this probe plan");
  const lost = sign !== "ambiguous" && plan.between.last_use === "ambiguous";
  const action = lost ? "Both outcomes fit between sampled points" : next ? "Read both surfaces after the rest" : sign === "ambiguous"
    ? "Measure third-contact heat directly" : sign === "positive"
      ? "All matches favor the layered foam" : "No match favors the layered foam";
  const detail = lost ? `The sampled cases alone suggest ${sign === "positive" ? "a gain" : "no gain"}. Measure contact resistance and third-contact heat.`
    : pairs === 0 ? "The sign holds between sampled points too. A physical test still needs heat measurements."
    : next ? `This reading can distinguish ${pairs - overlap} of ${pairs} opposing pairs.`
      : `All ${pairs} opposing pairs overlap on the remaining readings.`;
  return {
    temperatures: `${reading.candidate_K.toFixed(3)} K layered · ${reading.uniform_K.toFixed(3)} K uniform`,
    count: plan.case_indices.length, action, detail,
    flips: plan.sign_changes.length ? `Grid refinement reverses the sign in cases ${plan.sign_changes.join(", ")}.` : "",
  };
}

function gainBar(range: Range) {
  const [lo, hi] = range.gain_range_J_m2;
  if (!(-80 <= lo && lo <= hi && hi <= 80) ||
      range.last_use !== (lo > 0 ? "positive" : hi <= 0 ? "nonpositive" : "ambiguous"))
    throw Error("Recheck the heat scale and sign");
  const span = outward(lo, hi, 2).split("–")
    .map(s => (Number(s) > 0 ? "+" : "") + s.replace("-", "−")).join(" to ");
  const label = range.last_use === "ambiguous" ? "Undecided" : range.last_use === "positive" ? "Layered wins" : "No gain";
  return { low: +(lo + 80).toFixed(5), high: +(hi + 80).toFixed(5), label, span };
}

function gainsFor(plans: ProbePlans, index: number) {
  return plans.schedules.flatMap(({ free, stable }) => [free, stable].flatMap((comparison) => {
    const { points, between } = comparison.cases[index]!;
    return [points, between].map(range => {
      const { low, high, label, span } = gainBar(range);
      return [low, high, label, span];
    });
  }));
}

function resistanceChart(plans: ProbePlans, index: number) {
  const scheduleText = [
    "Read both probes at 60 s on contact one, both surfaces after the 300 s rest and both probes at 300 s on contact two.",
    "Keep those three pairs. Add probe readings at 10 s on contact one and 60 s on contact two.",
    "Read both probes at 10, 60 and 300 s on each contact, plus both surfaces after each rest.",
  ];
  const tabs = selector("pairs", `Case <span data-current>${index}</span> · Choose a schedule`, plans.schedules.map(({free, stable}, i) => {
    const groups = [free, stable].map((comparison, j) => {
      const {points, between} = comparison.cases[index]!;
      const resolved = comparison.cases.filter(c => c.between.last_use !== "ambiguous").length;
      const bands = [points, between].map((range, k) => {
        const bar = gainBar(range);
        return `<div data-band>
          <p>${k ? "With interpolation" : "Sampled only"} <strong data-call>${bar.label}</strong></p>
          <svg viewBox="0 0 160 9" aria-hidden="true">
            <path d="M0 4.5H160" stroke="var(--line-2)"/>
            <line x1="${bar.low}" x2="${bar.high}" y1="4.5" y2="4.5" stroke-width="4"/>
            <path d="M80 0V9" stroke="white" stroke-width=".7"/>
          </svg>
          <span data-span>${bar.span}</span> J/m²
        </div>`;
      }).join("");
      return `<div class="rn-bands"><h4>${j ? "Stable offset" : "Freely varying error"}</h4>${bands}
        <p class="rn-fine">${resolved} / ${comparison.cases.length} clear after interpolation. ${comparison.lost.length} sampled calls become uncertain.</p></div>`;
    }).join("");
    return { name: `${free.samples.length} pairs`, body: `<p>${scheduleText[i]}</p>${groups}` };
  }));
  return `<div class="rn-split rn-resistance">
    <div class="rn-copy">
      <p class="kick small">Third contact · Estimated</p>
      <h3 class="d3">What happens between samples?</h3>
      <p>We simulated eleven values of contact resistance. Between each pair of neighboring values we let temperature and heat vary linearly, keeping the material and freezing time fixed.</p>
      <p>Each bar spans the smallest to largest estimated gain over the uniform foam on contact three. The white mark is zero. A bar entirely to its right favors the layered foam.</p>
      <div class="rn-pick" hidden data-pagefind-ignore>
        <button type="button" data-case="39">Case 39</button>
        <button type="button" data-case="48">Case 48</button>
        <button type="button" data-case="97">Case 97</button>
      </div>
      <p>In case 39, stable offsets favor the layered foam at sampled points. Between them a loss is possible even with eight pairs. Switching from three pairs to five settles case 48 with freely varying errors and case 97 with stable offsets.</p>
      <details><summary>What changes when the sensors stay stable?</summary>
        <p>Both scenarios allow ±0.010 K per reading. A freely varying error can use that whole allowance each time. With a stable offset, each instrument keeps a bias within ±0.008 K and the remaining error stays within ±0.002 K per reading.</p>
        <p>We chose the five pairs after seeing these simulations. They give the same signs as eight on these 132 cases, sometimes with wider ranges. The bars omit interpolation error. Check calibration across contacts, measure resistance under load and compare the heat absorbed by both foams.</p>
        <a href="${blob("docs/delivery/BD-554/README.md")}#can-a-resistance-between-two-simulated-points-reverse-the-answer">Replay the comparison${icon("out")}</a>
      </details>
    </div>
    ${tabs}
  </div>`;
}

function readingForm(plans: ProbePlans, initial: number) {
  const { channels, grids } = plans.replay;
  const presets = plans.schedules.map(s => s.free.samples.map(k =>
    channels.findIndex(c => c.use === k.use && c.channel === k.channel && c.time_s === k.time_s)));
  const rows = channels.map((key, i) => {
    const label = channelLabel(key);
    const pair = grids[1].pairs_K[i]![initial]!;
    return `<div class="rn-sample">
      <label><input type="checkbox" ${presets[0]!.includes(i) ? "checked" : ""}>${label}</label>
      ${pair.map((v, j) => `<label>${j ? "Uniform" : "Layered"} (K)
        <input type="text" inputmode="decimal" autocomplete="off" spellcheck="false" value="${v}"
          aria-label="${label}, ${j ? "uniform" : "layered"} in K"></label>`).join("")}
    </div>`;
  }).join("");
  return `<details id="probe-reader" class="rn-live" hidden data-pagefind-ignore
      data-preset="${JSON.stringify(presets)}" data-model="${escape(JSON.stringify(plans.replay))}">
    <summary>Try your own paired temperatures</summary>
    <p>Use the same 50 kPa setup as the simulations above. Each contact and each rest lasts 300 s.
      Choose pairs from the two earlier uses. Read the probe center during contact and the foam face
      during rest. Calculations stay in this tab.</p>
    <div class="rn-live-grid">
      <div class="rn-readings">
        <div class="rn-pick" aria-label="Reading examples" role="group">
          <button type="button" data-load>Load case ${initial}</button>
          <button type="button" data-clear>Clear readings</button>
        </div>
        <div class="rn-pick" aria-label="Reading schedules" role="group">
          ${presets.map((list, i) => `<button type="button" data-schedule="${i}">Use ${list.length} pairs</button>`).join("")}
        </div>
        <a class="rn-jump" href="#probe-answer">Jump to the estimate${icon("down")}</a>
        ${rows}
        <p class="rn-fine">Use decimal kelvin. The long example values keep the simulation’s precision.
          Unchecked pairs stay out of the calculation and the downloads.</p>
        <fieldset class="rn-face">
          <legend>Layered face resistance (optional)</legend>
          <p class="rn-fine">If you measured the contact between the probe and the layered foam
            under load, enter its limits in m² K/W. Use one range within 0.030 to 0.040 for all three
            contacts. The uniform foam stays at 0.005. Leave both fields blank to use the temperatures alone.</p>
          <div>
            <label>Lower limit (m² K/W)<input type="text" inputmode="decimal" autocomplete="off" data-face-low></label>
            <label>Upper limit (m² K/W)<input type="text" inputmode="decimal" autocomplete="off" data-face-high></label>
          </div>
          <div class="rn-pick" role="group" aria-label="Try face resistances">
            <button type="button" data-face-example="0.0329 0.0331">Try 0.0329–0.0331</button>
            <button type="button" data-face-example="0.0335 0.0335">Try 0.0335</button>
            <button type="button" data-face-example="">Clear limits</button>
          </div>
          <p class="rn-fine">Try both examples on case 39. At 0.0335 the result depends on the join
            inside the foam, even with the face resistance fixed.</p>
        </fieldset>
      </div>
      <div class="rn-answer" id="probe-answer" tabindex="-1">
        <h3>Extra heat on contact three</h3>
        <p class="rn-fine">Layered minus uniform, in J/m². A positive gain favors the layered foam.</p>
        <div role="status" aria-live="polite" aria-atomic="true">
          <p class="kick small" data-reading-source></p>
          <p data-probe-message></p>
        </div>
        <div data-probe-results hidden>
          ${["Free error", "Stable offsets"].map((name, i) => `<div class="rn-fit" data-error="${i ? "stable" : "free"}">
            <strong>${name}</strong>
            <p class="rn-fine">${i ? "Each sensor keeps its own offset within ±0.008 K, with ±0.002 K left per reading." :
              "Each reading can vary by ±0.010 K in either direction."}</p>
            ${["Sampled only", "With interpolation"].map((label, j) => `<div data-model-fit="${j ? "between" : "points"}">
                <span>${label}</span><strong></strong><span data-limits></span></div>`).join("")}
            <div data-restricted hidden>
              <div data-model-fit="conditioned"><span>Interpolation with face limits</span><strong></strong><span data-limits></span></div>
              <div class="rn-fine" data-joins></div>
            </div>
            <details><summary>What sets these limits?</summary><div data-witness></div></details>
          </div>`).join("")}
          <details class="rn-heat-check" data-heat-panel>
            <summary>Do both heat totals fit?</summary>
            <p class="rn-fine">A correct winner can hide two wrong amounts. Compare the signed heat
              each foam took in through its front face over the third contact. Apply the meter gain
              first. This check uses your current temperatures and any face limits.</p>
            <fieldset class="rn-face">
              <legend>Third contact · J/m²</legend>
              <div>
                <label>Layered heat<input type="text" inputmode="decimal" autocomplete="off" data-heat="layered"></label>
                <label>Uniform heat<input type="text" inputmode="decimal" autocomplete="off" data-heat="uniform"></label>
                <label>Separate error ±<input type="text" inputmode="decimal" autocomplete="off" data-heat="separate"></label>
                <label>Common error ±<input type="text" inputmode="decimal" autocomplete="off" data-heat="common"></label>
              </div>
              <p class="rn-fine">Use simultaneous error limits in J/m². Each article can have its own
                error up to the separate limit. Only a shared meter offset cancels from the difference.</p>
            </fieldset>
            <div class="rn-pick" role="group" aria-label="Heat examples">
              <button type="button" data-heat-example="0">Try case 39 heats</button>
              <button type="button" data-heat-example="1000">Try both +1,000</button>
              <button type="button" data-heat-clear>Clear heats</button>
            </div>
            <div role="status" aria-live="polite" aria-atomic="true" data-heat-status></div>
            <p class="rn-fine">Retrospective check only. The examples change the heat fields alone.
              Save comparison includes the check. Save readings keeps only the early inputs.
              <a href="${blob("docs/delivery/BD-554/PROBE_HEAT.md")}">Check raw flux records in Python${icon("out")}</a></p>
          </details>
          <div class="rn-pick">
            <button type="button" data-save-readings>Save readings</button>
            <button type="button" data-save-probe>Save comparison</button>
          </div>
        </div>
        <p class="rn-fine">Each grid needs a whole history that fits both foams. Both grids contribute
          heat estimates at each match. The sampled and unrestricted interpolated rows use temperatures
          alone. The interpolation error is unknown. Check sensor drift and
          measure both third-contact heats before drawing conclusions about a physical sample.</p>
        <details><summary>Replay the saved readings in Python</summary>
          <p>Save the readings in the project folder. Run this command there to compare the same
            schedules and calibration assumptions. The file includes any face limits you entered.
            Look for <code>conditioned</code> and <code>conditioned_free_error</code> for those results.</p>
          <p><code>python3 -IB docs/delivery/BD-554/probe_replay.py --readings probe-readings.json --offset-K 0.008 --between --both</code></p>
          <a href="${blob("docs/delivery/BD-554/README.md")}#does-thermometer-stability-change-the-foam-experiment">Read the experiment notes${icon("out")}</a>
        </details>
        <a class="rn-jump" href="#probe-reader">Back to readings</a>
      </div>
    </div>
  </details>`;
}

function planner(foam: Data["foam"]) {
  const rows = foam.plans.cases;
  const clear = (step: "probe" | "rest", gaps = false) =>
    rows.filter((r) => (gaps ? r[step].between : r[step]).last_use !== "ambiguous").length;
  const views = rows.map((r) => [planStage(r.probe, r.readings[0]), planStage(r.rest, r.readings[1])]);
  const initial = 39;
  const options = views.map((stages, i) =>
    `<option value="${i}" data-stages="${escape(JSON.stringify(stages))}" data-bands="${escape(JSON.stringify(gainsFor(foam.plans, i)))}"${i === initial ? " selected" : ""}>Case ${i}</option>`);
  return `<section id="probe-plan" aria-labelledby="probe-plan-title">
    <p class="kick small">Cooling foam · Estimated</p>
    <h2 class="d3" id="probe-plan-title">Would one more reading help?</h2>
    <p>The dots above use the coarser grid. Here we keep both heat predictions if a case fits on either grid. At the sampled resistances, the probes give a clear answer for ${clear("probe")} of ${rows.length} cases. Adding the surface readings after the rest brings that to ${clear("rest")}. Allowing resistances between samples reduces those counts to ${clear("probe", true)} and ${clear("rest", true)}.</p>
    <div class="rn-pick" hidden data-pagefind-ignore>
      <label for="probe-case">Simulated readings</label><select id="probe-case">${options.join("")}</select>
      <button type="button" data-case="36">Rest resolves it</button>
      <button type="button" data-case="26">Sampled points mislead</button>
      <button type="button" data-case="49">Fast freezing</button>
      <button type="button" data-case="51">Slow freezing</button>
    </div>
    <div aria-live="polite" aria-atomic="true">
      <h3>Case <span data-current>${initial}</span> · Matches at sampled resistances</h3>
      <div class="rn-stages">${views[initial]!.map((s, i) => `<div data-stage>
        <p>${i ? "2 · Add the surface readings after 300 s of rest" : "1 · Read both probes at 60 s"}</p>
        <p class="rn-fine" data-field="temperatures">${s.temperatures}</p>
        <p class="rn-score"><strong data-field="count">${s.count}</strong> / ${rows.length} still fit</p>
        <meter aria-label="Matching simulations" min="0" max="${rows.length}" value="${s.count}"></meter>
        <strong data-field="action">${s.action}</strong>
        <p data-field="detail">${s.detail}</p>
        <p class="rn-fine" data-field="flips">${s.flips}</p>
      </div>`).join("")}</div>
    </div>
    <details><summary>What counts as an opposing pair at the sampled resistances?</summary>
      <p>We compare a case where the layered foam wins with one where it does not. A case that changes sign between grids counts on both sides. A pair overlaps if both histories could give the same future readings within ±${foam.error_K} K per thermometer. Each history must stay on one grid throughout.</p>
      <p>We match the unrounded simulated readings on both foams. The planner chooses the fewest remaining paired readings that preserve all available distinctions. It never uses third-contact temperatures. These simulations cannot establish how a real foam performs.</p>
    </details>
    ${resistanceChart(foam.plans, initial)}
    ${readingForm(foam.plans, initial)}
  </section>`;
}

function coatingChart(screens: Data["coatings"]) {
  return selector("coating-test", "Choose a simulation series", screens.map((s) => {
    // Plot fractions in [0,.25] × [0,.60], with the joint threshold at (.10,.50).
    const dots = s.points.map((p) =>
      `<circle cx="${(34 + 1200 * p.body).toFixed(2)}" cy="${(226 - 320 * p.skin).toFixed(2)}" r="3" />`).join("");
    return { name: s.name, body: `<p class="rn-score"><strong>${s.both}</strong> / ${s.total} passed both</p>
      <svg class="rn-dots" viewBox="0 0 348 274" role="img" aria-label="Body retention versus skin recovery. ${s.both} cases in the upper right target area.">
        <text x="4" y="16">Skin recovery (%)</text>
        <rect x="154" y="34" width="180" height="32" fill="var(--amber)" opacity=".14"/>
        <text x="219" y="54" style="fill:var(--amber)">Target</text>
        <path d="M34 34V226H334" fill="none" stroke="var(--muted)"/>
        <path d="M154 34V226M34 66H334" fill="none" stroke="var(--amber)" stroke-dasharray="4 4"/>
        <g text-anchor="end">${[0, 25, 50].map((n) => `<text x="26" y="${230 - 3.2 * n}">${n}</text>`).join("")}</g>
        <g text-anchor="middle">${[0, 5, 10, 15, 20, 25].map((n) => `<text x="${34 + 12 * n}" y="245">${n}</text>`).join("")}
          <text x="184" y="269">Body retention (%)</text></g>
        <g fill="var(--life)" fill-opacity=".67">${dots}</g>
      </svg>
      <p>Of the ${s.points.length} cases shown, ${s.retained} kept at least 10% in the body. Among those, skin recovery reached <strong>${(100 * s.bestSkin).toFixed(1)}%</strong> at best.</p>
      <p class="rn-fine">Dots show layered cases that started connected and lost surface connectivity during heating. Some overlap. The total includes all layered cases in this series.</p>` };
  }));
}

const source = (path: string, label: string) => `<a href="${blob("docs/delivery/BD-554/" + path)}">${label}${icon("out")}</a>`;

function solvents() {
  const settings = [
    { name: "±0.001", count: 36, offset: "At least 1.385 J/mol of extra allowance at each endpoint.", heat: "Opposite signs", result: "UNIFAC gives −471.83 J/mol. The correction requires at least +541.29 J/mol." },
    { name: "±0.01", count: 6, offset: "The same test needs no extra allowance.", heat: "No separation", result: "None of the tested subsets distinguishes the models by this sign test." },
  ];
  const choose = selector("tolerance", "Assumed mole fraction error", settings.map((s) => ({
    name: s.name, body: `<dl class="rn-tests">
      <dt>Crystal test · UNIFAC</dt><dd><strong>At least ${s.count} / 190</strong> incompatible rows</dd>
      <dt>Solvent offsets · L-menthol</dt><dd>${s.offset}</dd>
      <dt>Three mixing heats · Estimated</dt><dd><strong>${s.heat}</strong>${s.result}</dd></dl>
      <p class="rn-fine">These are separate tests. The error settings explore sensitivity. The actual composition errors are unknown.</p>`,
  })));
  return `<section id="solvents" aria-labelledby="solvents-title">
    <div class="rn-split">
      <div class="rn-copy">
        <p class="kick small">03 · After reveal</p>
        <h2 class="d3" id="solvents-title">Six pairs fit. Can they all be right?</h2>
        <p>Imagine dissolving the same L-menthol crystal in four solvents. Each solvent can change how much dissolves. But at the same temperature and pressure, each saturated solution must agree on the crystal’s chemical potential.</p>
        <p>After a melting forecast failed, we let each solvent have its own correction, a constant plus a term proportional to temperature. All six pairs could agree when fitted separately. At the tighter tolerance, <strong>five comparisons were enough to rule out any shared set of corrections</strong>.</p>
        <p>We’d repeat the ten composition measurements behind those five comparisons, check the crystal form and approach equilibrium from both sides. Change the assumed error to see why precision matters.</p>
      </div>
      ${choose}
    </div>
    <details><summary>What does the count out of 190 test?</summary>
      <p>Across several crystals, we held the UNIFAC liquid model fixed. For each crystal we allowed any melting curve consistent with a positive heat of fusion. This requires activity at saturation to increase with temperature. Even the most favorable ordering leaves contradictions. The calculation includes the original 158 rows and 32 added after scoring. It leaves the <a href="/research/#cooling">original score</a> unchanged.</p>
    </details>
    <details><summary>How could three mixing heats distinguish two models?</summary>
      <p>We tried a different correction for each of four binary liquids, symmetric in composition with constant enthalpy and entropy coefficients. Under the tighter assumption and with no extra allowance for errors, satisfying the four sets of melting constraints forces a particular weighted sum of mixing heats to change sign relative to the original UNIFAC prediction.</p>
      <p>At 60 °C and about 101 kPa, use equal moles of each component in each pair. Count heat absorbed as positive. The rounded weights sum to zero, so a common instrument offset cancels. A common positive scale factor preserves the sign.</p>
      <ul class="rn-weights"><li>−0.210487 <span>L-menthol + 1-decanol</span></li><li>−0.289513 <span>Thymol + 1-decanol</span></li><li>+0.500000 <span>Thymol + benzyl alcohol</span></li></ul>
      <p>Check that every mixture and pure reference is a single liquid before interpreting the heat. A wider fit to eight pairs predicts <a href="/research/#cooling">two liquid layers</a> for two menthol mixtures. We have no measured heats for this test. It could distinguish these assumptions without establishing how a cooling insert performs.</p>
    </details>
    <p class="rn-links">${source("ROUTE_ORDER.md","Crystal test")}${source("ROUTE_OFFSETS.md","Five comparisons")}${source("ROUTE_HEAT_PANEL.md","Heat calculation")}${source("ROUTE_LIQUID_SPLIT.md","Liquid stability")}</p>
  </section>`;
}

function pressureTest(p: Data["pressure"]) {
  return `<section id="pressure" aria-labelledby="pressure-title">
    <div class="rn-split">
      <div class="rn-copy">
        <p class="kick small">04 · After reveal</p>
        <h2 class="d3" id="pressure-title">What disappears when density is rounded?</h2>
        <p>We tried to infer how a mixture’s heat capacity changes with pressure from the curvature of volume with temperature. Subtracting nearby readings makes the result sensitive to the last digit.</p>
        <p>We found one set of densities consistent with <strong>all 188 rounded values</strong> in two studies. It made every one of the 744 pressure comparisons zero at once. We used no heat capacity outcomes to construct it.</p>
        <p>The actual signal could still be present. Before using this method we’d ask for unrounded densities and separate a calibration offset shared by the instrument from errors that vary between readings.</p>
        <p class="rn-links">${source("ROUTE_PRESSURE.md","Rounding calculation")}${source("BATH.md#can-density-predict-the-pressure-response","Per-panel counts")}<a href="/research/#transfer">Forecast scores${icon("right")}</a></p>
      </div>
      <figure class="rn-gas">
        <figcaption>How many comparisons stay distinguishable?</figcaption>
        <table>
          <thead><tr><th scope="col">Density error<br>kg/m³</th><th scope="col">Heat capacity error<br>J/(mol·K)</th><th scope="col">Separated<br>of ${p.total}</th></tr></thead>
          <tbody>${p.precision.map((r) => `<tr><td>${r.density}</td><td>${r.capacity}</td><td>${r.separated}<span class="tk" aria-hidden="true"><i style="width:${100 * r.separated / p.total}%"></i></span></td></tr>`).join("")}</tbody>
        </table>
        <p class="rn-fine">Each row assumes a possible shared density offset of ±${p.sharedOffset_kg_m3} kg/m³ plus the listed errors per reading. At 0.04 kg/m³, all 4 surviving designs are paired 1-hexene baths (0 of 624 single-bath designs). At 0.005 kg/m³ and 0.01 J/(mol·K), 1-hexene at 313.15 K still leaves 0 of 60 separated. Counts describe the resolution of these calculations under those assumptions. They do not measure prediction accuracy.</p>
      </figure>
    </div>
    <details><summary>Breakdown by mixture panel (${p.panels.length} panels, ${p.total} total)</summary>
      <ul>${p.panels.map((r) => `<li><strong>${r.panel}</strong> (${r.total} designs): ${r.sharedOnly}/${r.total} shared offset only; ${r.r004}/${r.total} at 0.04 kg/m³; ${r.r005}/${r.total} at 0.05 kg/m³; ${r.r0005Cp001}/${r.total} at 0.005 kg/m³ and 0.01 J/(mol·K).</li>`).join("")}</ul>
    </details>
  </section>`;
}

function foamSection() {
  // Equal numbers of markers show the same inventory in the two designs, schematic only.
  const slab = (layered: boolean) => {
    const markers = Array.from({length: 24}, (_, i) => {
      const row = Math.floor(i / 8);
      const y = layered ? 93 + 16 * row : 92 + 16 * (2 * row + i % 2);
      return `<circle cx="${17 + 18 * (i % 8)}" cy="${y}" r="4.5"/>`;
    }).join("");
    return `<g transform="translate(${layered ? 18 : 212} 0)">
      <path d="M80 28v17m-5-5 5 5 5-5" stroke="var(--amber)" fill="none" stroke-width="1.8"/>
      <rect x="12" y="51" width="136" height="27" rx="5" stroke="var(--amber)" fill="#3c3022"/>
      <path d="M24 65H136" stroke="var(--amber)" stroke-width="2" stroke-dasharray="3 4"/>
      <rect x="0" y="81" width="160" height="112" rx="7" stroke="#6892bc" fill="url(#foam-matrix)"/>
      ${layered ? '<path d="M0 137H160" stroke="#6892bc" stroke-dasharray="5 3"/>' : ""}
      <g fill="var(--life)">${markers}</g>
      <text x="80" y="218">${layered ? "Layered" : "Uniform"}</text>
    </g>`;
  };
  return `<div class="rn-structure"><svg class="rn-foam" viewBox="0 0 390 266" text-anchor="middle" fill="var(--text)"
    role="img" aria-label="Schematic. A warm probe touches each foam. The same amount of phase change material fills the top half of one foam and the full depth of the other.">
    <defs><pattern id="foam-matrix" width="18" height="16" patternUnits="userSpaceOnUse">
      <rect width="18" height="16" fill="#10203a"/><circle cx="8" cy="4" r="3" fill="#1c3451"/>
    </pattern></defs>
    <text x="195" y="19" fill="var(--amber)">Warm probes</text>${slab(true)}${slab(false)}
    <circle cx="85" cy="246" r="4.5" fill="var(--life)"/>
    <text x="204" y="251" fill="var(--soft)">Phase change material</text>
  </svg></div>`;
}

export function experiments(data: Data) {
  const [fast, slow] = data.foam.example;
  return `<article class="rn wrap" data-pagefind-body>
    <header class="rn-head">
      <a class="crumbs" href="/research/" data-pagefind-ignore>← Research notes</a>
      <p class="kick"><span class="joint on" aria-hidden="true"></span>Experiment design · 18 December 2026</p>
      <div class="rn-intro"><div>
        <h1 class="d2" data-pagefind-meta="title">${title("What should we *measure next?*")}</h1>
        <p class="lede">In two simulations a foam cooled a probe by the same amount. On reuse, one beat the control and the other lost. Could a thermometer have told us which would win?</p>
      </div>${foamSection()}</div>
      <nav aria-label="Experiment topics" data-pagefind-ignore>
        <a href="#foam">Cooling foam${icon("down")}</a><a href="#wet-plate">Vapour resistance${icon("down")}</a>
        <a href="#joint-heat">Heat balance${icon("down")}</a>
        <a href="#coating">Coatings${icon("down")}</a><a href="#pull-off">Probe tack${icon("down")}</a>
        <a href="#solvents">Solvents${icon("down")}</a><a href="#pressure">Pressure${icon("down")}</a>
        <a href="${CATALOG_PATH}">Look up published material data${icon("right")}</a>
        <a href="${SCAN_PATH}">Compare melting curves${icon("right")}</a>
        <a href="#calculators">Try a batch calculation${icon("down")}</a>
      </nav>
    </header>
    <section id="foam" class="rn-split" aria-labelledby="foam-title">
      <div class="rn-copy">
        <p class="kick small">01 · Simulation</p>
        <h2 class="d3" id="foam-title">Read the surface while the foam rests</h2>
        <p>We put a material that absorbs heat as it melts near the surface of a foam. In the control we spread the same mass evenly. Which absorbs more heat on the third contact with a warm probe?</p>
        <p>We tried two freezing times, ${fast.freezing_s} and ${slow.freezing_s} seconds. In both simulations the probe on the layered foam read <strong>${fast.probe_60s_K.toFixed(3)} K</strong> after a minute. After a five-minute rest the surfaces were ${fast.rested_K.toFixed(3)} K and ${slow.rested_K.toFixed(3)} K. On the third contact, the faster-freezing foam beat its control by ${fast.third_gain_J_m2.toFixed(2)} J/m². The slower one lost by ${Math.abs(slow.third_gain_J_m2).toFixed(2)} J/m².</p>
        <p><strong>Four readings resolved as many cases as sixteen.</strong> Try the shorter schedule. Even with all the readings, 44 cases still need a direct heat measurement to decide which foam wins.</p>
        <details><summary>How did we score each dot?</summary>
          <p>We simulated three 300 s contacts at 50 kPa with 300 s rests. For each case on a finer grid we kept every coarser simulation matching both articles within ±0.01 K on every selected reading. We excluded the unresolved one-second samples.</p>
          <p>We called a win only if every match predicted more heat absorbed than the control. If none did, we called no win. Otherwise we left the case open. Then we checked the call against the finer simulation. The heat range check can overlap any of these outcomes.</p>
          <p>All temperatures and outcomes are estimates from the same model. The counts depend on the grid. A physical test would need direct third-contact heat measurements on both foams.</p>
        </details>
        <p class="rn-links"><a hidden href="#probe-reader">Try paired temperatures${icon("down")}</a>
          <a href="/notebook/cooling-probes/">Probe study${icon("right")}</a><a href="${blob("docs/lab-notebook/cooling-rate/PROBES.md")}">Case comparison${icon("out")}</a></p>
        <aside class="rn-result" aria-labelledby="compare-foam">
          <h3 id="compare-foam">Which filling absorbs more heat?</h3>
          <p>In a separate model, try two phase-change materials in the same 25 mm layer. Find the error in melting point that changes the winner, then check whether the foam can recharge overnight.</p>
          <p><a class="btn" href="${FOAM_PATH}">Compare cooling foams${icon("right")}</a></p>
        </aside>
      </div>
      ${probeChart(data.foam)}
    </section>
    ${planner(data.foam)}
    ${plateExercise(data.plate)}
    ${heatExercise(data.heat, blob("docs/delivery/FW-82/CONTACT_BALANCE.md"))}
    <section id="coating" class="rn-split" aria-labelledby="coating-title">
      <div class="rn-copy">
        <p class="kick small">02 · Simulation</p>
        <h2 class="d3" id="coating-title">Did the same bonds survive?</h2>
        <p>A coating might soften at its surface and then reconnect as it cools. Replacement bonds can reconnect the network even when few original strands remain. In one promising set of 13 simulations, even the best case retained just 1.13% in the weakest cell of the body.</p>
        <p>After seeing those results we set two illustrative targets for the two-hour mark. The weakest body cell had to keep <strong>10%</strong> of its original strands intact. The weakest surface cell had to recover <strong>50%</strong> of its starting count, including replacements.</p>
        <p>Changing the mass split and warming the coating during recovery both fell short. These simulations track connections. To learn whether the coating can still carry a load, measure stress retention under the same heating and unloading history. For tack, try a <a href="#pull-off">separate pull-off test</a>.</p>
        <p class="rn-links"><a href="/notebook/coating-mechanics/">Coating study${icon("right")}</a><a href="${blob("docs/lab-notebook/coating-mechanics/RESULTS.md")}">Screen results${icon("out")}</a></p>
      </div>
      ${coatingChart(data.coatings)}
    </section>
    ${pullExercise(data.pulls, blob("docs/delivery/FW-82/SOFT_FEEL.md"))}
    <section id="calculators" class="rn-split" aria-label="Batch calculators">
      ${batchTools.map(tool => `<div class="rn-copy">
        <p class="kick small">Synthetic batch · ${tool.index ? "Coating" : "Cooling pad"}</p>
        <h2 class="d3">${tool.title}</h2>
        <p>${tool.description}</p>
        <p>${tool.index ? "Tighten the limits or change the scale resolution. A compatible weighing alone cannot tell you whether a coating will turn sticky."
          : "Change the heat load to see when heat travels too slowly through the pad, even with enough total storage."}</p>
        <p class="rn-links"><a href="${tool.path}">${tool.index ? "Check the index" : "Test the pad"}${icon("right")}</a>
          <a href="${tool.path}" download="${tool.filename}">Save ${tool.index ? "coating" : "pad"} calculator · HTML${icon("down")}</a></p>
      </div>`).join("")}
    </section>
    ${solvents()}
    ${pressureTest(data.pressure)}
    <footer class="rn-end">
      <h2 class="d3">From a simulation to a test</h2>
      <p>These are estimates from research calculations. The thermometer and bond plots replay archived simulations. The plate, heat and pull-off comparisons use synthetic readings. The solvent and pressure tests use published results we had already seen. A lab could now freeze its predictions, record the measurement errors and compare against withheld outcomes. These analyses add no trials to the archive.</p>
      <div class="cta"><a class="btn go" href="/research/">Explore the other studies${icon("right")}</a><a class="btn" href="/research/measurements/results.json" download>Study data · JSON${icon("down")}</a></div>
    </footer></article>`;
}
