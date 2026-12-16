/** FW-65.04 development checks. Only the existing BD-039 fixture and
 * hand-written cases are discovery data. Never load the held-out set here. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { censusEngine } from "./census-engine";
import { reductions, shrinkIdentity } from "./identity-shrink";
import { variants } from "./identity-variants";

const engine = censusEngine();
const fixture = (suffix: string) => readFileSync(new URL(
  "../../crates/fchem-molgraph/tests/fixtures/pubchem_nih_smoke" + suffix + ".tsv", import.meta.url,
), "utf8").trimEnd().split("\n").slice(1).map(line => line.split("\t"));

function renumber(text: string) {
  // Permute all 100 ring numbers. Bracket digits are isotope, H, map or charge data.
  return text.replace(/\[[^\]]+\]|%\d\d|\d/g, t => {
    if (t.startsWith("[")) return t;
    const n = (Number(t.replace("%", "")) + 37) % 100;
    return (n < 10 ? "" : "%") + n;
  });
}

const same = {
  roundtrip: (_text: string, canonical: string) => canonical,
  ring: renumber,
  directions: (s: string) => s.replace(/[\\/]/g, t => t === "/" ? "\\" : "/"),
  explicitH: (s: string) => s.replace(/^C(?=C|$)/, "[H]C"),
  components: (s: string) => /%\d|\d/.test(s.replace(/\[[^\]]+\]/g, "")) ? s : s.split(".").reverse().join("."),
  branch: (s: string) => /[@\\/]/.test(s) ? s : s.replace(/\(([=#-]?[A-Z][a-z]?)\)([=#-]?[A-Z][a-z]?)$/, "($2)$1"),
};
const different = {
  isotope: (s: string) => s.replace(/\[\d+(?=[A-Z])/g, "["),
  iron: (s: string) => s.replace("[Fe+2]", "[Fe+3]"),
  // A mirror operation only on the known four-distinct-ligand centre.
  alanine: (s: string) => s === "C[C@@H](C(=O)O)N" ? s.replace("@@", "@") : s,
  alkene: (s: string) => s === "C/C=C/C" ? "C/C=C\\C" : s,
};
type Rule = keyof typeof same | keyof typeof different;
type Plant = "hash-input" | "ignore-isotopes";
const identity = (s: string, plant?: Plant) => {
  const answer = engine.smiles(plant === "ignore-isotopes" ? different.isotope(s) : s);
  if (answer.status !== 0) return { refused: String(answer.json.code) };
  const { molecule_id, formula, canonical } = answer.json;
  if (typeof canonical !== "string" || !/^fchem:molecule:[0-9a-f]{64}$/.test(String(molecule_id))) {
    throw Error("malformed identity response");
  }
  return { id: plant === "hash-input" ? Bun.SHA256.hash(s, "hex") : molecule_id,
    formula, canonical, rings: answer.json.rings };
};

function compare(text: string, rule: Rule, plant?: Plant) {
  const a = identity(text, plant);
  // A syntax error in a proposed smaller starting graph cannot be a witness.
  if ("refused" in a) return null;
  const equivalent = Object.hasOwn(same, rule);
  const variant = { ...same, ...different }[rule](text, a.canonical);
  if (rule !== "roundtrip" && variant === text) return null;
  const b = identity(variant, plant);
  if ("refused" in b) return { variant, failure: rule + "/refusal/" + b.refused };
  const failure = !equivalent ? (a.id === b.id ? "collision" : null)
    : a.id !== b.id ? "split" : a.formula !== b.formula ? "formula"
    : a.rings !== b.rings ? "rings" : a.canonical !== b.canonical ? "canonical" : null;
  return { variant, failure: failure && rule + "/" + failure };
}

test("FW-65.04 discovery replays both identity directions and tracks unusual successful cases", () => {
  const rows = fixture("");
  const expected = new Map(fixture(".expected").map(([cid, outcome, id]) => {
    expect(outcome).toBe("Parsed");
    return [cid, id] as const;
  }));
  expect(rows).toHaveLength(20);
  expect(expected.size).toBe(20);
  const paths: Record<string, string[]> = {};
  const failures = [];
  const sources = new Map(rows.map(([cid, text]) => [cid!, text!]));
  expect(sources.size).toBe(20);
  sources.set("branched", "CC(=O)O");
  sources.set("reuse", "C1CC1C1CC1");
  sources.set("join", "C1.C1");
  expect(identity("C1.C1")).toEqual(identity("CC"));
  expect(identity("C1.C1").rings).toBe(0);
  sources.set("label", "[13CH3]C");
  sources.set("iron", "[Fe+2]");
  sources.set("site", "*C*");
  for (const [key, text] of sources) {
    const original = identity(text);
    expect(original, key).not.toHaveProperty("refused");
    if (/^\d+$/.test(key)) expect(original.id, key).toBe(expected.get(key)!);
    for (const rule of Object.keys({ ...same, ...different }) as Rule[]) {
      const result = compare(text, rule);
      if (!result) continue;
      (paths[rule] ??= []).push(key);
      if (result.failure) {
        const shrunk = shrinkIdentity(text, s => compare(s, rule)?.failure ?? null);
        failures.push({ key, ...shrunk, variant: compare(shrunk.text, rule)?.variant });
      }
    }
  }
  console.log("FW-65.04 discovery " + JSON.stringify({ inputs: sources.size, paths, failures }));
  expect(Object.keys(paths).sort()).toEqual(Object.keys({ ...same, ...different }).sort());
  expect(paths.roundtrip).toHaveLength(sources.size);
  expect(failures).toEqual([]);
});

test("FW-65.04 planted splits and collisions reduce to hand minima with both sides replayed", () => {
  const witnesses = [];
  // A ring label can join two fragments with no cycle. Test both a label
  // split and the stricter predicate that also requires a genuine cycle.
  for (const [source, rule, plant, minimum, cyclic] of [
    ["CC(C)(O)CC1CCCC(C)C1", "ring", "hash-input", "C1.C1", false],
    ["CC(C)(O)CC1CCCC(C)C1", "ring", "hash-input", "C1CC1", true],
    ["C1CCCCC1.[Na+].[37Cl-]", "isotope", "ignore-isotopes", "[37Cl-]", false],
  ] as const) {
    const probe = (s: string) => {
      if (cyclic && !identity(s).rings) return null;
      return compare(s, rule, plant)?.failure ?? null;
    };
    const result = shrinkIdentity(source, probe);
    expect(result.minimal).toBe(true);
    expect(result.text).toBe(minimum);
    expect(result.failure).toBe(rule === "ring" ? "ring/split" : "isotope/collision");
    expect(compare(minimum, rule)?.failure).toBeNull();
    expect(shrinkIdentity(source, probe)).toEqual(result);
    for (const edit of reductions(minimum)) expect(probe(edit.text)).not.toBe(result.failure);
    witnesses.push({ ...result, cyclic });
  }
  console.log("FW-65.04 controls " + JSON.stringify(witnesses));
});

test("seeded independent traversals preserve tetrahedral parity, directional bonds and branch order", () => {
  for (const text of ["N[C@H](F)Cl", "C/C=C\\C", "C1=CC=CC=C1", "C1CC2CCC1C2",
    "C1.C1", "[C@@H](Cl)(Br)I", "N[C@H](C)C(=O)O", "CC(=O)[O-].[Na+]"]) {
    const reference = identity(text);
    expect(reference.id, text).toBeDefined();
    for (let seed = 0; seed < 12; seed++) {
      const choices = variants(text, String(seed));
      expect(choices).toEqual(variants(text, String(seed)));
      for (const [rule, alt] of choices) {
        const actual = identity(alt);
        if (["isotope", "charge", "stereo"].includes(rule)) {
          expect(actual.id, alt).toBeDefined();
          expect(actual.id, alt).not.toBe(reference.id);
        } else {
          expect(actual, alt).toEqual(reference);
        }
      }
    }
  }
});

test("canonical writer failures retain a code, a repair and an intact receipt on earlier modules", () => {
  for (const text of ["C1CC/C=C/CCC1", "F/C=C/C=C/C=C/Cl", "C".repeat(201)]) {
    const answer = engine.smiles(text);
    expect(JSON.parse(answer.line)).toEqual(answer.json);
    if (answer.status === 0) {
      // The install check separately requires full success on the replacement module.
      expect(text.length).toBeLessThan(201);
      expect(answer.json.molecule_id).toMatch(/^fchem:molecule:[0-9a-f]{64}$/);
      expect(identity(answer.json.canonical as string)).toEqual(identity(text));
    } else {
      expect(answer.status).toBe(2);
      expect(answer.json.code).toBe(text.length === 201 ? "FCHEM-IO-GRAPH-SIZE-CAP" : "FCHEM-IO-BRIDGE");
      expect(Array.isArray(answer.json.next_actions)).toBe(true);
      expect((answer.json.next_actions as string[])[0]).toMatch(text.length === 201
        ? /fragments|repeat units/ : /stereochemistry/);
      expect(answer.json.molecule_id).toBeUndefined();
    }
  }
});

test("FW-65.04 moves preserve atom tokens, pair closures and reject failure drift", () => {
  const changes = [...reductions("ClC%12C(=O)C=%12.[13CH4]")];
  expect(changes).toContainEqual({ move: "ring", text: "ClCC(=O)C.[13CH4]" });
  expect(changes).toContainEqual({ move: "branch", text: "ClC%12CC=%12.[13CH4]" });
  expect(changes.map(m => m.move)).toContain("bond");
  expect(changes.map(m => m.move)).toContain("order");
  expect(changes.every(({ text }) => !text.startsWith("l") && (!text.includes("[") || text.includes("[13CH4]")))).toBe(true);
  const drift = shrinkIdentity("CCC", s => s.length === 3 && !s.includes(".") ? "split" : "collision");
  expect(drift.text).toBe("CCC");
  expect(shrinkIdentity("CCCC", () => "split", 1).minimal).toBe(false);
  expect(() => shrinkIdentity("CC", () => null)).toThrow("initial failure");
  let once = true;
  expect(() => shrinkIdentity("C", () => { const failed = once; once = false; return failed ? "split" : null; }))
    .toThrow("final failure");
});
