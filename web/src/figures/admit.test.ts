import { expect, test } from "bun:test";
import { rustAtBuild } from "../facts";
import { massChecks } from "./receipt";
import { admitHtml, admitText } from "./shared";

const e = rustAtBuild();

test("admit renders verified receipts only for real K-VER admissions and clears them on refusals", () => {
  for (const [formula, passes] of [["C9H6N2O2", 2], ["H2O", 2], ["[2]H2O", 1]] as const) {
    const a = e.admit(admitText(formula, "honest"));
    expect(a.status, formula).toBe(0);
    expect(a.json.ok).toBe(true);
    expect(a.json.colour).toBe("Verified");
    expect(String(a.json.receipt)).toMatch(/^fchem:admission-receipt:[0-9a-f]{64}$/);
    expect(massChecks(a.json)?.count).toBe(passes);
    const html = admitHtml(a.json);
    expect(html).toContain('data-ok="1"');
    expect(html).toContain("Verified · admitted");
    expect(html).toContain(`data-passes="${passes}"`);
  }

  for (const [formula, submit, code] of [
    ["C9H6N2O2", "wide", "FCHEM-CLM-VERIFIER-DENY"],
    ["H2O", "model", "FCHEM-CLM-VERIFIER-DENY"],
    ["Xx2O", "honest", "FCHEM-ID-UNKNOWN-ELEMENT"],
    ["C02", "honest", "FCHEM-ID-FORMULA-SYNTAX"],
    ["", "honest", "FCHEM-ID-FORMULA-SYNTAX"],
  ] as const) {
    const a = e.admit(admitText(formula, submit));
    expect(a.status, `${formula}/${submit}`).toBe(2);
    expect(a.json.ok).toBe(false);
    expect(a.json.code).toBe(code);
    expect(massChecks(a.json)).toBeUndefined();
    const html = admitHtml(a.json);
    expect(html).toContain('data-ok="0"');
    expect(html).toContain("Denied");
    expect(html).toContain(code);
    expect(html).not.toContain("fchem:admission-receipt:");
    expect(html).not.toContain("mass-checks");
  }
});
