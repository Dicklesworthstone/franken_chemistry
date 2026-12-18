/** What changes if we take different measurements? Only public, checksummed simulations enter here. */
import { blob } from "./layout";
import { icon, title } from "./parts";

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
  return { path, records: [4, 5], error_K, resistanceUnit: "m² K/W", comparisons, example };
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

// Aggregate design calculations from ROUTE_PRESSURE.md. No measured density or heat capacity rows.
const precision = [
  { density: 0, capacity: 0, separated: 744 },
  { density: 0.04, capacity: 0, separated: 4 },
  { density: 0.05, capacity: 0, separated: 0 },
  { density: 0.005, capacity: 0.01, separated: 104 },
];

export function experimentData(read: Reader) {
  return {
    scope: "Estimated. Simulated foam and coating cases, plus post-reveal pressure sensitivity. No measured outcomes.",
    foam: compareProbes(read),
    coatings: [coatingScreen(read, "redistribute"), coatingScreen(read, "warm")],
    pressure: { source: "ROUTE_PRESSURE.md", sharedOffset_kg_m3: 0.65, densityUnit: "kg/m³", capacityUnit: "J/(mol·K)", total: 744, precision },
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
  return `<section id="pressure" class="rn-split" aria-labelledby="pressure-title">
    <div class="rn-copy">
      <p class="kick small">04 · After reveal</p>
      <h2 class="d3" id="pressure-title">What disappears when density is rounded?</h2>
      <p>We tried to infer how a mixture’s heat capacity changes with pressure from the curvature of volume with temperature. Subtracting nearby readings makes the result sensitive to the last digit.</p>
      <p>We found one set of densities consistent with <strong>all 188 rounded values</strong> in two studies. It made every one of the 744 pressure comparisons zero at once. We used no heat capacity outcomes to construct it.</p>
      <p>The actual signal could still be present. Before using this method we’d ask for unrounded densities and separate a calibration offset shared by the instrument from errors that vary between readings.</p>
      <p class="rn-links">${source("ROUTE_PRESSURE.md","Rounding calculation")}<a href="/research/#transfer">Forecast scores${icon("right")}</a></p>
    </div>
    <figure class="rn-gas">
      <figcaption>How many comparisons stay distinguishable?</figcaption>
      <table>
        <thead><tr><th scope="col">Density error<br>kg/m³</th><th scope="col">Heat capacity error<br>J/(mol·K)</th><th scope="col">Separated<br>of ${p.total}</th></tr></thead>
        <tbody>${p.precision.map((r) => `<tr><td>${r.density}</td><td>${r.capacity}</td><td>${r.separated}<span class="tk" aria-hidden="true"><i style="width:${100 * r.separated / p.total}%"></i></span></td></tr>`).join("")}</tbody>
      </table>
      <p class="rn-fine">Each row assumes a possible shared density offset of ±${p.sharedOffset_kg_m3} kg/m³ plus the listed errors per reading. Counts describe the resolution of these calculations under those assumptions. They do not measure prediction accuracy.</p>
    </figure>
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
        <a href="#foam">Cooling foam${icon("down")}</a><a href="#coating">Coatings${icon("down")}</a>
        <a href="#solvents">Solvents${icon("down")}</a><a href="#pressure">Pressure${icon("down")}</a>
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
        <p class="rn-links"><a href="/notebook/cooling-probes/">Probe study${icon("right")}</a><a href="${blob("docs/lab-notebook/cooling-rate/PROBES.md")}">Case comparison${icon("out")}</a></p>
      </div>
      ${probeChart(data.foam)}
    </section>
    <section id="coating" class="rn-split" aria-labelledby="coating-title">
      <div class="rn-copy">
        <p class="kick small">02 · Simulation</p>
        <h2 class="d3" id="coating-title">Did the same bonds survive?</h2>
        <p>A coating might soften at its surface and then reconnect as it cools. Replacement bonds can reconnect the network even when few original strands remain. In one promising set of 13 simulations, even the best case retained just 1.13% in the weakest cell of the body.</p>
        <p>After seeing those results we set two illustrative targets for the two-hour mark. The weakest body cell had to keep <strong>10%</strong> of its original strands intact. The weakest surface cell had to recover <strong>50%</strong> of its starting count, including replacements.</p>
        <p>Changing the mass split and warming the coating during recovery both fell short. These simulations track connections. To learn whether the coating can still carry a load, measure stress retention under the same heating and unloading history. Tack needs its own test.</p>
        <p class="rn-links"><a href="/notebook/coating-mechanics/">Coating study${icon("right")}</a><a href="${blob("docs/lab-notebook/coating-mechanics/RESULTS.md")}">Screen results${icon("out")}</a></p>
      </div>
      ${coatingChart(data.coatings)}
    </section>
    ${solvents()}
    ${pressureTest(data.pressure)}
    <footer class="rn-end">
      <h2 class="d3">From a simulation to a test</h2>
      <p>These are estimates from research calculations. The foam and coating plots replay archived simulations. The solvent and pressure tests use published results we had already seen. A lab could now freeze its predictions, record the measurement errors and compare against withheld outcomes. These analyses add no trials to the archive.</p>
      <div class="cta"><a class="btn go" href="/research/">Explore the other studies${icon("right")}</a><a class="btn" href="/research/measurements/results.json" download>Simulation and pressure data · JSON${icon("down")}</a></div>
    </footer></article>`;
}
