/** Companion to the study archive. These follow-ups do not add trials to TRIALS.toml. */
import { blob } from "./layout";
import { icon, title } from "./parts";
import { phaseComparison } from "./phase-comparison";
import { hydrogenComparison } from "./hydrogen";

const notes = (path: string, label: string) => `<a href="${blob("docs/delivery/BD-554/" + path)}">${label}${icon("out")}</a>`;

export function researchLink() {
  return `<a class="research-link" href="/research/">
    <svg viewBox="0 0 136 64" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2">
      <path d="M2 53 26 39 47 53H68L89 39 110 53 134 39M23 40V12m6 28V12m57 27V12m6 27V12"/>
      <g fill="var(--panel)"><circle cx="26" cy="9" r="5"/><circle cx="47" cy="53" r="5"/><circle cx="89" cy="9" r="5"/><circle cx="110" cy="53" r="5"/></g>
      <circle cx="26" cy="39" r="12" fill="var(--panel)" stroke="var(--amber)"/>
      <text x="26" y="43" text-anchor="middle" fill="var(--amber)" stroke="none" font-size="12">¹³C</text>
    </svg>
    <span><span class="micro">Research notes · 18 December</span><strong>Can one heavy carbon reveal which bond breaks?</strong>
    <span>Move the isotope, compare gas forecasts and see why we’d test a heat indicator at 73 °C.</span></span>
    ${icon("right")}</a>`;
}

// Values are rounded as in the public reports. Keep every repeat in the published denominators.
const sites = [
  { label: "No label", gap: [14.53, 24.65], gradient: [14.23, 23.57], reading: "The two stretches are close together in both calculations." },
  { label: "Acetyl", gap: [56.30, 69.37], gradient: [54.47, 66.70], reading: "Only the acetyl label kept both gaps above the cutoff and both bands assigned to the intended sites." },
  { label: "Glycolyl", gap: [38.54, 24.73], gradient: [37.63, 24.40], reading: "The same extra mass now sits at the other site. Start B falls below the cutoff." },
] as const;

const gas = [
  ["Sound", "Ar + CO₂", 146, 149, 0.498, 4.629],
  ["Sound", "CH₄ + He", 130, 223, 1.691, 4.412],
  ["Sound", "N₂ and dry air", 0, 211, 7.715, 35.365],
  ["Density", "Ar + CO₂", 24, 57, 2.610, 14.215],
  ["Density", "CO₂-rich pairs", 22, 38, 1.780, 19.062],
  ["Density", "CO₂ + N₂ + Ar", 111, 150, 1.489, 27.954],
] as const;

// Public, rounded post-reveal estimates. Keep the reported percentages from the
// full-precision predictions. Recomputing them from rounded readings loses the tiny drift.
const center = { co2: 50.36945, he: 38.98947, ar: 10.64108, speed: 353.12, density: 1.12358 };
const meter = {
  scope: "Estimated, post-reveal design. No experimental readings for these blends.",
  temperature_K: 300, pressure_kPa: 100,
  units: "CO2, He and Ar in mole percent. Peng–Robinson speed in m/s and density in kg/m³. Span and drift in percent of each model’s center.",
  maxDrift: 0.1,
  center,
  paths: [
    {
      hold: "speed", vary: "density", minSpan: 3,
      lower: { co2: 42.36945, he: 36.62402, ar: 21.00652, speed: 353.33, density: 1.14409 },
      higher: { co2: 58.36945, he: 41.35491, ar: 0.27563, speed: 353.31, density: 1.10306 },
      pr: { span: 3.652, drift: 0.060 }, heos: { span: 3.719, drift: 0.073 },
    },
    {
      hold: "density", vary: "speed", minSpan: 1.5,
      lower: { co2: 42.36945, he: 38.04538, ar: 19.58517, speed: 356.54, density: 1.12359 },
      higher: { co2: 58.36945, he: 39.93356, ar: 1.69699, speed: 350.07, density: 1.12359 },
      pr: { span: 1.831, drift: 0.0009 }, heos: { span: 1.799, drift: 0.031 },
    },
  ],
  stress: [
    { error_mole_percentage_points: 0.01, largest_sampled_drift_pct: 0.090 },
    { error_mole_percentage_points: 0.05, largest_sampled_drift_pct: 0.175 },
  ],
} as const;

const melting = [
  { split: "51:49", withAcid: [71.08, 72.29], without: [74.46, 75.39],
    reading: "Only the mixture with the shared acid clears at 73 °C in both models." },
  { split: "Nominal", withAcid: [62.52, 64.26], without: [65.44, 66.60],
    reading: "At the design ratio, both mixtures clear. Testing here would miss the difference." },
] as const;

