/**
 * What the research has found so far: the idea in plain words, the findings at a glance, three of them as live scenes,
 * the dates and a list of which forecasts held. Numbers are read from the archived files or quoted from the reviewed
 * notebook cards, and the build stops if a quote is no longer in its source.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import crossing from "../../docs/delivery/BD-554/origin/diagnostics/crossing.json";
import bridge from "../../docs/delivery/BD-554/origin/diagnostics/bridge-score.json";
import coatRows from "../../docs/lab-notebook/coating-mechanics/rest.json";
import { root } from "./facts";
import { escape } from "./html";
import { blob, repo } from "./layout";
import { cards, VERDICTS, type Verdict } from "./notebook";
import { icon, range, title } from "./parts";
import { phaseData } from "./phase-comparison";
import { contacts, FOAMS, lead, PROTOCOL } from "./scenes/contact-model";
import { percent, verdict, when, type Coat } from "./scenes/coat-view";
import { bars, chart, minutes, outcome, signed, START } from "./scenes/foam-view";

const card = (slug: string) => {
  const c = cards.find((x) => x.slug === slug);
  if (!c) throw Error("No notebook card " + slug);
  return c;
};
/** `text`, once it is certain that the study's reviewed card still says it. */
function quote(slug: string, text: string, said = text) {
  if (!JSON.stringify(card(slug)).includes(said)) throw Error(`The ${slug} card no longer says "${said}"`);
  return text;
}
/** The structure-only results are a table in a long, growing report, so its rows are checked and not its bytes. */
const originReport = "docs/delivery/BD-554/origin/README.md";
const originText = readFileSync(join(root, originReport), "utf8");
for (const row of [
  "| N₂ | 171.06 K (+35.5%) | 5.055 MPa (+48.8%) | 109.05 K (+40.9%) | 0/3 |",
  "| H₂ | 28.78 K (−13.3%) | 1.232 MPa (−5.2%) | 20.61 K (reference missing) | 2/3, incomplete |",
  "The screens are 15%, 35% and 15% in column order.",
])
  if (!originText.includes(row)) throw Error("The structure-only results changed: " + row);
const realityCheck = "docs/delivery/REALITY_CHECK_2026-12-22.md";

const study = (slug: string, text = "Read the study") => `<a class="more" href="/notebook/${card(slug).slug}/">${text}${icon("right")}</a>`;
const kick = (text: string) => `<p class="kick"><span class="joint on" aria-hidden="true"></span>${escape(text)}</p>`;
/** A section head with the heading on the left and what it means on the right. */
const head = (id: string, eyebrow: string, heading: string, lede: string) =>
  `<div class="duo"><div>${kick(eyebrow)}<h2 class="d2" id="${id}-title">${title(heading)}</h2></div><div><p class="lede">${escape(lede)}</p></div></div>`;

/* ---------- In plain words ---------- */
const STATES: [tone: string, glyph: Parameters<typeof icon>[0], when: string, name: string, text: string, to: string, link: string][] = [
  ["yes", "check", "Works today", "Checking the arithmetic", "Work out a foam dose, balance a reaction or find the reading in a batch record that can’t be right. Each answer shows its working, and a request with something missing gets a reason instead of a guess.", "#chemistry", "Try it on this page"],
  ["maybe", "test", "Being studied", "Predicting how materials behave", "When does a blend melt? Does a cooling foam still cool the second time? What does heat leave behind in a coating? We make forecasts and compare them with published measurements. Some held up and many missed.", "#findings", "See what we found"],
  ["no", "question", "Not yet", "Choosing the material for you", "It can’t pick a cooling foam, promise how long a coating will last, or predict a liquid from its molecule alone. Those answers need better models and new measurements in a real lab.", "#progress", "See where it stands"],
];
export function idea() {
  return `<section class="idea" id="idea" aria-labelledby="idea-title"><div class="wrap">${head(
    "idea",
    "The idea",
    "Know what a material will do *before you make it*.",
    "Making a new foam or coating means mixing, waiting, testing and starting again. FrankenChemistry is an attempt to do more of that on a computer. It starts from molecules and recipes, and it says plainly when an answer is a calculation, when it’s an estimate and when it doesn’t know.",
  )}<ul class="states">${STATES.map(
    ([tone, glyph, status, name, text, to, link]) =>
      `<li data-tone="${tone}"><p class="state">${icon(glyph)}${status}</p><h3>${name}</h3><p>${text}</p><a class="more" href="${to}">${link}${icon("right")}</a></li>`,
  ).join("")}</ul></div></section>`;
}

