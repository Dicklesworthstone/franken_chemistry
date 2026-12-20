import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { checkCandidate } from "./check-wasm";
import { censusEngine } from "./census-engine";
import { checkOriginalIdentities } from "./identity-closure";

const path = fileURLToPath(new URL("../wasm/pkg/engine.wasm", import.meta.url));
const bytes = readFileSync(path);
const sha = Bun.SHA256.hash(bytes, "hex");
const wrong = Bun.SHA256.hash(bytes.subarray(1), "hex");
const examples = ["C", "F/C=C=C=C/F", "F/C=C=C=C\\F", "[HH1]", "[H][H]", "C1CC", "[13CH4]"];

function replay(expected: string) {
  const driver = fileURLToPath(new URL("./opensmiles.ts", import.meta.url));
  return Bun.spawnSync(["bun", driver, path, expected], { stdin: Buffer.from(JSON.stringify(examples)) });
}

test("two walks can repeat one original but a same-formula swap cannot merge two sources", () => {
  const engine = censusEngine();
  const ethanol = engine.smiles("CCO").json, ether = engine.smiles("COC").json;
  expect(ethanol.formula).toBe("H6C2O");
  expect(ether.formula).toBe(ethanol.formula);
  const a = { cid: "1", id: String(ethanol.molecule_id) };
  const b = { cid: "2", id: String(ether.molecule_id) };
  expect(checkOriginalIdentities([a, b, a], 2)).toBe(2);
  expect(() => checkOriginalIdentities([a, { ...b, id: a.id }], 2)).toThrow("Merged source identities");
  expect(() => checkOriginalIdentities([a, b, { ...a, id: b.id }], 2)).toThrow("Inconsistent source identity");
  expect(() => checkOriginalIdentities([a, a], 2)).toThrow("Missing");
});

test("the installation check and external reader both reject substituted bytes", async () => {
  await expect(checkCandidate(path, wrong)).rejects.toThrow("candidate SHA-256 mismatch");
  const result = replay(wrong);
  expect(result.exitCode).not.toBe(0);
  expect(result.stderr.toString()).toContain("OpenSMILES module SHA-256 mismatch");
  expect(result.stdout.length).toBe(0);
});

test("one changed character in the reviewed digest stops both checks, and each names both digests", async () => {
  const review = JSON.parse(readFileSync(new URL("./claim-review.json", import.meta.url), "utf8"));
  // The last character, because a message that shortens digests would print the same text for both.
  const altered = sha.slice(0, -1) + (parseInt(sha.at(-1)!, 16) ^ 1).toString(16);
  const preflight = (digest: string) =>
    Bun.spawnSync(["bun", fileURLToPath(new URL("./engine-pin.ts", import.meta.url)), "/dev/stdin"], {
      stdin: Buffer.from(JSON.stringify({ ...review, "web/wasm/pkg/engine.wasm": digest })),
    });
  expect(preflight(sha).exitCode).toBe(0);
  const planted = preflight(altered);
  expect(planted.exitCode).toBe(1);
  for (const digest of [altered, sha]) expect(planted.stderr.toString()).toContain(digest);
  await expect(checkCandidate(path, altered)).rejects.toThrow(`expected ${altered}, found ${sha}`);
});

test("the external reader preserves raw answers alongside browser compatibility results", () => {
  const result = replay(sha);
  expect(result.exitCode, result.stderr.toString()).toBe(0);
  const report = JSON.parse(result.stdout.toString());
  expect(report.sha256).toBe(sha);
  for (const [mode, engine] of [["raw", censusEngine(path, sha)], ["browser", censusEngine()]] as const) {
    expect(report[mode]).toHaveLength(examples.length);
    for (const [i, text] of examples.entries()) {
      const { status, json } = engine.smiles(text);
      const row = report[mode][i];
      if (status === 2) {
        expect(row, text).toEqual({ code: json.code });
      } else {
        expect(row, text).toMatchObject({
          id: json.molecule_id, formula: json.formula, atoms: json.atoms, bonds: json.bonds, stable: true,
        });
      }
    }
  }
});