// PBE/def2-SVP reporter.0.json, rounded to 0.001 bohr for drawing. Indices follow the
// solver's graph order, which runs from the methoxy end to the acetyl end.
const geometry = {
  sourceSHA256: "7da275ca3208e6fae3602b85ac21aca9c30e7789f0e187170fc4b0f5d9697ceb",
  start: "A",
  symbols: "COCOCOCCOHHHHHHHH",
  acetylCarbon: 6,
  bohr: [
    [-6.025,-1.732,-.494], [-4.369,.067,.678], [-1.897,-.577,.717], [-1.033,-2.519,-.139],
    [-.377,1.507,2.014], [2.232,.901,2.065], [3.488,1.271,-.171], [6.158,.3,.014],
    [2.514,2.243,-2.005], [-5.899,-3.594,.458], [-5.527,-1.991,-2.513], [-7.951,-.95,-.316],
    [-1.004,1.693,4.003], [-.734,3.316,1.015], [6.115,-1.795,-.065], [7.027,.835,1.839], [7.281,1.024,-1.587],
  ],
  bonds: [[0,1],[1,2],[2,3],[2,4],[4,5],[5,6],[6,7],[6,8],[0,9],[0,10],[0,11],[4,12],[4,13],[7,14],[7,15],[7,16]],
} as const;

function structure() {
  const colors = { C: "#60bbff", O: "#ff778b", H: "#dae5ff", tracer: "#ffc958" };
  // Orthographic view of the recorded geometry. Draw distant atoms before near ones.
  const atoms = geometry.bohr.map(([x, y, z], i) => {
    const v = -.814 * y + .581 * z;
    const kind = i === geometry.acetylCarbon ? "tracer" : geometry.symbols[i]!;
    return { kind, x: Math.round(235 + 26 * (-.94 * x + .342 * v)),
      y: Math.round(135 + 26 * (.342 * x + .94 * v)), depth: -.581 * y - .814 * z };
  });
  const tracer = atoms[geometry.acetylCarbon];
  if (!tracer) throw Error("Missing acetyl carbon in probe geometry");
  const bonds = geometry.bonds.map(([a,b]) => {
    const start = atoms[a], end = atoms[b];
    if (!start || !end) throw Error(`Missing atom in probe bond between sites ${a} and ${b}`);
    return `<line x1="${start.x}" y1="${start.y}" x2="${end.x}" y2="${end.y}"/>`;
  });
  return `<div class="rn-structure"><svg viewBox="0 0 470 264" role="img" aria-label="Methyl acetoxyacetate, calculated shape A. Gold marks the acetyl carbon, blue the other carbon atoms, pink oxygen and white hydrogen.">
    <defs>${Object.entries(colors).map(([name, color]) => `<radialGradient id="atom-${name}" cx=".32" cy=".25" r=".78">
      <stop stop-color="white"/><stop offset=".33" stop-color="${color}"/><stop offset="1" stop-color="${color}" stop-opacity=".38"/></radialGradient>`).join("")}</defs>
    <g stroke="#8494b7" stroke-width="5" stroke-linecap="round">
    ${bonds.join("")}</g>
    ${atoms.toSorted((a,b) => a.depth-b.depth).map(({x,y,kind}) =>
      `<g transform="translate(${x} ${y})"><circle r="${kind === "H" ? 10 : 17}" fill="#101225"/>
      <circle r="${kind === "H" ? 10 : 17}" fill="url(#atom-${kind})"/></g>`).join("")}
    <g transform="translate(${tracer.x} ${tracer.y})" stroke="var(--amber)" fill="none">
      <circle r="24"/><path d="M-18 -18 -52 -52H-94"/><text x="-94" y="-63" fill="var(--amber)" stroke="none">¹³C</text>
    </g></svg><p class="rn-key">Methyl acetoxyacetate · Computed shape A</p></div>`;
}

export const researchData = {
  scope: "Estimated. Historical analyst-masked comparisons and unmeasured proposals. No validation grant.",
  isotope: {
    source: "docs/delivery/BD-554/isotope/README.md",
    substance: "Methyl acetoxyacetate",
    geometry,
    units: "Band separation in cm⁻¹ for starts A and B. Gradient is the numerical cross-check.",
    sites,
  },
  gas: {
    source: "docs/delivery/BD-554/gas/README.md",
    columns: ["property", "system", "within 2%", "rows including repeats", "model MARE (%)", "ideal gas MARE (%)"],
    rows: gas,
    meter,
  },
  melting: {
    source: "docs/delivery/BD-554/contact/README.md",
    units: "Last crystal temperature in °C, ideal liquid then original UNIFAC. Split by mass. Nominal retains the primary-acid ratio when omitting sebacic acid.",
    rows: melting,
  },
};

