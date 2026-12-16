/**
 * The /uses/ page: what FrankenChemistry does for chemists, researchers and chemical companies, shown on chemistry they
 * already use. Every structure, coefficient, molar mass, ID, verdict and refusal on it is the shipping engine's answer,
 * computed when the page is built (`usesData`); `uses.test.ts` asks the engine again and compares. The roles section
 * marks each step as running on the site today, recorded in the notebook, or planned, with its milestone.
 */
import { codes, crates, engineKB, recipeToml, rustAtBuild, safe, wasmBytes, weighingToml } from "./facts";
import { depict, type Graph } from "./depict";
import { escape } from "./html";
import { cards } from "./notebook";
import { icon, title } from "./parts";
import { ref } from "./plan";
import { admitText, FOAM, foamArgs, historyText, ivHtml, SEGMENTS, weighOutcome, weighText } from "./figures/shared";

type Icon = Parameters<typeof icon>[0];
type Json = Record<string, any>;

/* ---------- Reactions ---------- */

export const INDUSTRIES = {
  polymers: ["Polymers and coatings", "#fbbf24"],
  construction: ["Cement, glass and metals", "#e2c08d"],
  nitrogen: ["Fertiliser and nitrogen", "#6ee7b7"],
  energy: ["Energy and fuels", "#ff8f70"],
  acids: ["Electrochemistry and acids", "#5cc8ff"],
  isotopes: ["Isotope tracers", "#c4a7ff"],
} as const;
export type Industry = keyof typeof INDUSTRIES;

export const REACTIONS: { name: string; k: Industry; left: string[]; right: string[]; note: string }[] = [
  { name: "Urethane link", k: "polymers", left: ["C8H12N2O2", "C4H10O"], right: ["C16H32N2O4"], note: "Each isocyanate group of HDI meets an alcohol and becomes a urethane link, the bond that gives polyurethane its name." },
  { name: "Foam blowing", k: "polymers", left: ["C9H6N2O2", "H2O"], right: ["C7H10N2", "CO2"], note: "Water turns the isocyanate groups of TDI into amines and carbon dioxide, the gas that raises a flexible foam." },
  { name: "Epoxy meets amine", k: "polymers", left: ["C21H24O4", "C2H8N2"], right: ["C23H32N2O4"], note: "The first step of an amine cure: ethylenediamine opens one epoxide ring of DGEBA." },
  { name: "Polyester step", k: "polymers", left: ["C6H10O4", "C2H6O2"], right: ["C8H14O5", "H2O"], note: "Adipic acid and ethylene glycol form one ester link and release water, a step toward a polyester polyol." },
  { name: "Cement sets", k: "construction", left: ["Ca3SiO5", "H2O"], right: ["Ca3Si2O7·4H2O", "Ca(OH)2"], note: "Alite hydration with an idealised calcium silicate hydrate: the main reaction that sets Portland cement." },
  { name: "Lime kiln", k: "construction", left: ["CaCO3"], right: ["CaO", "CO2"], note: "Calcining limestone to quicklime releases carbon dioxide from the rock itself." },
  { name: "Soda-lime glass", k: "construction", left: ["SiO2", "Na2CO3"], right: ["Na2SiO3", "CO2"], note: "Soda ash fluxes sand to sodium silicate on the way to window and bottle glass." },
  { name: "Thermite weld", k: "construction", left: ["Al", "Fe2O3"], right: ["Al2O3", "Fe"], note: "Aluminium reduces iron oxide and leaves molten iron, hot enough to weld rail." },
  { name: "Haber-Bosch ammonia", k: "nitrogen", left: ["N2", "H2"], right: ["NH3"], note: "Nitrogen and hydrogen to ammonia, the starting point for most nitrogen fertiliser." },
  { name: "Ostwald oxidation", k: "nitrogen", left: ["NH3", "O2"], right: ["NO", "H2O"], note: "Ammonia burned over platinum gauze to nitric oxide, the first step to nitric acid." },
  { name: "Ammonium nitrate", k: "nitrogen", left: ["NH4NO3"], right: ["N2", "O2", "H2O"], note: "One route by which ammonium nitrate decomposes, the hazard behind its storage rules." },
  { name: "Steam reforming", k: "energy", left: ["CH4", "H2O"], right: ["CO", "H2"], note: "Methane and steam to synthesis gas, the main industrial route to hydrogen." },
  { name: "Octane burns", k: "energy", left: ["C8H18", "O2"], right: ["CO2", "H2O"], note: "The reference hydrocarbon of gasoline, burned completely to carbon dioxide and water." },
  { name: "Photosynthesis", k: "energy", left: ["CO2", "H2O"], right: ["C6H12O6", "O2"], note: "The overall equation for photosynthesis, the reverse of burning glucose." },
  { name: "Chlor-alkali cell", k: "acids", left: ["NaCl", "H2O"], right: ["NaOH", "Cl2", "H2"], note: "Brine electrolysis to caustic soda, chlorine and hydrogen." },
  { name: "Contact process", k: "acids", left: ["SO2", "O2"], right: ["SO3"], note: "Sulfur dioxide to sulfur trioxide over vanadium oxide, the core of sulfuric acid production." },
  { name: "Solvay soda ash", k: "acids", left: ["NaCl", "CaCO3"], right: ["Na2CO3", "CaCl2"], note: "The net reaction of the Solvay process, with every intermediate cancelled out." },
  { name: "Dichromate titration", k: "acids", left: ["Cr2O7-2", "Fe+2", "H+1"], right: ["Cr+3", "Fe+3", "H2O"], note: "The classic titration for iron, balanced for charge as well as for atoms." },
  { name: "Carbon-13 tracer", k: "isotopes", left: ["[13]CH4", "O2"], right: ["[13]CO2", "H2O"], note: "A labelled methane burned: carbon-13 is balanced as its own species, apart from ordinary carbon." },
  { name: "Heavy water", k: "isotopes", left: ["[2]H2", "O2"], right: ["[2]H2O"], note: "Deuterium gas to heavy water, with the hydrogen-2 label kept separate from ordinary hydrogen." },
];

