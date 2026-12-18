/** Link the two public proof steps to the checked runs, without promoting a Rust evidence class.
 * The log is append-only. Review the cited lines individually so later runs can't silently replace them. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { root } from "./facts";

const log = "docs/delivery/FW-59/log.jsonl";
export const audit = log + "#L64";
export const comparison = log + "#L62";
export const reviewNotes = "docs/rigor/formal/REVIEW.md";

export function proofLine(path: string) {
  assert(path === audit || path === comparison);
  const line = Number(path.split("#L")[1]);
  const text = readFileSync(join(root, log), "utf8").split("\n")[line - 1];
  assert(text, "Missing proof record " + path);
  return Buffer.from(text);
}

// Recheck the sources and tools that produced these results. The prose guide has since been
// regenerated. The original Rust dump was outside the repository and is not replayed here.
const lean = [
  ...new Bun.Glob("formal/FChem*.lean").scanSync({ cwd: root }),
  ...new Bun.Glob("formal/FChem*/**/*.lean").scanSync({ cwd: root }),
  "formal/check.py", "formal/lakefile.lean", "formal/lake-manifest.json", "formal/lean-toolchain",
];
const match = [
  "formal/match/Match.lean", "formal/FChem/WeighingElim.lean", "formal/match_vs_rust.py",
  "crates/fchem-formulation/tests/weighed_feed/command.rs",
  "crates/fchem-formulation/src/basis/weighed/command.rs",
];

export function proofRuns(check: Buffer, compared: Buffer) {
  const proof = JSON.parse(check.toString()), run = JSON.parse(compared.toString());
  assert.equal(proof.stage, "FW-59.01/formal-check");
  assert.equal(run.stage, "FW-59.04/match-vs-rust");
  for (const row of [proof, run]) {
    assert.equal(row.outcome, "PASS", row.stage);
    assert.equal(row.detail.exit_code, 0);
    assert.match(row.git_rev, /^[a-f0-9]{40}$/);
  }
  const { records, expected, mismatches, compatible, parallel, crossing, planted } = run.detail;
  assert(planted === null && mismatches === 0 && Number.isSafeInteger(records) && records >= 10_000 &&
    records === expected && [compatible, parallel, crossing].every(n => Number.isSafeInteger(n) && n >= 0) &&
    compatible + parallel + crossing === records, "Incomplete Lean comparison");
  const { axioms, theorems, findings } = proof.detail;
  assert.deepEqual(findings, { source: 0, audit: 0, statement: 0 });
  assert.equal(Object.keys(axioms).length, theorems);
  for (const names of Object.values(axioms))
    assert(Array.isArray(names) && names.every(n => ["propext", "Classical.choice", "Quot.sound"].includes(n)),
      "Unexpected axiom in proof receipt");
  assert.deepEqual(Object.keys(proof.inputs).filter(p => p.startsWith("formal/")).sort(), [...lean].sort(),
    "Lean inputs differ from the audited source set");
  const paths = [...lean, ...match];
  const hashes = execFileSync("b3sum", ["--num-threads", "1", "--no-names", ...paths],
    { cwd: root, encoding: "utf8", timeout: 15000 }).trim().split("\n");
  assert.equal(hashes.length, paths.length);
  paths.forEach((path, i) => {
    const row = i < lean.length ? proof : run;
    assert.equal(row.inputs[path], "b3:" + hashes[i], "Stale proof input " + path);
  });
  return { records: Number(records), revision: String(proof.git_rev), names: new Set(Object.keys(axioms)) };
}

export const proofs = proofRuns(proofLine(audit), proofLine(comparison));

/** Only link a theorem named in the checked audit, in its own source file at that revision. */
export function theoremSource(reference: string) {
  const [file, name] = reference.split("::");
  assert(file && name && reference === file + "::" + name && lean.includes(file) && proofs.names.has(name)
    && file === "formal/" + name.slice(0, name.lastIndexOf(".")).replaceAll(".", "/") + ".lean",
    "Unaudited theorem " + reference);
  const source = readFileSync(join(root, file), "utf8").split("\n");
  const label = name.split(".").at(-1)!;
  const line = source.findIndex(s => s.startsWith("theorem " + label + " ")) + 1;
  assert(line > 0, "Missing declaration " + name);
  return { name, path: file + "#L" + line };
}