function molecule(i: number, label: string) {
  const atom = (x: number, active: boolean) => `<g transform="translate(${x} 74)"${active ? ' class="rn-heavy"' : ""}>
    ${active ? '<circle r="23"/>' : ""}<text y="7">${active ? "¹³C" : "C"}</text></g>`;
  return `<svg class="rn-molecule" viewBox="0 0 366 148" role="img" aria-label="Methyl acetoxyacetate, ${i ? "carbon-13 on the " + label.toLowerCase() + " carbon" : "unlabeled"}">
    <path d="M49 91 69 80M89 80 114 95M135 100H153M199 91 222 80M242 80 271 95M293 100H316M75 51V29M83 51V29M228 51V29M236 51V29"/>
    <g class="rn-symbol"><text x="29" y="108">CH₃</text><text x="79" y="22">O</text><text x="124" y="107">O</text>
    <text x="177" y="107">CH₂</text><text x="282" y="107">O</text><text x="232" y="22">O</text><text x="341" y="108">CH₃</text>
    ${atom(79, i === 1)}${atom(232, i === 2)}</g>
    <text x="79" y="141">Acetyl</text><text x="232" y="141">Glycolyl</text></svg>`;
}

function labelExperiment() {
  return `<fieldset class="rn-lab"><legend>Choose the carbon‑13 site</legend>
    ${sites.map((site, i) => `<input class="sr" type="radio" id="rn-site-${i}" name="label-site" aria-controls="rn-view-${i}"${i === 1 ? " checked" : ""}><label for="rn-site-${i}">${site.label}</label>
    <div class="rn-view" id="rn-view-${i}">${molecule(i, site.label)}
      <p class="micro asis">Estimated band separation · cm⁻¹</p>
      ${site.gap.map((gap, j) => `<div class="rn-track"><span>Start ${j ? "B" : "A"}</span><span class="tk"><i style="width:${100 * gap / 80}%"></i><s style="left:37.5%"></s></span><b>${gap.toFixed(2)}</b></div>`).join("")}
      <p class="rn-key">Dashed line at 30 cm⁻¹ · Scale 0–80</p>
      <p>${site.reading}</p>
      <p class="rn-fine">Gradient check (A / B) · ${site.gradient.map(v => v.toFixed(2)).join(" / ")} cm⁻¹</p>
    </div>`).join("")}</fieldset>`;
}

function gasChart() {
  return `<figure class="rn-gas"><figcaption>How often did the model get within 2%?</figcaption>
    <table><thead><tr><th scope="col">Gas mixture</th><th scope="col">Rows within 2%</th><th scope="col">Model</th><th scope="col">Ideal gas</th></tr></thead><tbody>
    ${gas.map(([kind, mixture, hits, total, error, ideal]) =>
      `<tr><th scope="row"><small>${kind}</small> ${mixture}</th>
      <td><span class="tk"><i style="width:${100 * hits / total}%"></i><s style="left:90%"></s></span>${hits}/${total}</td>
      <td>${error.toFixed(3)}%</td><td>${ideal.toFixed(3)}%</td></tr>`).join("")}</tbody></table>
    <p class="rn-fine">The dashed mark is 90% of the rows. The two error columns show mean absolute relative error. Smaller is better. Repeated observations count each time.</p></figure>`;
}