/* ---------- Molecules ---------- */

export const MOLECULES: { name: string; group: string; smiles: string }[] = [
  { name: "TDI (2,4-isomer)", group: "Isocyanates", smiles: "Cc1ccc(N=C=O)cc1N=C=O" },
  { name: "4,4′-MDI", group: "Isocyanates", smiles: "O=C=Nc1ccc(Cc2ccc(N=C=O)cc2)cc1" },
  { name: "HDI", group: "Isocyanates", smiles: "O=C=NCCCCCCN=C=O" },
  { name: "IPDI", group: "Isocyanates", smiles: "CC1(C)CC(CC(C)(CN=C=O)C1)N=C=O" },
  { name: "Glycerol", group: "Polyols", smiles: "OCC(O)CO" },
  { name: "1,4-Butanediol", group: "Polyols", smiles: "OCCCCO" },
  { name: "Trimethylolpropane", group: "Polyols", smiles: "CCC(CO)(CO)CO" },
  { name: "Bisphenol A", group: "Epoxy", smiles: "CC(C)(c1ccc(O)cc1)c1ccc(O)cc1" },
  { name: "Epichlorohydrin", group: "Epoxy", smiles: "ClCC1CO1" },
  { name: "DGEBA", group: "Epoxy", smiles: "CC(C)(c1ccc(OCC2CO2)cc1)c1ccc(OCC2CO2)cc1" },
  { name: "Styrene", group: "Monomers", smiles: "C=Cc1ccccc1" },
  { name: "Methyl methacrylate", group: "Monomers", smiles: "C=C(C)C(=O)OC" },
  { name: "HEMA", group: "Monomers", smiles: "C=C(C)C(=O)OCCO" },
  { name: "ε-Caprolactone", group: "Monomers", smiles: "O=C1CCCCCO1" },
  { name: "Adipic acid", group: "Monomers", smiles: "OC(=O)CCCCC(=O)O" },
  { name: "Lactic acid", group: "Bio-based", smiles: "CC(O)C(=O)O" },
  { name: "L-Lactic acid", group: "Bio-based", smiles: "C[C@H](O)C(=O)O" },
  { name: "n-Octadecane", group: "Heat storage", smiles: "CCCCCCCCCCCCCCCCCC" },
  { name: "Sodium acetate", group: "Heat storage", smiles: "CC(=O)[O-].[Na+]" },
  { name: "n-Butyl acetate", group: "Solvents and resins", smiles: "CCCCOC(C)=O" },
  { name: "Urea", group: "Solvents and resins", smiles: "NC(=O)N" },
  { name: "Caffeine", group: "Pharma and flavour", smiles: "Cn1cnc2c1c(=O)n(C)c(=O)n2C" },
  { name: "Ibuprofen", group: "Pharma and flavour", smiles: "CC(C)Cc1ccc(cc1)C(C)C(=O)O" },
  { name: "Menthol", group: "Pharma and flavour", smiles: "CC(C)C1CCC(C)CC1O" },
];

/* ---------- The engine's answers ---------- */

/** The ledger row for net charge. */
export const CHARGE = "charge";
/** Element counts from the engine's own formula reading, keyed by symbol with any isotope label, plus net charge. */
function counts(e: ReturnType<typeof rustAtBuild>, species: string, times: bigint, into: Map<string, bigint>) {
  const r = e.formula([species]);
  if (r.status !== 0) throw Error(`the formula reader refused ${species}: ${r.line}`);
  for (const a of r.json.atoms as { symbol: string; isotope: number | null; count: string }[]) {
    const key = a.isotope === null ? a.symbol : `[${a.isotope}]${a.symbol}`;
    into.set(key, (into.get(key) ?? 0n) + BigInt(a.count) * times);
  }
  const q = BigInt(String(r.json.charge ?? "0"));
  if (q !== 0n) into.set(CHARGE, (into.get(CHARGE) ?? 0n) + q * times);
  if (into.get(CHARGE) === 0n) into.delete(CHARGE);
  return r.json;
}

/**
 * A formula in Hill order, from the engine's formula string: carbon, then hydrogen, then the rest alphabetically, or
 * all alphabetically when there is no carbon. An isotope label sorts with its element, after the unlabelled atoms, and
 * the engine's trailing net charge (sign first, as in `O4S-2`) is kept.
 */