/* ---------- Small pictures, drawn from the same numbers ---------- */
const pic = (name: string, body: string, w = 240, h = 132) => `<svg class="pic ${name}" viewBox="0 0 ${w} ${h}" aria-hidden="true">${body}</svg>`;
const f = (v: number) => v.toFixed(1);
/** `lit` of `all` dots, in rows. */
function dots(name: string, all: number, lit: number, across: number, first = 0) {
  const down = Math.ceil(all / across);
  const step = Math.min(228 / across, 120 / down);
  const [x0, y0] = [(240 - step * across) / 2 + step / 2, (132 - step * down) / 2 + step / 2];
  return pic(name, Array.from({ length: all }, (_, i) =>
    `<circle class="${i < lit ? (i < first ? "was" : "on") : "off"}" cx="${f(x0 + (i % across) * step)}" cy="${f(y0 + Math.floor(i / across) * step)}" r="${f(step * 0.33)}"/>`).join(""));
}
const now = lead(START);
function foamPicture() {
  const y = (v: number) => 190 - v * 56;
  return pic("p-foam", `<path class="axis" d="M14 ${y(0)}H506"/>${now
    .map((v, i) => {
      const [top, bottom] = [Math.min(y(v), y(0)), Math.max(y(v), y(0))];
      const x = 42 + i * 160;
      const [value, name] = v < 0 ? [bottom + 28, y(0) - 14] : [top - 13, y(0) + 28];
      return `<rect class="${v < 0 ? "no" : "yes"}" x="${x}" y="${f(top)}" width="116" height="${f(bottom - top)}" rx="10"/><text class="n" x="${x + 58}" y="${f(value)}">${signed(v)}</text><text x="${x + 58}" y="${f(name)}">Touch ${i + 1}</text>`;
    })
    .join("")}`, 520, 296);
}
/** One strand in 88 is about the share the record kept. */
function strandPicture(kept: number) {
  const all = Math.floor(1 / kept);
  const across = 22;
  const body = Array.from({ length: all }, (_, i) => {
    const [x, y] = [18 + (i % across) * 21.2, 20 + Math.floor(i / across) * 34];
    const sway = ((i * 37) % 9) - 4;
    return `<path class="${i === 50 ? "on" : "off"}" d="M${f(x)} ${f(y)}q${sway} 11 ${-sway / 2} 23"/>`;
  }).join("");
  return pic("p-strands", body, 480, 160);
}
function structurePicture() {
  const rows: [string, number, number][] = [["Critical temperature", 35.5, 15], ["Critical pressure", 48.8, 35], ["Boiling point", 40.9, 15]];
  const x = (v: number) => 12 + v * 4.3;
  return pic("p-bars", rows.map(([name, v, limit], i) => {
    const y = 22 + i * 39;
    return `<text class="t" x="12" y="${y - 6}">${name}</text><rect class="track" x="12" y="${y}" width="216" height="13" rx="5"/><rect class="no" x="12" y="${y}" width="${f(x(v) - 12)}" height="13" rx="5"/><path class="limit" d="M${f(x(limit))} ${y - 3}v19"/>${i ? "" : `<text class="t end" x="228" y="${y - 6}">limit</text><path class="limit" d="M193 ${y - 16}v11"/>`}`;
  }).join(""));
}
function bandPicture() {
  const y = (v: number) => 124 - (v - 21) * 9.6;
  const span = (cls: string, lo: number, hi: number, x: number) => `<rect class="${cls}" x="${x}" y="${f(y(hi))}" width="52" height="${f(y(lo) - y(hi))}" rx="6"/>`;
  return pic("p-band", `<rect class="want" x="8" y="${f(y(32))}" width="224" height="${f(y(28) - y(32))}" rx="6"/>${span("guess", 29.24, 31.08, 24)}${span("no", 23, 25.44, 152)}<text class="t" x="84" y="${f(y(30.16) + 4)}">forecast</text><text class="t end" x="228" y="${f(y(30.16) + 4)}">needed</text><text class="t end" x="144" y="${f(y(24.2) + 4)}">measured</text>`);
}
const twoBars = pic("p-bars", `<text class="t" x="12" y="28">Our forecast</text><rect class="track" x="12" y="36" width="216" height="16" rx="6"/><rect class="yes" x="12" y="36" width="${f((216 * 0.15) / 1.035)}" height="16" rx="6"/><text class="t" x="12" y="84">Assume no change</text><rect class="off" x="12" y="92" width="216" height="16" rx="6"/>`);
const panels = pic("p-panels", [0, 1, 2, 3].map((i) => `<rect class="${i ? "no" : "yes"}" x="${14 + i * 55}" y="26" width="44" height="80" rx="8"/><path d="${i ? `M${28 + i * 55} 58l16 16m0-16l-16 16` : `M${27 + i * 55} 67l7 7 13-15`}"/>`).join(""));