function meterExperiment() {
  const stress = meter.stress.map(({ error_mole_percentage_points: error, largest_sampled_drift_pct: drift }) =>
    `<div class="rn-track"><span>±${error.toFixed(2)}</span>
      <span class="tk" aria-hidden="true"><i style="width:${drift * 500}%;--k:var(--${drift > meter.maxDrift ? "amber" : "life"})"></i><s style="left:${meter.maxDrift * 500}%"></s></span>
      <b>${drift.toFixed(3)}%</b></div>`).join("");
  const paths = meter.paths.map(({hold, vary, minSpan, lower, higher, pr, heos}, i) => {
    const pair = [lower, meter.center, higher];
    const readings = pair.map(({ co2, he, ar, speed, density }) =>
      `<tr><th scope="row">
        <span class="rn-parts" aria-hidden="true"><i style="width:${co2}%"></i><i style="width:${he}%"></i><i style="width:${ar}%"></i></span>
        <span>${co2.toFixed(2)} / ${he.toFixed(2)} / ${ar.toFixed(2)}</span>
      </th><td>${speed.toFixed(2)}</td><td>${density.toFixed(5)}</td></tr>`).join("");
    return `<input class="sr" type="radio" id="meter-${hold}" name="meter" aria-controls="path-${hold}"${i === 0 ? " checked" : ""}>
      <label for="meter-${hold}">Hold ${hold}</label>
      <div class="rn-view" id="path-${hold}">
        <p class="rn-key">Estimated · ${meter.temperature_K} K · ${meter.pressure_kPa} kPa</p>
        <p>Change ${vary} by at least <strong>${minSpan}%</strong> between the two ends. Keep ${hold} within <strong>${meter.maxDrift.toFixed(2)}%</strong> of the center.</p>
        <table>
          <caption class="sr">Peng–Robinson predictions for three mixtures ordered by carbon dioxide content</caption>
          <thead><tr><th scope="col"><span class="rn-components"><b>CO₂</b> / <b>He</b> / <b>Ar</b></span> · mol%</th>
            <th scope="col">Speed<br>m/s</th><th scope="col">Density<br>kg/m³</th></tr></thead>
          <tbody>${readings}</tbody>
        </table>
        <p class="rn-fine">Peng–Robinson estimates. The middle blend stays the same on both paths. Values are rounded.</p>
        <table><caption class="sr">How far ${vary} changes and how much ${hold} drifts</caption>
          <thead><tr><th scope="col">Model</th><th scope="col">${vary === "speed" ? "Speed" : "Density"} span</th><th scope="col">${hold === "speed" ? "Speed" : "Density"} drift</th></tr></thead>
          <tbody><tr><th scope="row">Peng–Robinson</th><td>${pr.span.toFixed(3)}%</td><td>${pr.drift.toFixed(hold === "speed" ? 3 : 4)}%</td></tr>
          <tr><th scope="row">HEOS</th><td>${heos.span.toFixed(3)}%</td><td>${heos.drift.toFixed(3)}%</td></tr></tbody>
        </table>
        <p class="rn-fine">Span compares the endpoints. Drift is the larger departure from the center. Both use each model’s own center and unrounded predictions.</p>
      </div>`;
  }).join("");
  return `<div id="meter" class="rn-split rn-meter">
    <div class="rn-copy">
      <p class="kick small">After reveal · Proposed experiment</p>
      <h3>Can sound fool a density meter?</h3>
      <p>A vibrating meter might give a different reading when the speed of sound changes, even at constant density. To test that idea we designed five blends of helium, argon and carbon dioxide. We haven’t measured them yet.</p>
      <p>Try holding density steady. Trading argon for helium and carbon dioxide can keep the average molecular mass almost constant while changing the heat capacity. Sound speed then changes. A different trade keeps sound speed nearly steady while density changes.</p>
      <p><strong>How close must the composition be?</strong> We varied helium and carbon dioxide separately in the model, balancing with argon. The bars show the largest drift sampled across both paths and models.</p>
      <div class="rn-stress">
        <p class="rn-key">Error in mole percentage points · Maximum drift</p>
        ${stress}
        <p class="rn-fine">The dashed line marks the 0.10% limit. At ±0.05 points at least one case exceeds it. We sampled a grid of errors, so intermediate cases could be worse.</p>
      </div>
    </div>
    <fieldset class="rn-lab rn-duo rn-gas"><legend>Choose what stays steady</legend>${paths}</fieldset>
  </div>
  <details><summary>What would count as evidence of a meter error?</summary>
    <p>Both models share inputs. We propose testing at 0.10 MPa, below the lowest pressures in the six studies, about 0.45 MPa for sound and 0.49 MPa for density. Even below 1 MPa, the mean absolute relative errors were 0.115% for sound and 0.259% for density. Those scores alone can’t establish whether a difference as small as 0.10% is real.</p>
    <p>A lab would need to measure density separately from acoustics, then compare sound speed and attenuation at the meter frequency and a second frequency. If the meter reading moves while the measured density stays fixed, that would flag a possible bias.</p>
    <p>Equal moles of the two endpoints on either path should reproduce the same center. Compare both pools with a separately prepared center and include nitrogen as a reference. Both spans and both drift limits must hold after accounting for uncertainty.</p>
    <p>FrankenChemistry checked masses and seven illustrative inventories. Its archived WebAssembly module rejected isolated helium and argon atoms, so the calculation used explicit single-element specifications for those two ingredients. Separate research programs estimated the gas properties.</p>
    <p class="rn-links">${notes("gas/blends.py","Blend design")}${notes("gas/stress.py","Composition test")}${notes("gas/route.ts","Inventory checks")}</p>
  </details>`;
}