export function hill(formula: string) {
  const charge = /[+-]\d*$/.exec(formula)?.[0] ?? "";
  const body = charge ? formula.slice(0, -charge.length) : formula;
  const parts = [...body.matchAll(/(?:\[(\d+)\])?([A-Z][a-z]?)(\d*)/g)].map((m) => ({ iso: m[1] ?? "", el: m[2]!, n: m[3] || "1" }));
  const carbon = parts.some((p) => p.el === "C");
  const rank = (p: (typeof parts)[number]) => (carbon ? (p.el === "C" ? "0" : p.el === "H" ? "1" : "2" + p.el) : p.el);
  const order = (a: (typeof parts)[number], b: (typeof parts)[number]) =>
    rank(a) < rank(b) ? -1 : rank(a) > rank(b) ? 1 : Number(a.iso || 0) - Number(b.iso || 0);
  return parts.sort(order).map((p) => (p.iso ? `[${p.iso}]` : "") + p.el + (p.n === "1" ? "" : p.n)).join("") + charge;
}

/** A formula as HTML: counts as subscripts, isotope labels and charges as superscripts. */
export function fhtml(f: string) {
  const charge = /([+-])(\d*)$/.exec(f);
  const body = charge ? f.slice(0, -charge[0].length) : f;
  const html = escape(body)
    .replace(/\[(\d+)\]/g, "<sup>$1</sup>")
    .replace(/(?<=[A-Za-z)])(\d+)/g, "<sub>$1</sub>");
  if (!charge) return html;
  const n = charge[2] && charge[2] !== "1" ? charge[2] : "";
  return `${html}<sup>${n}${charge[1] === "-" ? "−" : "+"}</sup>`;
}

/** Escape text, then set the claim-state name Verified in code style wherever it appears. */
const state = (t: string) => escape(t).replace(/\bVerified\b/g, "<code>Verified</code>");
const short = (id: string, n = 10) => id.replace(/^fchem:[a-z-]+:/, "").slice(0, n);
const WORDS = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty", "twenty-one", "twenty-two", "twenty-three", "twenty-four", "twenty-five", "twenty-six", "twenty-seven", "twenty-eight", "twenty-nine", "thirty"];
/** A count as a capitalised word, for a heading. */
const Count = (n: number) => {
  const w = WORDS[n];
  if (!w) throw Error(`no word for ${n}`);
  return w[0]!.toUpperCase() + w.slice(1);
};
/** The water reading of the illustrative batch that one calibration explains, in milligrams. */
export const BATCH_MG = 60;
/** The reading at which every line still passes alone but the batch conflicts. */
export const JOINT_MG = 61;

/** The engine's balance of one reaction, with every element, isotope label and net charge recounted on both sides. */
export function balanced<R extends { name: string; left: string[]; right: string[] }>(e: ReturnType<typeof rustAtBuild>, r: R) {
  const a = e.formula(["--balance", ...r.left, "--to", ...r.right]);
  if (a.status !== 0) throw Error(`${r.name} did not balance: ${a.line}`);
  const j = a.json as Json;
  const coef = [...j.reactants, ...j.products].map((t: Json) => String(t.coefficient));
  const left = new Map<string, bigint>();
  const right = new Map<string, bigint>();
  r.left.forEach((s, i) => counts(e, s, BigInt(coef[i]!), left));
  r.right.forEach((s, i) => counts(e, s, BigInt(coef[r.left.length + i]!), right));
  const keys = [...new Set([...left.keys(), ...right.keys()])];
  for (const k of keys) if ((left.get(k) ?? 0n) !== (right.get(k) ?? 0n)) throw Error(`${r.name}: ${k} does not balance`);
  return { ...r, coef, cert: String(j.certificate.hash), ledger: keys.map((k) => [k, left.get(k)!] as const) };
}

export function usesData() {
  const e = rustAtBuild();
  const reactions = REACTIONS.map((r) => balanced(e, r));
  const molecules = MOLECULES.map((m) => {
    const r = e.smiles(m.smiles);
    if (r.status !== 0) throw Error(`${m.name} was refused: ${r.line}`);
    const j = r.json as Json;
    return {
      ...m,
      id: String(j.molecule_id),
      formula: hill(String(j.formula)),
      mass: [String(j.molar_mass.lo), String(j.molar_mass.hi)] as [string, string],
      stereo: (j.stereo as Graph["stereo"]).map((s) => s.state),
      svg: depict(j as unknown as Graph, { label: `${m.name}, drawn from the graph the SMILES reader returned` }),
    };
  });
  // The identity chain, one coating from its solvent molecule to an admitted claim.
  const solvent = e.smiles("CCCCOC(C)=O").json as Json;
  const recipe = e.recipe(recipeToml).json as Json;
  const batch = e.weighed(weighText(recipeToml, weighingToml, BATCH_MG));
  const damp = e.history(historyText(["damp", "bake"])).json as Json;
  const bake = e.history(historyText(["bake", "damp"])).json as Json;
  const claim = e.admit(admitText("C6H12O2", "honest")).json as Json;
  if (!solvent.ok || !recipe.ok || weighOutcome(batch.json) !== "ok" || !damp.ok || !bake.ok || claim.colour !== "Verified")
    throw Error("the identity chain no longer computes");
  const chain = {
    molecule: String(solvent.molecule_id),
    reaction: reactions[0]!,
    formulation: String(recipe.formulation_id),
    slots: (recipe.slots as unknown[]).length,
    steps: Number(recipe.route.operation_count),
    route: String(recipe.route.id),
    batch: String((batch.json as Json).command_match.status),
    exposures: [String(damp.id), String(bake.id)] as const,
    claim: { receipt: String(claim.receipt), lo: String(claim.recomputed.exact_lo), hi: String(claim.recomputed.exact_hi) },
  };
  const catches = mistakes(e);
  const imports = WebAssembly.Module.imports(new WebAssembly.Module(wasmBytes)).length;
  return { reactions, molecules, chain, catches, imports };
}