const chip = (v: Verdict) => `<span class="chip ${v}">${VERDICTS[v][0]}</span>`;
interface Tile {
  to: string;
  size?: "big" | "wide";
  colour: string;
  picture: string;
  who: string;
  verdict: Verdict;
  value: string;
  label: string;
}

/* ---------- The archived coating run ---------- */
const coatRun = (() => {
  const runs = coatRows.filter((r) => r.model === "layered" && r.r === 0.474 && r.days === 1 && r.n === 6 && r.step === 24);
  const best = runs.filter((r) => r.hit[5]).toSorted((a, b) => b.share[5]! - a.share[5]!)[0]!;
  if (runs.length !== 20 || runs.filter((r) => r.hit[5]).length !== 13 || !best.off || percent(best.share[5]!) !== "1.13%")
    throw Error("The coating record changed");
  return best;
})();
const coat: Coat[] = [{ at: -1, kept: 1, skin: true }, ...coatRun.rest.map((at, i) => ({ at, kept: Number(coatRun.share[i]!.toPrecision(5)), skin: coatRun.restore[i]! }))];

const signs = { up: now[0]!.toFixed(2), down: Math.abs(now[2]!).toFixed(2) };
quote("cooling-rate", `+${signs.up} → −${signs.down}`);

const tiles = (): Tile[] => [
  { to: "#foam-stage", size: "big", colour: "#ffb45c", picture: foamPicture(), who: "Cooling foam", verdict: "reversed", value: `+${signs.up} → −${signs.down} kJ/m²`, label: "The wax foam’s lead over plain foam, from the first touch to the third. The best foam on first touch isn’t always the best one to use." },
  { to: "#coating-stage", size: "wide", colour: "#bef264", picture: strandPicture(coatRun.share[5]!), who: "Reversible coating", verdict: "reversed", value: quote("coating-mechanics", "1.13%"), label: "of the original strands were left in the body’s weakest layer, in the best run that joined up again" },
  { to: "/notebook/thermal-memory/", colour: "#6ee7b7", picture: dots("p-dots", 135, 130, 15), who: "Melting blends", verdict: "mixed", value: quote("thermal-memory", "130 of 135"), label: "melting points forecast within 3 K, using only the pure ingredients’ data" },
  { to: "/notebook/acoustic/", colour: "#c4a7ff", picture: dots("p-dots", 66, 19, 11, 1), who: "Liquid mixtures", verdict: "mixed", value: quote("acoustic", "1 → 19 / 66").replace(" / ", " of "), label: "three-part mixtures forecast within every limit once a simpler mixture had been measured" },
  { to: "/research/#nitrogen", colour: "#5cc8ff", picture: structurePicture(), who: "Structure alone", verdict: "missed", value: "+35.5%", label: "error in nitrogen’s critical temperature when we start from the molecule and nothing measured" },
  { to: "/notebook/surface/", colour: "#f0abfc", picture: bandPicture(), who: "Surface tension", verdict: "mixed", value: quote("surface", "23.00–25.44", "23.00–25.44 mN/m"), label: "mN/m measured on the path we picked, which had to stay between 28 and 32" },
  { to: "/notebook/contact/", colour: "#a8e1ff", picture: twoBars, who: "Robot touch", verdict: "mixed", value: quote("contact", "0.150 K"), label: "average error on 240 touches, against 1.035 K for assuming the sensor never changes" },
  { to: "/notebook/heat-flow/", colour: "#ff8f70", picture: panels, who: "Heat-storing panels", verdict: "missed", value: quote("heat-flow", "1 of 4"), label: "measured panel runs met both of the targets set for the forecast" },
];
quote("contact", "1.035 K");
quote("surface", "28–32 mN/m");
for (const t of tiles()) {
  const slug = t.to.startsWith("/notebook/") ? t.to.split("/")[2]! : { "#foam-stage": "cooling-rate", "#coating-stage": "coating-mechanics" }[t.to];
  if (slug && card(slug).verdict !== t.verdict) throw Error("The verdict on " + slug + " changed");
}

