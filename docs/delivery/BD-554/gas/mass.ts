/** Formula claims use the existing engine. All downstream gas properties remain estimates. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { rustAtBuild, wasmBytes } from "../../../../web/src/facts";

const engine = rustAtBuild();
const masses = Object.fromEntries(["N2", "O2", "He", "Ar", "CO2", "CH4"].map(formula => {
  const result = engine.admit(`formula ${formula}\nunit g/mol\nsubmit honest`);
  assert.equal(result.status, 0);
  const report = JSON.parse(result.line);
  assert.equal(report.colour, "Verified");
  assert.equal(report.unit, "g/mol");
  return [formula, { ...report.admitted, receipt: report.receipt }];
}));
console.log(JSON.stringify({ wasm: createHash("sha256").update(wasmBytes).digest("hex"), masses }));