/* ---------- Mistakes it catches ---------- */

type Catch = { title: string; input: string; kind: "refused" | "read" | "flagged" | "conflict"; code: string; said: string; fix?: string; note: string };

function refusal(a: { status: number; json: Json; line: string }, what: string) {
  if (a.status !== 2 || a.json.ok !== false) throw Error(`${what} was not refused: ${a.line}`);
  return { code: String(a.json.code), reason: String(a.json.reason), next: String((a.json.next_actions as string[])[0] ?? ""), offset: a.json.offset as number | undefined };
}

function mistakes(e: ReturnType<typeof rustAtBuild>): Catch[] {
  const out: Catch[] = [];
  const dry = refusal(e.pu(foamArgs(null, FOAM.index, "tdi")), "the dry dose");
  out.push({ title: "Water left out of a foam dose", input: `polyol 100 g, OH ${FOAM.polyol.slice(2).join("–")} · TDI 80/20 · index ${FOAM.index} · water: not stated`, kind: "refused", code: dry.code, said: dry.next, note: "A dose computed without the water comes out short, because water uses up isocyanate too." });
  const co2 = refusal(e.formula(["--balance", "C9H6N2O2", "H2O", "--to", "C7H10N2"]), "the missing CO2");
  out.push({ title: "CO₂ left out of the blowing reaction", input: "C9H6N2O2 + H2O → C7H10N2", kind: "refused", code: co2.code, said: co2.reason, note: "No coefficients exist, so none are invented. The balancer cannot supply chemistry that was left out." });
  const two = refusal(e.formula(["--balance", "H2", "O2", "--to", "H2O", "H2O2"]), "two reactions");
  out.push({ title: "Two reactions written as one", input: "H2 + O2 → H2O + H2O2", kind: "refused", code: two.code, said: two.reason, note: "Infinitely many balances fit. Picking one would be a guess, so the engine asks which reaction you mean." });
  const cement = refusal(e.formula(["--balance", "Ca3SiO5", "H2O", "--to", "Ca3Si2O7H8", "Ca(OH)2"]), "the cement typo");
  const fixed = e.formula(["--balance", "Ca3SiO5", "H2O", "--to", "Ca3Si2O7·4H2O", "Ca(OH)2"]).json as Json;
  const fc = [...fixed.reactants, ...fixed.products].map((t: Json) => t.coefficient);
  out.push({ title: "A hydrate formula missing four oxygens", input: "Ca3SiO5 + H2O → Ca3Si2O7H8 + Ca(OH)2", kind: "refused", code: cement.code, said: cement.reason, fix: `Written as ${fhtml("Ca3Si2O7")}·4${fhtml("H2O")}, it balances ${fc.slice(0, 2).join(" + ")} → ${fc.slice(2).join(" + ")}.`, note: "We made this slip ourselves while writing this page. The balancer caught it." });
  const heavy = refusal(e.formula(["D2O"]), "D2O");
  const label = e.formula(["[2]H2O"]).json as Json;
  out.push({ title: "Heavy water written as D₂O", input: "D2O", kind: "refused", code: heavy.code, said: heavy.reason, fix: `Enter <code>[2]H2O</code> for ${fhtml("[2]H2O")}. The reader counts ${label.atoms.map((a: Json) => `${a.count} × ${a.isotope ? `<sup>${a.isotope}</sup>` : ""}${a.symbol}`).join(", ")}.`, note: "Isotopes are given as mass numbers, never guessed from a nickname, and a balance keeps each label as its own species." });
  const sulfate = e.formula(["SO42-"]).json as Json;
  if (!sulfate.ok) throw Error("SO42- should read as a formula");
  const read = sulfate.atoms.map((a: Json) => `${a.symbol}${a.count === "1" ? "" : a.count}`).join("");
  out.push({ title: "Sulfate written SO42−", input: "SO42-", kind: "read", code: `${read} · charge ${sulfate.charge}`, said: `Read exactly as written: ${sulfate.atoms.map((a: Json) => `${a.count} ${a.symbol}`).join(", ")}, charge ${sulfate.charge}.`, fix: `Enter <code>SO4-2</code> for ${fhtml("SO4-2")}, with the charge sign first.`, note: "It shows you what it read instead of guessing what you meant, so a 42-oxygen sulfate is plain to see." });
  const five = refusal(e.smiles("C(C)(C)(C)(C)C"), "five bonds");
  out.push({ title: "Five bonds on one carbon", input: "C(C)(C)(C)(C)C", kind: "refused", code: five.code, said: five.reason, note: "The SMILES reader never adds or removes hydrogens or charges to make a structure fit." });
  const ring = refusal(e.smiles("C1CC"), "the open ring");
  out.push({ title: "A ring that never closes", input: "C1CC", kind: "refused", code: ring.code, said: ring.reason, note: `The refusal gives byte ${ring.offset}, where the ring opens, and adds nothing to close it.` });
  const gpc = refusal(e.mwd("weight\n\n100 1\n300 1"), "the uncalibrated trace");
  out.push({ title: "A GPC trace with no calibration", input: "weight fractions · standard: not stated", kind: "refused", code: gpc.code, said: gpc.reason, note: "Mn and Mw depend on what the column was calibrated against. A trace that does not say gets no averages." });
  const joint = e.weighed(weighText(recipeToml, weighingToml, JOINT_MG));
  if (weighOutcome(joint.json) !== "joint") throw Error("the 61 mg batch should conflict jointly");
  out.push({ title: "Every weighing passes, the batch does not", input: `illustrative coating batch · water read ${JOINT_MG} mg`, kind: "conflict", code: `command match: ${(joint.json as Json).command_match.status}`, said: `Each reading on its own: ${(joint.json as Json).command_match.all_slots_individually_compatible ? "compatible" : "incompatible"}. All readings under one balance calibration: ${(joint.json as Json).command_match.status}.`, note: "A line-by-line tolerance check would pass this batch. No single calibration of the balance explains every reading at once." });
  const model = refusal(e.admit(admitText("C6H12O2", "model")), "the model claim");
  out.push({ title: "A model’s estimate offered as a checked value", input: "molar mass of C6H12O2 · evidence: model output", kind: "refused", code: model.code, said: model.reason, note: "Only a molar mass that the verifier recomputes from the atomic-weight table can be labelled Verified." });
  const lactic = e.smiles("CC(O)C(=O)O").json as Json;
  const levo = e.smiles("C[C@H](O)C(=O)O").json as Json;
  const unstated = (lactic.stereo as Graph["stereo"]).filter((s) => s.state === "unspecified").length;
  if (!unstated || lactic.molecule_id === levo.molecule_id) throw Error("lactic acid should keep its stereocentre unstated and its own ID");
  out.push({ title: "Stereochemistry left unstated", input: "CC(O)C(=O)O", kind: "flagged", code: `${unstated} stereocentre${unstated === 1 ? "" : "s"} unstated`, said: `Accepted, with the stereocentre marked unspecified. MoleculeId ${short(String(lactic.molecule_id))}…, where L-lactic acid has ${short(String(levo.molecule_id))}….`, note: "An unstated centre is recorded as unknown, never filled in with a default." });
  return out;
}