export function findings() {
  return `<section class="finds" id="findings" aria-labelledby="findings-title"><div class="wrap">${head(
    "findings",
    "What we’ve found",
    "Some forecasts held. *Others surprised us.*",
    `Our lab notebook holds ${cards.length} studies. Here are eight results, good and bad. Every one opens the study or a model you can move.`,
  )}<ul class="bento">${tiles()
    .map(
      (t) =>
        `<li class="${t.size ?? ""}" style="--t:${t.colour}"><a href="${t.to}"><span class="bento-pic">${t.picture}</span><span class="bento-words"><span class="who">${t.who}${chip(t.verdict)}</span><b>${t.value}</b><span class="label">${t.label}</span></span></a></li>`,
    )
    .join("")}</ul><p class="fine">Forecasts here are estimates. Each tag gives the result of the whole study, and “Reversed” means a later run overturned the first answer.</p></div></section>`;
}

/* ---------- The three scenes ---------- */
function stage(o: {
  id: string;
  fig: string;
  colour: string;
  data?: string;
  eyebrow: string;
  heading: string;
  lede: string;
  scene: string;
  labels: string;
  panel: string;
  tone: string;
  out: string;
  strip: string;
  foot: string;
}) {
  return `<section class="stage" id="${o.id}" data-fig="${o.fig}" style="--chapter:${o.colour}" aria-labelledby="${o.id}-title"${o.data ?? ""}>
<div class="scene" role="img" aria-label="${escape(o.scene)}"><canvas></canvas><p class="hint" aria-hidden="true">${icon("redo")}Drag to turn it</p>${o.labels}</div>
<div class="wrap stage-in"><div class="stage-copy">${kick(o.eyebrow)}<h2 class="d2" id="${o.id}-title">${title(o.heading)}</h2><p class="lede">${escape(o.lede)}</p></div>
<div class="glass stage-panel">${o.panel}</div>
<div class="glass stage-out" data-tone="${o.tone}">${o.out}</div>
<div class="glass stage-strip">${o.strip}</div>
<div class="stage-foot">${o.foot}</div></div></section>`;
}
const label = (id: string, name: string, more = "", beside = false) => `<p class="mark3d" data-label="${id}"${beside ? " data-beside" : ""}><span>${name}${more}</span></p>`;
const play = `<button type="button" class="play" aria-label="Play">${icon("play")}${icon("pause")}</button>`;
const scrub = (name: string, max: number, value: number, picture: string, at: number, min = 0) =>
  `<div class="scrub">${picture}<i class="head" style="left:${f(at * 100)}%"></i><input type="range" aria-label="${name}" min="${min}" max="${max}" step="1" value="${value}"></div>`;
const estimated = '<span class="cs estimated">Estimated</span>';