function heatChart() {
  // Keep the 60–80 °C scale and test line fixed when the supply changes.
  const pair = (name: string, [ideal, group]: readonly [number, number]) =>
    `<div class="rn-pair"><p>${name}<b>${ideal.toFixed(2)} / ${group.toFixed(2)} °C</b></p>
    <span class="tk"><i style="left:${5 * (ideal - 60)}%;width:${5 * (group - ideal)}%"></i><s style="left:65%"></s></span></div>`;
  return `<fieldset class="rn-lab rn-heat"><legend>Choose a mass split</legend>
    ${melting.map(({split, withAcid, without, reading}, i) => `<input class="sr" type="radio" id="rn-mix-${i}" name="mass-split" aria-controls="rn-heat-${i}"${i === 0 ? " checked" : ""}><label for="rn-mix-${i}">${split}</label>
    <div class="rn-view" id="rn-heat-${i}">
      <p class="rn-key">Last crystal melts · Estimated</p>
      ${pair("With sebacic acid", withAcid)}${pair("Without it", without)}
      <div class="rn-scale"><span>60 °C</span><b>Test at 73 °C</b><span>80 °C</span></div>
      <p>${reading}</p>
    </div>`).join("")}
    <p class="rn-fine">Each pair shows the ideal liquid and UNIFAC estimates. The nominal comparison keeps the ratio of the two main acids fixed when removing sebacic acid.</p></fieldset>`;
}

const topics = [
  ["isotopes", "Isotope labels"],
  ["gases", "Gas mixtures"],
  ["nitrogen", "Nitrogen phases"],
  ["hydrogen", "Hydrogen gas"],
  ["melting", "Heat indicators"],
  ["cooling", "Cooling inserts"],
  ["transfer", "Transfer tests"],
] as const;