/* ---------- Roles ---------- */

type Step = [text: string, status: "live" | "recorded" | "planned" | "example", where: string, to: string];
const ROLES: { id: string; who: string; glyph: Icon; tone: string; promise: string; steps: Step[] }[] = [
  {
    id: "chemists",
    who: "Formulation chemists",
    glyph: "plant",
    tone: "#fbbf24",
    promise: "Recipes in the units on your datasheets, with the datasheet ranges carried through and the arithmetic behind every gram.",
    steps: [
      ["Dose the isocyanate from OH number, NCO % and index, with the water counted", "live", "Live on the home page", "/#fig-hero"],
      ["Compile a whole recipe file to content IDs and the achieved index range", "live", "Live on the home page", "/#compiler"],
      ["Check a weighed batch against its recipe as a whole, not line by line", "live", "Live on the home page", "/#weigh"],
      ["Balance blowing, curing and side reactions in whole numbers", "live", "Live on the home page", "/#balance"],
      ["Score a cooling foam on heat absorbed at touch, latent capacity, stiffness and density together", "planned", "Milestones M1 coupon, M2 foam", ref("5")],
    ],
  },
  {
    id: "researchers",
    who: "Researchers and materials scientists",
    glyph: "test",
    tone: "#5cc8ff",
    promise: "Results that say how they were obtained, and forecasts that are scored against simple controls.",
    steps: [
      ["Give every structure a MoleculeId that ignores how the SMILES was spelled", "live", "Live on the home page", "/#molecules"],
      ["Compute Mn, Mw and Đ as fractions, with the trace’s basis and calibration attached", "live", "Live on the home page", "/#gpc"],
      ["Record exposure order, so damp-then-bake and bake-then-damp are different specimens", "live", "Live on the home page", "/#history"],
      [`Compare forecasts with published measurements and simple controls, across ${cards.length} studies`, "recorded", "In the lab notebook", "/notebook/"],
      ["Build a DMA master curve only after time-temperature superposition passes a test", "planned", "Milestones M1 fitters, M2 WLF", ref("5")],
    ],
  },
  {
    id: "companies",
    who: "Quality, R&D and technical leaders",
    glyph: "claim",
    tone: "#6ee7b7",
    promise: "Numbers you can pass between sites, suppliers and customers without losing what they mean.",
    steps: [
      ["Release a batch only when one balance calibration explains every reading", "live", "Live on the home page", "/#weigh"],
      ["Compare recipes between sites by FormulationId: change an amount and the ID changes", "live", "Live on the home page", "/#compiler"],
      ["Label each number as measured, computed or recomputed, with what it may decide", "example", "Worked examples on the home page", "/#passport"],
      ["Ask a durability question and get a costed measurement plan instead of a guess", "recorded", "Recorded coating journey", "/#replay"],
      ["Prove when no foam in a family can reach a target, and by how much it misses", "planned", "Milestone M3", ref("5")],
    ],
  },
  {
    id: "agents",
    who: "Teams building AI lab agents",
    glyph: "agent",
    tone: "#c4a7ff",
    promise: "An interface made for software: one JSON line per call, and refusals an agent can act on.",
    steps: [
      ["Call the calculators from the browser and read their JSON responses", "live", "Live on the home page", "/#agent"],
      [`Branch on ${codes.size} typed refusal codes, each with next actions`, "live", "Catalogued on the home page", "/#codes"],
      ["Test an agent’s verdicts against planted foils that reward shortcuts", "recorded", "Recorded coating journey", "/#foils"],
      ["Screen hundreds of polyols with group-contribution Tg, ranked beside a null comparator", "planned", "Milestone M1", ref("5")],
    ],
  },
];
const STATUS: Record<Step[1], [string, string]> = {
  live: ["Runs today", "live"],
  example: ["Worked example", "example"],
  recorded: ["Recorded", "recorded"],
  planned: ["Planned", "planned"],
};

