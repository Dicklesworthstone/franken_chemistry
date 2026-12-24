import { expect, test } from "bun:test";
import { censusEngine } from "../census-engine";
import { checkMassReceipts } from "../check-wasm";
import { ask } from "./console-view";
import { massChecks, receiptHtml } from "./receipt";
import { admitHtml, admitText } from "./shared";

const engine = censusEngine();
const answer = (formula = "H2O", mode = "honest") => engine.admit(admitText(formula, mode)).json;

test("the admission figure and formula console disclose the same real receipt", () => {
  checkMassReceipts(engine);
  const json = answer();
  const checks = massChecks(json)!;
  expect(checks.count).toBe(2);
  for (const html of [admitHtml(json), ask(engine, "H2O").html]) {
    expect(html).toContain('data-passes="2"');
    expect(html).toContain(String(json.receipt));
    for (const row of [checks.primary, checks.other]) {
      expect(html).toContain(row.toolchain);
      for (const [name, hash] of Object.entries({ ...row.code, ...row.tables })) {
        expect(html).toContain(name);
        expect(html).toContain(hash);
      }
    }
  }
});

test("an isotope gets one pass and a denied claim never borrows a previous receipt", () => {
  const isotope = admitHtml(answer("[2]H2O"));
  expect(isotope).toContain('data-passes="1"');
  expect(isotope).toContain("xcheck/isotope-label");
  expect(isotope).toContain("The second checker skips isotope labels");
  for (const bad of [answer("Xx2O"), answer("H2O", "wide"), answer("H2O", "model")]) {
    expect(bad.ok).toBe(false);
    expect(receiptHtml(bad)).toBe("");
    expect(admitHtml(bad)).not.toContain("data-passes");
  }
});

test("unlabelled coordination complexes do not claim an isotope label when xcheck rejects brackets", () => {
  for (const complex of ["K4[Fe(CN)6]", "[Pt(NH3)2Cl2]", "Na[BH4]"]) {
    const json = answer(complex);
    const checks = massChecks(json)!;
    expect(checks.labelled).toBe(false);
    // Keep the bracket-group fallback tested even after a future WASM rebuild adds bracket support to fchem-xcheck.
    const bracketSkipped = {
      ...json,
      effective_passes: 1,
      independent_checks: [checks.primary, { ...checks.other, outcome: "xcheck/isotope-label" }],
    };
    const syntheticHtml = receiptHtml(bracketSkipped);
    expect(syntheticHtml).toContain('data-passes="1"');
    expect(syntheticHtml).toContain("The second checker does not parse bracket groups");
    expect(syntheticHtml).not.toContain("The second checker skips isotope labels");
    if (checks.count === 1 && checks.other.outcome === "xcheck/isotope-label") {
      for (const html of [admitHtml(json), ask(engine, complex).html]) {
        expect(html).toContain('data-passes="1"');
        expect(html).toContain("The second checker does not parse bracket groups");
        expect(html).not.toContain("The second checker skips isotope labels");
      }
    }
  }
});

test("the installer rejects a stale but valid receipt returned for a different preset", () => {
  const stale = engine.admit(admitText("H2O", "honest"));
  expect(() => checkMassReceipts({ ...engine, admit: () => stale })).toThrow("Repeated admission receipt");
});

test("copied sources, table reuse and disagreement cannot earn the second pass", () => {
  const json = answer();
  const { primary, other } = massChecks(json)!;
  for (const changed of [
    { ...other, code: { "fchem-xcheck": primary.code["fchem-formula"] } },
    { ...other, tables: { ...other.tables, "ciaaw-2024-second.tsv": primary.tables["ciaaw-2024.tsv"] } },
    { ...other, outcome: "disagreed" },
  ]) {
    const forged = { ...json, independent_checks: [primary, changed] };
    expect(massChecks(forged)).toBeUndefined();
    const html = receiptHtml({ ...forged, effective_passes: 1 });
    expect(html).toContain('data-passes="1"');
    expect(html).toContain(changed.outcome === "disagreed" ? "disagreed" : "Shared code or data");
  }
});

test("missing, malformed or conflicting evidence never renders a pass count", () => {
  const json = answer();
  const { primary, other } = massChecks(json)!;
  for (const changed of [
    { independent_checks: undefined }, { independent_checks: [null, other] },
    { independent_checks: [other, primary] }, { independent_checks: [primary, primary] },
    { independent_checks: [primary, { ...other, code: {} }] },
    { independent_checks: [primary, { ...other, outcome: "<script>" }] },
    { effective_passes: 1 }, { effective_passes: "2" }, { table: "wrong" }, { receipt: "" },
  ]) {
    const html = receiptHtml({ ...json, ...changed });
    expect(html).not.toContain("data-passes");
    expect(html).not.toContain("<script>");
  }
});