export function fieldNotes() {
  return `<article class="rn wrap" data-pagefind-body>
  <header class="rn-head">
    <a class="crumbs" href="/notebook/" data-pagefind-ignore>← Lab notebook</a>
    <p class="kick"><span class="joint on" aria-hidden="true"></span>Research notes · 18 December 2026</p>
    <div class="rn-intro"><div>
      <h1 class="d2" data-pagefind-meta="title">${title("From isotope labels to *melting crystals*.")}</h1>
      <p class="lede">Move a heavy carbon between two sites, check forecasts against published experiments and compare two designs for a heat indicator.</p>
    </div>${structure()}</div>
    <nav aria-label="Research topics" data-pagefind-ignore>${topics.map(([id, name]) => `<a href="#${id}">${name}${icon("down")}</a>`).join("")}
      <a href="/research/measurements/">What should we measure next?${icon("right")}</a>
    </nav>
    <p class="rn-fine"><strong>How to read these notes.</strong> All model results are estimates. For masked tests the analyst withheld published outcomes from the predictor and locked forecasts before scoring. The same analyst controlled both steps. Prior exposure remains possible. These follow-ups sit outside the <a href="/notebook/">archive’s verdict counts</a>.</p>
  </header>

  <section id="isotopes" aria-labelledby="isotopes-title">
    <div class="rn-split">
      <div class="rn-copy">
        <p class="kick small">01 · Computational screen</p>
        <h2 class="d3" id="isotopes-title">Which ester bond breaks earlier?</h2>
        <p>Methyl acetoxyacetate has two ester groups. If water breaks the acetyl ester, a carbon‑13 label on that side should turn up in acetate. If the methyl ester goes instead, the label stays in a larger acid. That could help us trace the reaction even when the sample already contains acetate.</p>
        <p>We asked a narrower question. Could infrared light distinguish the two carbonyl stretches? A heavier carbon slows a vibration. Where we put it determines whether the two bands move apart.</p>
        <p>We tried two starting shapes. In both runs the labeled stretch had to sit at least 30 cm⁻¹ below its partner, with each vibration at least 80% localized on its intended carbonyl. Only the acetyl label passed. Recomputing the forces gave the same choice.</p>
      </div>
      ${labelExperiment()}
    </div>
    <aside class="rn-result">
      <h3>When the ranking flipped, we left the choice open</h3>
      <p>In a different molecule, CH₃COCH₂OCHO, both labels cleared the thresholds. The smallest gap favored the formate site over the ketone, 46.02 versus 44.79 cm⁻¹. Recomputing the forces put the ketone ahead, 44.60 versus 44.00 cm⁻¹. The screen picked neither.</p>
    </aside>
    <details><summary>How do the predictions compare with measured spectra?</summary>
      <p><strong>Masked test.</strong> For formaldehyde we predicted a 40.78 cm⁻¹ drop on substituting carbon‑13. The reported shift was 38.03. A two-body estimate came closer at 40.24. The absolute harmonic band positions missed by more than 56 cm⁻¹ each.</p>
      <p>We then compared predicted carbonyl bands with the strongest gas absorption in a fixed window. Ethyl acetate hit the optimizer limit. On the nine completed cases the mean absolute errors were 23.42 cm⁻¹ for harmonic vibrations, 18.80 for a constant guess and 10.03 with a one-mode correction. The original run missed its ten-case target.</p>
      <p>A retry before reveal recovered ethyl acetate. On all ten the corrected error was 9.04 cm⁻¹. A single shift tried after reveal nearly matched it at 9.58. Six structures had imaginary modes, a warning that the geometry or numerical calculation needs more work.</p>
      <p>Only five of nine molecules had complete, identity-matched rotation records. Across their 15 rotational constants, the simpler MMFF94 geometry beat the quantum model, 0.82% versus 1.18% mean absolute relative error.</p>
      <p class="rn-links"><a href="https://webbook.nist.gov/chemistry/">NIST WebBook${icon("out")}</a><a href="https://cccbdb.nist.gov/exp2x.asp?casno=109944&amp;charge=0">Rotor example${icon("out")}</a><a href="https://animorepository.dlsu.edu.ph/faculty_research/5779/">Heavy formaldehyde${icon("out")}</a></p>
    </details>
    <details><summary>Could we make the probe and distinguish the two reactions?</summary>
      <p>The parent molecule is known. We compared two possible routes from methyl glycolate. At two starting geometries the PBE0 electronic reaction energies for vinyl acetate transfer were −46.85 and −40.53 kJ/mol. Direct esterification with acetic acid gave +13.19 and +19.51 kJ/mol. These energies leave solvent effects, rates, selectivity and yield unresolved. No sample was made.</p>
      <p>FrankenChemistry’s Rust module checked molecular graphs and isotope balances. Swapping two label positions preserved the formula balance, but checking the atom map caught the swap. RDKit supplied starting structures and PySCF computed gas-phase vibrations. Neither start establishes a stable structure in solution.</p>
      <p>Check positional enrichment with carbon‑13 NMR, then compare the early products with standards, an unlabeled control, the opposite label and a donor blank. Both pathways can end at the same products. Even two resolved bands would leave the cleavage order open.</p>
      <p class="rn-links"><a href="https://pubchem.ncbi.nlm.nih.gov/compound/537910">Parent compound${icon("out")}</a><a href="/#molecules">Try the molecule reader${icon("right")}</a></p>
    </details>
    <p class="rn-links">${notes("isotope/README.md","Spectra and controls")}${notes("isotope/PROTOCOL.md","Isotope protocol")}${notes("isotope/formate-screen.json","Reversed ranking · JSON")}</p>
  </section>

  <section id="gases" aria-labelledby="gases-title">
    <div class="rn-split"><div class="rn-copy">
      <p class="kick small">02 · Masked comparisons</p>
      <h2 class="d3" id="gases-title">Sound travels faster than we predicted in compressed air</h2>
      <p>We combined the Peng–Robinson gas model with molecular vibrations and tested it against 583 published sound speeds. After seeing those scores we kept the same equation and tested 245 density readings from three other papers.</p>
      <p>The model beat the ideal gas on average error in all six studies. <strong>Only argon with carbon dioxide passed the full sound test.</strong> Each study needed mean error at most 1%, at least 90% of rows within 2% and lower mean error than the ideal gas. None of the density studies passed.</p>
      <p>All 211 compressed nitrogen and air speeds came out too low. Up to 1 MPa the picture changed. All 28 sound and 13 density observations in that range were within 1%. Only two papers per property covered those pressures.</p>
    </div>${gasChart()}</div>
    <details><summary>Why did we set aside the gas thermometer?</summary>
      <p>Our original idea was a gas thermometer. The model predicted frequency offsets of +0.491% and −0.428% at 270 and 330 K. Both fell short of the 0.5% target. Suppressing molecular vibrations also erased all 146 sound hits for argon and carbon dioxide but improved methane and helium to 210/223. The reason remains open.</p>
    </details>
    ${meterExperiment()}
    <p class="rn-links">${notes("gas/README.md","Six papers and scores")}${notes("gas/PROTOCOL.md","Sound forecast protocol")}${notes("gas/forecast.py","Gas calculation")}<a href="/research/estimates.json" download>Blend estimates · JSON${icon("down")}</a><a href="/notebook/acoustic/">Earlier liquid acoustics${icon("right")}</a></p>
  </section>

  ${phaseComparison()}
  ${hydrogenComparison()}

  <section id="melting" aria-labelledby="melting-title">
    <div class="rn-split"><div class="rn-copy">
      <p class="kick small">03 · Proposed experiment</p>
      <h2 class="d3" id="melting-title">Will two dry deposits melt where they touch?</h2>
      <p>Mixing can lower the temperature at which the last crystal disappears. We screened nine combinations for a heat indicator. The lead uses a little sebacic acid in both deposits so its share stays nearly constant even if one side contributes more material.</p>
      <p><strong>Test slightly uneven contact.</strong> At a 51:49 mass split, both models predict that only the three-acid mixture clears at 73 °C. That temperature gives a useful comparison. It tells us little about when melting starts.</p>
      <p>Check both deposits alone, the premixed material and the contact boundary under a microscope. If both formulations clear, or neither does, the proposed advantage disappears at this split. The combined material remains unmeasured.</p>
    </div>${heatChart()}</div>
    <details><summary>How well did the underlying melting model travel?</summary>
      <p>Using pure melting points and heats of fusion, the ideal model put 62 of 99 temperatures within 3 K across six acid pairs. The group-based UNIFAC calculation got 59. Neither reached the 75% target. Errors of that size could erase the difference in the proposed test.</p>
      <p>The ideal model got just 5/14 in an organic transfer test and 3/90 for salts with assumed fusion entropy. In a separate solvent test UNIFAC got 1/128. A vanillin mixture stood out after scoring at 11/12 for the ideal model, or 10/11 distinct conditions. Predicting which crystal remained gave 70/90 on eligible rows across three papers, tying a rule that simply picked the higher melting point.</p>
    </details>
    <p class="rn-links">${notes("contact/README.md","All melting scores")}${notes("contact/PROTOCOL.md","Selection rules")}${notes("contact/window.py","Mass split calculation")}<a href="/notebook/thermal-memory-extension/">Thermal memory${icon("right")}</a></p>
  </section>` + furtherTests();
}