/* ---------- Rendering ---------- */

const head = (id: string, kick: string, heading: string, lede: string) =>
  `<div class="sec-head wide"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>${escape(kick)}</p><h2 class="d2" id="${id}-title">${title(heading)}</h2><p class="lede">${escape(lede)}</p></div></div>`;

function hero(d: ReturnType<typeof usesData>) {
  const doors: [string, Icon, string, string, string][] = [
    ["chemists", "plant", "#fbbf24", "For chemists", "Doses with their ranges, balanced reactions and batch checks in the units you already use."],
    ["researchers", "test", "#5cc8ff", "For researchers", "Identities, averages and exposure histories that keep their method attached."],
    ["companies", "claim", "#6ee7b7", "For chemical companies", "Recipes and results that travel between sites and teams with their meaning intact."],
  ];
  const tally: [string, string][] = [
    [String(d.reactions.length), "reactions balanced, plant to lab"],
    [String(d.molecules.length), "molecules identified and drawn"],
    [String(d.catches.length), "lab mistakes caught"],
    [String(d.imports), "imports, so no network access"],
  ];
  return `<section class="u-hero" id="uses" aria-labelledby="uses-title"><div class="u-glow" aria-hidden="true"></div><div class="wrap">
<p class="pill"><span class="joint on" aria-hidden="true"></span>Uses<i></i>Computed by the Rust engine<i></i>When this page was built</p>
<h1 class="d1" id="uses-title">${title("What it does for *your lab*.")}</h1>
<p class="lede">Here is FrankenChemistry at work on chemistry you already use: isocyanates and polyols, cement and fertiliser, epoxies, solvents and isotope tracers. Every structure, coefficient, molar mass, ID and refusal below is an answer from the project’s Rust engine.</p>
<ul class="u-doors">${doors
    .map(([id, glyph, tone, name, line]) => `<li style="--t:${tone}"><a href="#${id}"><span class="u-ico" aria-hidden="true">${icon(glyph)}</span> <b>${escape(name)}</b> <span>${escape(line)}</span> ${icon("down")}</a></li>`)
    .join("")}</ul>
<ul class="u-tally">${tally.map(([n, label]) => `<li><b>${n}</b> <span>${escape(label)}</span></li>`).join("")}</ul></div></section>`;
}

function chain(d: ReturnType<typeof usesData>) {
  const c = d.chain;
  const r = c.reaction;
  const terms = (species: string[], coef: string[]) => species.map((s, i) => (coef[i] === "1" ? "" : coef[i] + " ") + fhtml(s)).join(" + ");
  const seg = (id: string, lower = false) => {
    const label = SEGMENTS.find((s) => s[0] === id)![1];
    return escape(lower ? label[0]!.toLowerCase() + label.slice(1) : label);
  };
  // Each node: icon, step, what it is, its input as HTML, the engine's output, and the badge class.
  const nodes: [Icon, string, string, string, string, string][] = [
    ["layers", "Structure", "n-butyl acetate, the coating’s solvent", "CCCCOC(C)=O", `MoleculeId ${short(c.molecule)}…`, "computed"],
    ["scale", "Reaction", "The urethane link, modelled on HDI", `${terms(r.left, r.coef)} → ${terms(r.right, r.coef.slice(r.left.length))}`, `Certificate ${short(r.cert)}…`, "computed"],
    ["engine", "Recipe", "An illustrative two-pack coating", `${c.slots} ingredients · ${c.steps} route steps`, `FormulationId ${short(c.formulation)}…`, "computed"],
    ["drill", "Batch", "The weighed batch record", `water read ${BATCH_MG} mg`, `Command match: ${c.batch}`, "computed"],
    ["redo", "Exposure", "Damp heat, then a bake", `${seg("damp")}, then ${seg("bake", true)}`, `ExposureId ${short(c.exposures[0])}…`, "computed"],
    ["claim", "Claim", "Molar mass of C₆H₁₂O₂", `${ivHtml([c.claim.lo, c.claim.hi], 3)} g/mol`, `Verified · receipt ${short(c.claim.receipt)}…`, "verified"],
  ];
  return `<section class="u-chain" id="chain" aria-labelledby="chain-title"><div class="wrap">${head(
    "chain",
    "One chain of receipts",
    "From a molecule to a *claim*, by content address.",
    "Each record is named by a hash of its content: the molecule, the balance, the recipe, the exposure history and the admitted claim. Change an amount and the FormulationId changes. Swap the damp and bake steps and the exposure ID changes. The IDs below belong to one illustrative coating, its solvent, and a model of the urethane link that cures it.",
  )}
<ol class="u-nodes">${nodes
    .map(
      ([glyph, step, what, input, out, cls], i) =>
        `<li class="u-node" style="--i:${i}"><span class="u-step">${String(i + 1).padStart(2, "0")} · ${escape(step)}</span> <span class="u-ico" aria-hidden="true">${icon(glyph)}</span> <b>${escape(what)}</b> <code class="u-in">${input}</code> <span class="cs ${cls}">${state(out)}</span></li>`,
    )
    .join("")}</ol>
<p class="u-aside">Swap the order of the two exposure steps and the engine returns <code>${short(c.exposures[1])}…</code> instead of <code>${short(c.exposures[0])}…</code>, for the same total time.</p></div></section>`;
}