function foamStage() {
  const o = outcome(now);
  const run = contacts(FOAMS.wax, { ...START, every: 10 });
  const total = PROTOCOL.contact * 3 + START.rest * 3;
  return stage({
    id: "foam-stage",
    fig: "stage-foam",
    colour: "#ffb45c",
    eyebrow: "Finding one · Cooling foam",
    heading: "The cooling foam *won once*.",
    lede: "Some foams hold tiny wax capsules that soak up heat as they melt. We simulated a warm probe touching one for five minutes, three times over. It took in more heat than plain foam on the first touch. By the second it had fallen behind, because the wax hadn’t frozen again.",
    scene: "Two blocks of foam under two warm probes. The left block holds wax capsules that turn from white to glowing amber as they melt, starting at the top. The right block is plain foam.",
    labels: label("wax", "Foam with wax") + label("plain", "Plain foam"),
    panel: `<p class="micro">Change the test</p>${range("rest", "Rest between touches", 60, 1800, 60, START.rest, minutes(START.rest))}${range("freeze", "Time the wax takes to freeze", 60, 1200, 60, START.freeze, minutes(START.freeze))}<p class="aside">The study used 5 min and 10 min. With a 10 min rest, or wax that freezes in 4 min, the foam stays ahead on every touch.</p>`,
    tone: o.tone,
    out: `<p class="word">${o.word}</p><p class="why">${o.why}</p><ul class="touches">${bars(now)}</ul><p class="aside">Extra heat the wax foam takes in, kJ/m²</p>`,
    strip: `<div class="when">${play}<p class="big"><b data-clock>0:00</b><span data-phase>Touch 1</span></p></div>${scrub("Time in the test", 1000, 0, `<svg viewBox="0 0 1000 100" preserveAspectRatio="none" aria-hidden="true">${chart(run.moments, total)}</svg>`, 0)}<p class="st-keys"><i class="down"></i>Probe touching <i class="melt"></i>Wax melted</p>`,
    foot: `${estimated}<span>Worked out in your browser from published foam properties, with assumed melting and freezing times. Nobody has measured these touches. The foam and capsules are drawn larger than life.</span>${study("cooling-rate")}`,
  });
}

const boxes = [crossing, bridge].map((r) => ({ side: r.length_A, split: r.split_after, at: r.activity_A3_inv, odds: r.unbiased_probability.map((p) => Number(p.toPrecision(8))) }));
const [small, large] = phaseData.boxes as [(typeof phaseData.boxes)[0], (typeof phaseData.boxes)[0]];
function gasStage() {
  const first = 7;
  const count = phaseData.activity_A3_inv.length;
  const x = (i: number) => (i / (count - 1)) * 1000;
  const y = (p: number) => 92 - p * 84;
  const line = (b: typeof small) => b.liquid.map((p, i) => `${i ? "L" : "M"}${f(x(i))} ${f(y(p))}`).join("");
  const share = (b: typeof small) => `${Math.round(b.liquid[first]! * 100)}%`;
  return stage({
    id: "gas-stage",
    fig: "stage-boxes",
    colour: "#5cc8ff",
    data: ` data-boxes='${JSON.stringify(boxes)}'`,
    eyebrow: "Finding two · From molecules to liquids",
    heading: "The bigger box *switches more sharply*.",
    lede: `To predict a liquid, you first have to know when its gas condenses. Molecules come and go in these two boxes of simulated nitrogen at ${phaseData.T_K.toFixed(0)} K. Push harder from outside and both spend more time as liquid. The bigger box makes the change over a narrower range.`,
    scene: "Two glass boxes of nitrogen molecules, one larger than the other. Each holds either a few scattered molecules, as a gas, or a dense crowd, as a liquid.",
    labels: label("0", `${small.length_A} Å box`, "<em data-state></em>") + label("1", `${large.length_A} Å box`, "<em data-state></em>"),
    panel: `<p class="micro">Why we simulate boxes</p><p class="say">With only the structure of N₂ to go on, our first forecast put nitrogen’s critical temperature <b>35.5% too high</b> and its boiling point <b>40.9% too high</b>.</p><p class="say">Comparing two sizes shows how much of an answer comes from the box and how much from the molecules.</p><a class="more" href="/research/#nitrogen">See both curves${icon("right")}</a>`,
    tone: "maybe",
    out: `<div class="pair"><p><b data-share>${share(small)}</b><span>of the time the small box is liquid</span></p><p><b data-share>${share(large)}</b><span>of the time the big box is liquid</span></p></div><p class="why">Going from 10% to 90% liquid takes ${small.width_J_mol.toFixed(0)} J/mol in the small box and ${large.width_J_mol.toFixed(0)} J/mol in the big one.</p>`,
    strip: `<div class="when"><p class="big"><b data-activity>${Math.round(phaseData.activity_A3_inv[first]! * 1e6)}</b><span>Outside push (activity, 10⁻⁶ Å⁻³)</span></p></div>${scrub("Outside push on the molecules, as activity", 717, 700, `<svg viewBox="0 0 1000 100" preserveAspectRatio="none" aria-hidden="true"><path class="guide" d="M0 8H1000M0 50H1000M0 92H1000"/><path class="c0" d="${line(small)}"/><path class="c1" d="${line(large)}"/></svg><svg class="marks" aria-hidden="true"><circle data-mark/><circle data-mark/></svg><span class="full" aria-hidden="true">100%</span><span class="none" aria-hidden="true">0%</span>`, first / (count - 1), 693)}<p class="st-keys"><i class="c0"></i>Small box, share of time liquid <i class="c1"></i>Big box</p>`,
    foot: `${estimated}<span>The time shares come from the archived simulation. Where each molecule sits and how quickly a box switches are drawn for the picture.</span><a class="more" href="${blob(originReport)}">Read the full record${icon("out")}</a>`,
  });
}