function furtherTests() {
  return `<section id="cooling" aria-labelledby="cooling-title">
    <div class="rn-copy">
      <p class="kick small">04 · After reveal</p>
      <h2 class="d3" id="cooling-title">Check for a second liquid before measuring cooling</h2>
      <p>For a single-use cooling insert we considered bringing menthol and thymol crystal beds together, each with some 1-decanol. Melting absorbs heat. Mixing itself can add or remove heat, and the mixture may still contain crystals.</p>
      <p>The model passed its melting checks at published compositions near both feeds. Across the wider panel, the ideal model got 94/158 temperatures within 5 K. UNIFAC lowered the mean absolute error from 7.72 to 6.75 K but reduced the hit count to 79/158.</p>
      <p>A correction fitted to eight two-component systems created a different problem. Assuming mole fractions accurate to ±0.001, the model favored two liquid layers in equal-mole mixtures of menthol with benzyl alcohol or 1-decanol at 60 °C. At ±0.01 the contradiction disappeared. Both tolerances are sensitivity tests.</p>
    </div>
    <aside class="rn-result"><h3>A cheaper way to challenge the correction</h3>
      <p>Check the warm menthol and benzyl alcohol mixture for separation. A single stable liquid would rule out the combined assumptions at the tighter tolerance. The proposed cold insert still needs its own phase checks after warming and cooling, then a heat measurement against a matched blank.</p>
    </aside>
    <details><summary>Would narrower channels make the insert cool fast enough?</summary>
      <p>Before changing the spacing, measure how quickly heat crosses the wall and how much heat the contents can absorb. In a simulated 130 g insert with 55 seconds available, beating the two-feed reference by more than 0.1 J/g required more than 68.42 J.</p>
      <p>Even if the contents mixed instantly, a wall conductance of 1 W/K limited the heat to 39.86 J. With the original wall but only 60 J available, the limit was 56.55 J. Narrower channels cannot close either gap in this model. The assumed wall, load and heat supply still need physical tests.</p>
      <p class="rn-links">${notes("ROUTE_AUDIT.md","Design limits")}${notes("ROUTE_TRANSPORT.md","Transport model")}</p>
    </details>
    <p class="rn-links">${notes("CLEARING.md","Cooling insert")}${notes("ROUTE_LIQUID_SPLIT.md","Liquid stability")}${notes("ROUTE_DECISION.md","Cold-bath test")}<a href="/research/measurements/#solvents">Compare the solvent models${icon("right")}</a><a href="/notebook/cooling-rate/">Repeated foam contacts${icon("right")}</a></p>
  </section>

  <section id="transfer" aria-labelledby="transfer-title">
    <p class="kick small">05 · Across experiments</p>
    <h2 class="d3" id="transfer-title">A good temperature can hide the wrong phase</h2>
    <div class="rn-ledger">
      <div><h3>Crystal identity</h3><p>Of 346 mixture observations, the model identified the solid in 326 but got only 234 temperatures within 3 K. With the liquid and pure-component models fixed, even adding more crystals could reach at most 250 hits. The target was 260. In nine other acid pairs, 116/121 interior temperatures passed but the melting minima still missed their target.</p><a href="${blob("docs/lab-notebook/thermal-memory/extension/LATTICES.md")}">Crystal limits${icon("out")}</a><a href="${blob("docs/lab-notebook/thermal-memory/extension/ACTIVITY.md")}">Nine acid pairs${icon("out")}</a></div>
      <div><h3>Alcohol mixtures</h3><p>Only one of five predicted melting minima was within 3 K. On a separate test in the same paper, the ideal model got 74 of 85 temperatures within 3 K when asked when the last solid disappeared. The event being measured mattered.</p>${notes("ALCOHOLS.md","Two temperature tests")}</div>
      <div><h3>Fats and waxes</h3><p>For triglyceride blends, the primary ideal model got 87/109 temperatures within 3 K overall but missed the 75% bar on triolein (38/54 against 49/55 on trilaurin). UNIFAC reached 96/109 (43/54 and 53/55) but missed 11 crystal identities. In a separate test, accounting for solid transitions brought 61/61 naphthalene–alkane points within 3 K, while the wax transfer missed its target (9/13 in toluene, needing 11).</p>${notes("TRIESTERS.md","Triglycerides")}${notes("LIPID.md","Wax transfer")}</div>
      <div><h3>Solvents and layers</h3><p>At 25 °C, the Dortmund model got 8/16 naphthalene solubilities within a factor of 1.20. A model designed for liquid separation got just 6/71 cloud temperatures within 5 K. It missed the joint composition test on both sets of liquid layers, 0/13 and 0/7, counting refusals.</p>${notes("BATH.md","Solubility and layers")}</div>
      <div><h3>Molecular charge surfaces</h3><p>Predicted mixing heats fell within 200 J/mol on 15/15 benzene and cyclohexane rows but only 30/82 across four alcohol series. Requiring both pressure and vapor composition to agree gave 1/13 and 3/15 in two further studies.</p>${notes("BATH.md#are-molecular-charge-surfaces-enough","Heat and vapor tests")}</div>
      <div><h3>Pressure and heat capacity</h3><p>Using density alone to predict how heat capacity changes with pressure got 3/72 readings within 1 J/(mol·K). Adding pure-component measurements and using density for the mixing effect got 25/27 on another panel, where pure changes alone already got 24/27 (full density got 0/27). Repeating that method on another mixture failed at both temperatures (11/27 and 15/27; sources disagree about which hydrocarbon was present), and on 57 pure-shift-free contrasts zero curvature beat density on mean error in all three panels.</p>${notes("BATH.md#can-density-predict-the-pressure-response","Pressure tests")}<a href="/research/measurements/#pressure">What rounding hides${icon("right")}</a></div>
    </div>
    <details><summary>Can chain length predict a pure melting point?</summary>
      <p>We withheld 19 structures and estimated their melting points from neighboring members of each family. With a damped extrapolation, all 11 straight-chain alkanes and all four odd-chain alcohols fell within 3 K in both reference collections. Odd-chain acids failed both screens (3/4 on Bradley at 2.26 K mean error, 2/4 on WebBook at 4.12 K, trailing a straight line in both), so the calculator declines odd-chain acid predictions.</p>
      <p class="rn-links"><a href="${blob("docs/lab-notebook/thermal-memory/extension/TRANSFER.md")}">Chain-length comparisons${icon("out")}</a></p>
    </details>
    <details><summary>What else could fool a thermal indicator?</summary>
      <p>Two simulated cells can both look clear yet disagree about how quickly their contents mixed. Assuming 59–61 seconds of liquid contact for both, one case required at least about 2.39 g/s of exchange and the other allowed at most about 0.30 g/s. If the latter had just five seconds of liquid contact the ranges overlap. Measure time in the liquid state before inferring an exchange rate.</p>
      <p class="rn-links">${notes("counted/README.md#could-one-exchange-rate-explain-both-clear-specimens","Synthetic exchange check")}<a href="/notebook/thermal-memory/">Two-cell design${icon("right")}</a></p>
    </details>
  </section>
  <footer class="rn-end">
    <h2 class="d3">What the calculations establish</h2>
    <p>FrankenChemistry’s Rust engine checked structures, masses and recipes. Separate research programs estimated phase behavior, gas properties and spectra. Rows from the same experimental curve can share errors. None of these calculations establishes a working device or a synthesis.</p>
    <p>For a stronger test, a separate lab would hold back the outcomes and sample identities until the predictions and scoring rules are fixed. These published comparisons have already been opened.</p>
    <p><a href="/research/measurements/">Continue to experiment design</a> to compare thermometer schedules for cooling foam and see which bonds survive in a heated coating.</p>
    <div class="cta"><a class="btn go" href="/notebook/">Explore the lab notebook${icon("right")}</a><a class="btn" href="/research/estimates.json" download>Chart data · JSON${icon("down")}</a></div>
    <p class="rn-links">${notes("ROUTE_HANDOFF.md","Proposed holdout procedure")}<a href="${blob("docs/lab-notebook/NEGATIVE_RESULTS.md")}">Earlier negative results${icon("out")}</a></p>
  </footer></article>`;
}
