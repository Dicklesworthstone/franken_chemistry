/** Checks on the module readers download and the recorded runs cited on the home page. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { readBuildManifest } from "./check-wasm";
import { crates, jb02, recipeToml, root, rustAtBuild, safe, wasmBytes, weighingToml } from "./facts";
import {
  ADMIT_SUBMIT, GPC, REACTIONS, admitText, balanceArgs, foamArgs, frac, gpcAnswers, gpcText, gpcTrace,
  historyText, weighOutcome, weighText,
} from "./figures/shared";

export function checkCalculators() {
  const module = new WebAssembly.Module(wasmBytes);
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  const calls = WebAssembly.Module.exports(module).map(x => x.name)
    .filter(name => /^fc_/.test(name) && !["fc_input", "fc_output_len", "fc_output_ptr", "fc_build_manifest"].includes(name));
  assert.deepEqual(calls.sort(), ["fc_admit", "fc_formula", "fc_history", "fc_mwd", "fc_pu", "fc_recipe", "fc_smiles", "fc_weighed"]);
  const manifest = readBuildManifest(new WebAssembly.Instance(module, {}));
  assert(manifest, "Missing fc_build_manifest in engine.wasm");
  assert.match(manifest.closure_b3, /^b3:[0-9a-f]{64}$/);

  const e = rustAtBuild();
  const id = e.smiles("CO").json.molecule_id;
  assert.match(String(id), /^fchem:molecule:[0-9a-f]{64}$/);
  assert.equal(e.smiles("OC").json.molecule_id, id);
  const forward = e.history(historyText(["damp", "bake"])).json;
  const reverse = e.history(historyText(["bake", "damp"])).json;
  for (const result of [forward, reverse]) {
    assert.equal(result.total_duration_s, "612000");
    assert.match(String(result.id), /^fchem:exposure:[0-9a-f]{64}$/);
  }
  assert.notEqual(forward.id, reverse.id);

  const balances = REACTIONS.map(r => {
    const result = e.formula(balanceArgs(r.reactants, r.products));
    if (result.status === 2) return result.json.code;
    const answer = JSON.parse(result.line);
    assert.equal(answer.certificate.algorithm, "BLAKE3");
    assert.deepEqual(answer.grants, []);
    return [...answer.reactants, ...answer.products].map(x => x.coefficient).join(" ");
  });
  assert.deepEqual(balances, ["1 2 1 2", "1 1 1", "1 5 8 1 5 4", "1 6 6 6", "1 1 1 4", "1 1 5",
    "FCHEM-ID-COMPOSITION-UNCLOSED", "FCHEM-ID-COMPOSITION-UNCLOSED"]);
  assert.equal(e.pu(foamArgs(null, 105, "tdi")).json.code, "FCHEM-ID-MISSING-AXIS");
  const dose = JSON.parse(e.pu(foamArgs(3.5, 105, "tdi")).line).quantities;
  assert.equal(dose.water_equivalents.lo, "1400/3603");
  assert.deepEqual(dose.required_isocyanate_mass, { lo: "20589002272/467824329", hi: "10445888387/231024360", unit: "g" });
  assert.equal(e.recipe(recipeToml).status, 0);
  for (const changed of [recipeToml.replace(/.*role = "water".*\n/, ""), recipeToml.replace("count_water = true", "count_water = false")])
    assert.equal(e.recipe(changed).json.code, "FCHEM-CLM-UNSTATED-UNCERTAINTY");
  assert.deepEqual([60, 61, 78].map(mg => weighOutcome(e.weighed(weighText(recipeToml, weighingToml, mg)).json)),
    ["ok", "joint", "alone"]);

  // A pair of equal ordinates has an arithmetic mean on a number basis, a harmonic mean on a mass basis.
  const pair = gpcAnswers(e, [[100, 1], [300, 1]], "MALS");
  for (const [answer, values] of [[pair.number, ["200", "250", "5/4"]], [pair.weight, ["150", "200", "4/3"]]] as const)
    assert.deepEqual(["mn", "mw", "dispersity"].map(k => answer[k].lo), values);
  const trace = gpcTrace(GPC);
  assert.equal(trace.length, 36);
  const { number, weight } = gpcAnswers(e, trace, "polystyrene");
  for (const key of ["mn", "mw"]) assert(frac(number[key].lo) > 2 * frac(weight[key].lo));
  assert.equal(e.mwd(gpcText("number", "", trace)).json.code, "FCHEM-IO-MWD-INVALID");
  assert.equal(e.admit(admitText("H2O", "honest")).json.colour, "Verified");
  assert.deepEqual(ADMIT_SUBMIT.map(([k]) => k), ["honest", "wide", "narrow", "shift", "model"]);
  for (const [k] of ADMIT_SUBMIT.slice(1))
    assert.equal(e.admit(admitText("H2O", k)).json.code, "FCHEM-CLM-VERIFIER-DENY");
}

const read = (file: string) => readFileSync(join(root, file), "utf8");
export const touch = "data/journeys/j-a-01-touch";
export const network = "data/journeys/j-b-01-network";
export const seal = "docs/delivery/BD-056/seal_record.toml";

export function checkJourneys() {
  assert.equal(safe, crates.length);
  const record = Bun.TOML.parse(read(seal)) as { chemdb: { packs: number }; licence_check: { verdict: string } };
  assert.equal(record.chemdb.packs, 4);
  assert.equal(record.licence_check.verdict, "PASS");
  const recipe = Bun.TOML.parse(read(touch + "/recipes/known-answer.toml")) as {
    entry_basis: string; slot: { role: string; amount: string }[];
  };
  const card = Bun.TOML.parse(read(touch + "/cards/synthetic-gf-02a-pcm.toml")) as {
    synthetic: boolean; row: { property: string; unit: string; value: string; rel_half_width: string }[];
  };
  assert.equal(card.synthetic, true);
  assert.equal(recipe.entry_basis, "mass_fraction");
  assert.equal(recipe.slot.find(x => x.role === "pcm_capsule")?.amount, "3/10");
  const heat = card.row.find(x => x.property === "latent_heat")!;
  assert.deepEqual([heat.value, heat.unit, heat.rel_half_width], ["200", "kJ/kg", "1/20"]);

  // Keep the successful synthetic run distinct from the rights-refused anchor run (BD-027.31).
  type Stage = { stage: string; run: string; journey: string; outcome: string; refusal: string | null; attempts: number;
    colour: string | null; grants: unknown[] };
  const stages = (path: string, journey: string) => read(path + "/transcript.jsonl").trim().split("\n")
    .map(line => JSON.parse(line) as Stage).filter(row => row.journey === journey);
  const runs: Stage[][] = [...Map.groupBy(stages(touch, "J-A-01"), row => row.run).values()];
  assert.equal(runs.length, 2);
  function stage<T extends { stage: string }>(rows: T[], name: string): T {
    const found = rows.filter(row => row.stage === name);
    assert.equal(found.length, 1, name);
    return found[0]!;
  }
  const success = runs.find(run => stage(run, "recipe").outcome === "Evaluated");
  assert(success, "Missing synthetic recipe run");
  assert.equal(stage(success, "recipe").colour, "Verified");
  const budget = stage(success, "latent_budget");
  assert.deepEqual([budget.outcome, budget.colour, budget.grants], ["Evaluated", "Estimated", []]);
  const refused = runs.find(run => run !== success);
  assert(refused, "Missing anchor run");
  const anchorId = stage(refused, "identity");
  assert.equal(anchorId.outcome, "Refused");
  assert.equal(anchorId.refusal, "FCHEM-DATA-RIGHTS-PURPOSE");
  for (const name of ["recipe", "latent_budget"]) {
    const skipped: Stage = stage(refused, name);
    assert.deepEqual([skipped.outcome, skipped.refusal, skipped.attempts, skipped.grants], ["Refused", anchorId.refusal, 0, []]);
  }
  for (const name of ["initial_touch", "sustained_absorption"]) {
    for (const run of runs) assert.equal(stage(run, name).outcome, "Absent");
  }

  const coat = stages(network, "J-B-01");
  const ratio = stage(coat, "stoichiometry");
  assert.deepEqual([ratio.outcome, ratio.colour], ["Evaluated", "Verified"]);
  for (const name of ["network", "plateau_eligibility", "verdict"]) assert.equal(stage(coat, name).outcome, "Absent");
  assert.equal(jb02.stages.length, 7);
  const refusal = stage(jb02.stages, "mr47_refusal");
  assert.deepEqual([refusal.outcome, refusal.refusal], ["Refused", "FCHEM-DUR-SERVICE-LIFE"]);
  assert.equal(stage(jb02.stages, "dur0_screen").outcome, "Absent");
  assert.equal(jb02.foils.length, 3);
  assert.deepEqual(jb02.protocols.step.map(s => s.cost_expected), ["1", "2", "3", "4", "5", "6"]);
}