function reactions(d: ReturnType<typeof usesData>) {
  const chips = [["all", "All", "#eceefb"], ...Object.entries(INDUSTRIES).map(([k, [label, tone]]) => [k, label, tone])] as [string, string, string][];
  const side = (species: string[], coef: string[]) =>
    species.map((s, i) => `<span class="rx-term">${coef[i] === "1" ? "" : `<b>${coef[i]}</b>`}${fhtml(s)}</span>`).join(' <span class="rx-plus">+</span> ');
  const top = (ledger: readonly (readonly [string, bigint])[]) => Math.max(...ledger.map(([, n]) => Math.abs(Number(n))));
  const signed = (k: string, n: bigint) => (k === CHARGE && n > 0n ? "+" : "") + String(n).replace("-", "−");
  return `<section class="u-rx" id="reactions" aria-labelledby="reactions-title"><div class="wrap">${head(
    "reactions",
    "Reactions it balances",
    `${Count(d.reactions.length)} reactions, from *plant to lab*.`,
    "Polyurethane and epoxy chemistry, cement and glass, fertiliser, fuels, chlor-alkali and isotope tracers. The engine solves each one in whole numbers, checks every element and charge, and issues a BLAKE3 certificate that anyone can recompute.",
  )}
<div class="rxs"><fieldset class="rx-filter"><legend class="micro">Show</legend>${chips
    .map(([k, label, tone]) => `<label style="--t:${tone}"><input type="radio" name="rx-k" value="${k}"${k === "all" ? " checked" : ""}><span>${escape(label)}</span></label>`)
    .join("")}</fieldset>
<ul class="rx-grid">${d.reactions
    .map((r) => {
      const [label, tone] = INDUSTRIES[r.k];
      const max = top(r.ledger);
      return `<li class="rx-card" data-k="${r.k}" style="--t:${tone}"><p class="rx-k">${escape(label)}</p><h3>${escape(r.name)}</h3><p class="rx-eq">${side(r.left, r.coef)} <span class="rx-arrow" aria-hidden="true">→</span><span class="sr">gives</span> ${side(r.right, r.coef.slice(r.left.length))}</p><p class="rx-note">${escape(r.note)}</p><ul class="rx-ledger" aria-label="Atoms and charge on each side">${r.ledger
        .map(([el, n]) => `<li${el === CHARGE ? ' class="rx-q"' : ""}><span class="rx-el">${el === CHARGE ? "net charge" : fhtml(el)}</span> <i style="--w:${(Math.abs(Number(n)) / max).toFixed(3)}"></i> <span class="rx-n">${signed(el, n)} = ${signed(el, n)}</span></li>`)
        .join("")}</ul><p class="rx-cert"><span class="micro">BLAKE3</span> <code>${r.cert.slice(0, 16)}…</code></p></li>`;
    })
    .join("")}</ul></div></div></section>`;
}

function wall(d: ReturnType<typeof usesData>) {
  return `<section class="u-wall" id="wall" aria-labelledby="wall-title"><div class="wrap">${head(
    "wall",
    "Molecules it identifies",
    `${Count(d.molecules.length)} molecules, *one ID each*.`,
    "Monomers, curatives, solvents and heat-storage materials, read from SMILES. Each gets a canonical MoleculeId and a molar-mass interval built from the CIAAW atomic-weight intervals. An unstated stereocentre is marked in amber, and a stated one in green, so lactic acid and L-lactic acid get different IDs.",
  )}
<ul class="mw-grid">${d.molecules
    .map((m) => {
      const off = m.stereo.filter((s) => s === "unspecified").length;
      const on = m.stereo.length - off;
      const tag = off ? `<span class="mw-st off">${off} stereo unstated</span>` : on ? `<span class="mw-st on">${on} stereo stated</span>` : "";
      return `<li class="mw"><div class="mw-pic">${m.svg}</div><p class="mw-g">${escape(m.group)}</p><h3>${escape(m.name)}</h3><p class="mw-f">${fhtml(m.formula)}</p><p class="mw-m">${ivHtml(m.mass, 2)} <small>g/mol</small></p><p class="mw-id"><code>${short(m.id, 12)}…</code> ${tag}</p></li>`;
    })
    .join("")}</ul>
<p class="u-aside">Drawings are laid out by this page from the graph the reader returns. The atoms, bonds, charges and stereo states are the engine’s.</p></div></section>`;
}