function coatStage() {
  const first = 6;
  const c = coat[first]!;
  const v = verdict(c);
  quote("coating-mechanics", "144 and 192");
  return stage({
    id: "coating-stage",
    fig: "stage-bonds",
    colour: "#bef264",
    data: ` data-coat='${JSON.stringify(coat)}'`,
    eyebrow: "Finding three · Reversible coating",
    heading: "It joined up again, *with new bonds*.",
    lede: "This soft coating is held together by bonds that open with heat and close as it cools. In the simulation its skin comes apart, then joins up again within half an hour. That looks like healing. But in the weakest layer of the body, only about 1 in 100 of the original strands survived.",
    scene: "A clear slab of coating on a metal plate, with a network of strands inside. Blue strands have held since the start. After heating, most are broken stubs and amber strands have grown in their place.",
    labels: label("skin", "Skin", "", true) + label("body", "Body", "", true),
    panel: `<p class="micro">What you’re looking at</p><ul class="st-legend"><li><i class="kept"></i>Has held since the start</li><li><i class="fresh"></i>Formed after the heat</li><li><i class="broke"></i>Broken, not joined up</li></ul><p class="say">We searched 144 designs and then 192 for one whose body kept a tenth of its original strands and whose skin got back half. <b>None did.</b></p>`,
    tone: v.tone,
    out: `<p class="word">${v.word}</p><p class="why">${v.why}</p><dl class="st-facts"><div><dt>Original strands left, weakest layer</dt><dd data-kept>${percent(c.kept)}</dd></div><div><dt>Skin joined up</dt><dd data-skin>${c.skin ? "Yes" : "No"}</dd></div></dl>`,
    strip: `<div class="when">${play}<p class="big"><b data-when>${when(c.at)}</b><span>Time since the film cooled</span></p></div>${scrub("Time since the film cooled", coat.length - 1, first, `<ol class="stops" aria-hidden="true">${coat.map((r, i) => `<li style="left:${f((i / (coat.length - 1)) * 100)}%">${["Start", "0", "5 min", "15 min", "30 min", "1 h", "2 h", "4 h", "8 h"][i]}</li>`).join("")}</ol>`, first / (coat.length - 1))}`,
    foot: `${estimated}<span>The strand shares are the archived simulation’s, for the best of the 13 runs in 20 that joined up again after two hours. The layout and the number of amber strands are drawn.</span>${study("coating-mechanics")}`,
  });
}

/* ---------- Dates, and which forecasts held ---------- */
const commit = (hash: string) => `${repo}/commit/${hash}`;
const DATES: [date: string, name: string, text: string, to: string][] = [
  ["28 Nov", "A plan, and its critics", "The project opens with a written design. Reviewers find the holes in it before any chemistry is coded.", commit("c36ad2fe")],
  ["30 Nov", "The first engine", "Rust code for elements, formulas, molecules and polymers, with a gate that recomputes a claim before accepting it.", commit("8a6921b1")],
  ["13 Dec", "The lab notebook opens", "Studies of foams, coatings, blends and liquids go in together, with their misses.", commit("1873cec0")],
  ["14 Dec", "Blends that melt on cue", "Melting points of two-part blends hold up on six papers. The same model fails under pressure.", "/notebook/thermal-memory/"],
  ["15 Dec", "We audit ourselves", "Our list of trials was rebuilt after scoring, so it can’t show which forecasts came first. We now say so.", blob("docs/lab-notebook/TRIALS.toml")],
  ["20 Dec", "Down to the molecule", "Nitrogen and hydrogen from structure alone. Nitrogen misses all three limits.", "/research/#nitrogen"],
  ["22 Dec", "A blunt review", "Checking a weighing works today. Choosing a cooling foam or trusting a coating doesn’t.", blob(realityCheck)],
  ["Next", "Touch the same foam twice", "Measure how the wax freezes, then press the same piece of foam again. It’s the test our foam result needs most.", "#foam-stage"],
];
const review = readFileSync(join(root, realityCheck), "utf8").replace(/\s+/g, " ");
if (!review.includes("A formulator can catch a bad weighing today. A formulator cannot yet use this system to choose a cooling foam or qualify a coating against tack."))
  throw Error("The review’s conclusion changed");

