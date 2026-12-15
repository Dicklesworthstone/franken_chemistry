import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { renderChapters } from "./chapters";
import { rustAtBuild } from "./facts";
import { admitText } from "./figures/shared";
import { ref } from "./plan";
import { checkAdmissionSource } from "./rigor";

test("every statement is available beside its calculation with both the guarantee and the failed inference", () => {
  const source = readFileSync(join(import.meta.dir, "../../registries/claim_statements.toml"), "utf8");
  const { statement } = Bun.TOML.parse(source) as { statement: Record<string, Record<string, string>> };
  const html = renderChapters(ref);
  const seen = new Map<string, string>();
  const text = new Map<string, string>();
  const rewriter = new HTMLRewriter();
  for (const section of ["molecules", "balance", "compiler", "weigh", "admit"]) {
    let current = "";
    rewriter.on(`#${section} .rg-claims [data-statement]`, {
      element(el) {
        current = el.getAttribute("data-statement")!;
        expect(seen.has(current)).toBe(false);
        seen.set(current, section);
      },
      text(chunk) {
        text.set(current, (text.get(current) ?? "") + chunk.text);
      },
    });
  }
  rewriter.transform(html);
  expect([...seen.keys()].sort()).toEqual(Object.keys(statement).sort());
  expect(seen.get("weighing-command-match")).toBe("weigh");
  expect(seen.get("kver-molar-mass")).toBe("admit");
  expect(seen.get("active-hydrogen-equivalents")).toBe("compiler");
  expect(seen.get("kver-balance")).toBe("balance");
  expect(seen.get("molar-mass-enclosure")).toBe("molecules");
  expect(html.match(/data-dependency="mass"/g)).toHaveLength(2);
  expect(html.match(/data-dependency="pu"/g)).toHaveLength(1);
  for (const [id, fields] of Object.entries(statement)) {
    for (const field of ["domain", "proposition", "convention", "excludes", "refused"])
      expect(text.get(id)).toContain(Bun.escapeHTML(fields[field]!));
  }
});

test("the build refuses a stale or absent table identity even on an otherwise successful run", () => {
  const { json } = rustAtBuild().admit(admitText("H2O", "honest"));
  checkAdmissionSource(json);
  for (const table of [undefined, String(json.table).split("@")[0], String(json.table).replace(/@./, "@x")])
    expect(() => checkAdmissionSource({ ...json, table })).toThrow(/CIAAW/);
});

// Hand-count the atoms in each preset. Endpoints are from the same ciaaw-2024.tsv transcription as Rust,
// expressed in 10^-5 relative mass units. Cu is 63.546(3). No floating-point decimal input or Rust parser.
const weights = {
  H: [100784n, 100811n], O: [1599903n, 1599977n], N: [1400643n, 1400728n],
  C: [1200960n, 1201160n], S: [3205900n, 3207600n], Cu: [6354300n, 6354900n],
} as const;
const cases = [
  ["H2O", { H: 2, O: 1 }],
  ["C6H12O6", { C: 6, H: 12, O: 6 }],
  ["C2H6O2", { C: 2, H: 6, O: 2 }],
  ["C9H6N2O2", { C: 9, H: 6, N: 2, O: 2 }],
  ["CuSO4·5H2O", { Cu: 1, S: 1, O: 9, H: 10 }],
] as const;

test("the admission presets enclose both exact mass endpoints and refuse altered claims", () => {
  const engine = rustAtBuild();
  const mu = [100000000105n - 5n * 31n, 100000000105n + 5n * 31n] as const; // 10^-11 g/mol
  for (const [formula, counts] of cases) {
    const answer = engine.admit(admitText(formula, "honest"));
    expect(answer.status).toBe(0);
    checkAdmissionSource(answer.json);
    const { lo, hi } = answer.json.admitted as { lo: number; hi: number };
    for (const side of [0, 1] as const) {
      let sum = 0n;
      for (const [atom, count] of Object.entries(counts))
        sum += weights[atom as keyof typeof weights][side] * BigInt(count);
      const bound = side === 0 ? lo : hi;
      expect(Number.isFinite(bound) && bound >= 1).toBe(true);
      // Multiplying these positive binary64 values by 2^52 gives an exact integer. Cross multiply
      // before comparing so even an inward error smaller than a representable step is visible.
      const exact = sum * mu[side] * (1n << 52n);
      const actual = BigInt(bound * 2 ** 52) * 10n ** 16n;
      const excess = side === 0 ? exact - actual : actual - exact;
      expect(excess >= 0n).toBe(true);
      // Bound widening as well as containment. All terms are positive. Allow two binary64 epsilons
      // per conversion, multiplication and addition, plus conversion of Mᵤ and final scaling.
      const steps = 3 * Object.keys(counts).length + 2;
      expect(excess * (1n << 52n) <= exact * BigInt(2 * steps)).toBe(true);
    }
    for (const change of ["wide", "narrow", "shift", "model"]) {
      const refusal = engine.admit(admitText(formula, change));
      expect(refusal.status).toBe(2);
      expect(refusal.json.code).toBe("FCHEM-CLM-VERIFIER-DENY");
    }
  }
  expect(engine.admit(admitText("Xx2O", "honest")).json.code).toBe("FCHEM-ID-UNKNOWN-ELEMENT");
});