function catches(d: ReturnType<typeof usesData>) {
  const badge: Record<Catch["kind"], [string, string]> = {
    refused: ["Refused", "refused"],
    read: ["Read as written", "computed"],
    flagged: ["Flagged", "measured"],
    conflict: ["Batch conflict", "refused"],
  };
  return `<section class="u-catch" id="catches" aria-labelledby="catches-title"><div class="wrap">${head(
    "catches",
    "Refused, flagged or shown back",
    `${Count(d.catches.length)} mistakes it *catches*.`,
    "Typos, missing species, unstated water and conventions nobody wrote down. Each card shows the engine’s response: a refusal word for word, or what it read and returned, with the fix where there is one.",
  )}
<ul class="ct-grid">${d.catches
    .map((c) => {
      const [label, cls] = badge[c.kind];
      return `<li class="ct ${c.kind}"><h3>${escape(c.title)}</h3><p class="ct-in"><span class="micro">Input</span> <code>${escape(c.input)}</code></p><p class="ct-out"><span class="cs ${cls}">${label}</span> <code>${escape(c.code)}</code></p><blockquote class="ct-said">${escape(c.said)}</blockquote>${c.fix ? `<p class="ct-fix">${icon("check")} <span>${c.fix}</span></p>` : ""}<p class="ct-note">${state(c.note)}</p></li>`;
    })
    .join("")}</ul></div></section>`;
}

function roles() {
  return `<section class="u-roles" id="roles" aria-labelledby="roles-title"><div class="wrap">${head(
    "roles",
    "A week with FrankenChemistry",
    "What changes for *each of you*.",
    "Each step is marked: running on this site today, recorded in the notebook or a journey transcript, shown as a worked example, or planned with the milestone that delivers it.",
  )}
<div class="rl-grid">${ROLES.map(
    (r) =>
      `<article class="rl" id="${r.id}" style="--t:${r.tone}"><header><span class="u-ico" aria-hidden="true">${icon(r.glyph)}</span> <div><h3>${escape(r.who)}</h3><p>${escape(r.promise)}</p></div></header><ol class="rl-steps">${r.steps
        .map(([text, status, where, to]) => {
          const [label, cls] = STATUS[status];
          return `<li class="${cls}"><a href="${to}"><span class="rl-dot" aria-hidden="true"></span> <span class="rl-text">${escape(text)}</span> <span class="rl-meta"><em class="rl-badge">${label}</em> ${escape(where)}</span></a></li>`;
        })
        .join("")}</ol></article>`,
  ).join("")}</div></div></section>`;
}

function company(d: ReturnType<typeof usesData>) {
  const tiles: [Icon, string, string, string][] = [
    ["world", String(d.imports), "imports in the engine module", `The calculators are a ${engineKB} KiB WebAssembly module that imports nothing, so it cannot open a connection or read a file. It runs in your tab, and nothing you type into a calculator is sent anywhere.`],
    ["layers", "BLAKE3", "content addresses", "Molecules, ingredients, formulations, process routes and exposure histories are named by a hash of their content. Two sites holding the same ID hold the same record."],
    ["evidence", "Receipts", "on balances, doses and claims", "Balances carry a certificate, doses carry their arithmetic receipts, and an admitted claim carries a receipt beside the policy and the atomic-weight table it was checked against."],
    ["cross", String(codes.size), "typed refusal codes", "When an answer would need a guess, the engine stops with a code and the next action, instead of returning a plausible number."],
    ["check", `${crates.length}`, `Rust crates${safe === crates.length ? ", no unsafe code" : ""}`, `The workspace is pure Rust${safe === crates.length ? ", and every crate forbids unsafe code" : ""}. The same code runs in the browser and from the command line.`],
    ["test", "Audited", "tests that catch planted bugs", "A mutation audit plants small changes in the molar-mass code and checks that the tests notice. The report lists every change that survived, and why."],
  ];
  return `<section class="u-co" id="company" aria-labelledby="company-title"><div class="wrap">${head(
    "company",
    "Built for how companies work",
    "Confidential by construction, *checkable* by anyone.",
    "Recipes are trade secrets, and numbers end up in specifications, audits and customer files. The engine is built so that it keeps your inputs local and lets anyone recompute its outputs.",
  )}
<ul class="co-grid">${tiles
    .map(([glyph, big, label, text]) => `<li><span class="u-ico" aria-hidden="true">${icon(glyph)}</span><p class="co-big"><b>${escape(big)}</b> <span>${escape(label)}</span></p><p>${escape(text)}</p></li>`)
    .join("")}</ul>
<p class="co-links"><a class="btn" href="/rigor/MUTATION_AUDIT.md">Read the mutation audit${icon("right")}</a><a class="btn" href="/evidence/">How we know${icon("right")}</a></p></div></section>`;
}

function start() {
  return `<section class="u-start libcta" id="start" aria-labelledby="start-title"><div class="lattice" aria-hidden="true"></div><div class="wrap"><p class="kick"><span class="joint on" aria-hidden="true"></span>Try it on your chemistry</p><h2 class="d2" id="start-title">${title("Bring a molecule, a reaction or a *recipe*.")}</h2><p class="lede">The engine console on the home page takes SMILES, formulas and reactions, and answers in your browser.</p><div class="cta"><a class="btn go" href="/#try">Open the engine console${icon("right")}</a><a class="btn" href="/notebook/">Read the lab notebook${icon("right")}</a><a class="btn" href="/plan/">Read the plan${icon("right")}</a></div></div></section>`;
}

export function usesPage() {
  const d = usesData();
  return `${hero(d)}${chain(d)}${reactions(d)}${wall(d)}${catches(d)}${roles()}${company(d)}${start()}`;
}

/** The sections the claims review covers on this page, in order. */
export const USES_SECTIONS = ["uses", "chain", "reactions", "wall", "catches", "roles", "company", "start"] as const;