type Score = [what: string, result: string, limit: string, to: string];
const scores = (): { held: Score[]; missed: Score[] } => ({
  held: [
    ["Melting points of two-part blends", quote("thermal-memory", "130 of 135 within 3 K", "130 of 135"), "needed 75%", "/notebook/thermal-memory/"],
    ["Liquidus temperatures with pure-component data held back", quote("thermal-memory-extension", "24 of 31 within 3 K", "24 of 31"), quote("thermal-memory-extension", "needed 75% overall (19/26 octadecane, 5/5 butyl stearate)", "19 of 26"), "/notebook/thermal-memory-extension/"],
    ["Bubble points of liquid pairs", quote("surface", "4 of 5 systems"), "passed", "/notebook/surface/"],
    ["What a sensor in a robot’s contact pad reads", quote("contact", "0.150 K off", "0.150 K"), "limit 0.5 K", "/notebook/contact/"],
    ["Gel temperature, first lab", quote("coating-kinetics", "3.43 °C off", "3.43 °C"), "limit 5 °C", "/notebook/coating-kinetics/"],
    ["Hydrogen’s critical temperature, structure alone", "13.3% low", "limit 15%, but its boiling check has no reference", blob(originReport)],
  ],
  missed: [
    ["Nitrogen’s critical temperature, structure alone", "35.5% high", "limit 15%", blob(originReport)],
    ["Nitrogen’s boiling point, structure alone", "40.9% high", "limit 15%", blob(originReport)],
    ["Melting points of blends under pressure", quote("thermal-memory", "76 of 117 within 3 K", "76 of 117"), "needed 75%", "/notebook/thermal-memory/"],
    ["When acid blends start to melt", quote("contact", "0 of 42 within 2 K", "0/42 onsets within 2 K"), "failed", "/notebook/contact/"],
    ["Gel temperature, second lab", quote("coating-kinetics", "9.52 °C off", "9.52 °C"), "failed", "/notebook/coating-kinetics/"],
    ["Surface tension of liquid blends", quote("surface", "1 of 4 groups", "1 of 4 groups"), "within 2 mN/m", "/notebook/surface/"],
    ["Panels that store heat", quote("heat-flow", "1 of 4 runs", "1 of 4"), "needed both targets", "/notebook/heat-flow/"],
  ],
});

export function progress() {
  const { held, missed } = scores();
  const column = (name: string, tone: string, rows: Score[]) =>
    `<div class="col" data-tone="${tone}"><h3><b>${rows.length}</b>${name}</h3><ul>${rows
      .map(([what, result, limit, to]) => `<li><a href="${to}"><span>${what}</span><b>${result}</b><small>${limit}</small></a></li>`)
      .join("")}</ul></div>`;
  return `<section class="prog" id="progress" aria-labelledby="progress-title"><div class="wrap">${head(
    "progress",
    "Where it stands",
    "Weeks of work, *misses included*.",
    "The dates are when each piece entered the public repository. Below them are thirteen forecasts and how each did against its limit. The notebook has the rest, with the data and the scoring.",
  )}<ol class="dates">${DATES.map(
    ([date, name, text, to]) => `<li${date === "Next" ? ' class="next"' : ""}><a href="${to}"><time>${date}</time><b>${name}</b><span>${text}</span></a></li>`,
  ).join("")}</ol><div class="tallies">${column("met the limit", "yes", held)}${column("missed", "no", missed)}</div><p class="fine">The analyst reports keeping the measured answers hidden until each forecast was fixed. The archive can’t prove that order. No forecast made from structure alone has yet succeeded in a fresh test.</p></div></section>`;
}

/** The whole story, as one chapter of the page. */
export const research = () => `<div class="story" data-chapter="findings" style="--chapter:#ffb45c">${findings()}${foamStage()}${gasStage()}${coatStage()}${progress()}</div>`;
