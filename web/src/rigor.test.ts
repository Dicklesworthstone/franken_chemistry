import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { renderChapters } from "./chapters";
import { checkClaims, checkEvidence, evidencePage, landingPage, read } from "./claims";
import { rustAtBuild } from "./facts";
import { audit, comparison, proofRuns, proofs, theoremSource } from "./formal";
import { admitText } from "./figures/shared";
import { ref } from "./plan";
import { checkAdmissionSource } from "./rigor";

test("the proof links lead to the audited theorems without changing the calculation's evidence class", () => {
  const html = "<main>" + landingPage() + "</main>";
  const guide = evidencePage("engine.wasm");
  const src = Bun.TOML.parse(read("registries/claim_statements.toml").toString()) as {
    statement: Record<string, { lean?: string[] }>;
  };
  const checked = new Set<string>();
  for (const [id, row] of Object.entries(src.statement)) {
    if (!row.lean) continue;
    const group = guide.split(`id="proof-${id}"`)[1]?.split("</section>")[0];
    expect(group).toContain("rational model");
    for (const ref of row.lean) {
      const [file, theorem] = ref.split("::") as [string, string];
      const line = read(file).toString().split("\n").findIndex(s => s.split(" ")[1] === theorem.split(".").at(-1)) + 1;
      expect(line).toBeGreaterThan(0);
      expect(group).toContain(`/blob/${proofs.revision}/${file}#L${line}"><code>${theorem}</code>`);
      checked.add(theorem);
    }
  }
  expect(checked.size).toBe(17);
  expect(checked.has("FChem.Binary64.molarMass_binary64")).toBe(true);
  expect(checked.has("FChem.Binary64.outward_tight")).toBe(true);
  expect(guide).toContain("intermediate interval operations still need separate checks");
  expect(guide).toContain(comparison);
  expect(guide).toContain(audit);
  expect(html).toContain("40,000 records compared");
  expect(html).toContain('class="mass-checks" data-passes="2"');
  for (const [id, rung] of [["molar-mass-enclosure", "independent"], ["weighing-command-match", "consistency"]]) {
    const article = html.split(`data-statement="${id}"`)[1]?.split("</article>")[0];
    expect(article).toContain(`data-rung="${rung}"`);
    const target = "/evidence/#proof-" + id;
    expect(html).toContain(target);
    expect(() => checkClaims(html.replace(target, "/evidence/#proof-composition-closure"))).toThrow("Wrong proof link");
  }
  expect(() => theoremSource("formal/FChem/Order.lean::FChem.Interval.mem_molarMass")).toThrow("Unaudited");
  expect(() => theoremSource("formal/FChem/Interval.lean::FChem.Interval.unchecked")).toThrow("Unaudited");
});

test("the water proof checks the exact pair of bit patterns returned by K-VER", () => {
  const answer = rustAtBuild().admit(admitText("H2O", "honest"));
  expect(answer.status).toBe(0);
  const { lo, hi } = answer.json.admitted as { lo: number; hi: number };
  const bits = (x: number) => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, x);
    return "0x" + view.getBigUint64(0).toString(16);
  };
  const file = "formal/FChem/Binary64.lean";
  const { name } = theoremSource(file + "::FChem.Binary64.water_rounding");
  const statement = read(file).toString().split("theorem " + name.split(".").at(-1) + " :")[1]?.split(":= by")[0];
  expect(statement).toContain(`passes I ${bits(lo)} ${bits(hi)} ∧`);
});

test("an incomplete audit, a planted run or a stale comparison cannot support the proof steps", () => {
  const checked = read(audit), compared = read(comparison);
  for (const path of [audit, comparison])
    expect(() => checkEvidence(p => p === path ? Buffer.concat([read(p), Buffer.from(" ")]) : read(p)))
      .toThrow("rigor: changed evidence");
  const bad = JSON.parse(checked.toString());
  bad.detail.axioms["FChem.Interval.mem_molarMass"].push("sorryAx");
  expect(() => proofRuns(Buffer.from(JSON.stringify(bad)), compared)).toThrow("Unexpected axiom");
  delete bad.detail.axioms["FChem.Interval.mem_molarMass"];
  expect(() => proofRuns(Buffer.from(JSON.stringify(bad)), compared)).toThrow();
  const row = JSON.parse(compared.toString());
  for (const patch of [{ records: 0 }, { expected: 1 }, { crossing: 0 }, { mismatches: 1 }, { planted: "shift" }])
    expect(() => proofRuns(checked, Buffer.from(JSON.stringify({ ...row, detail: { ...row.detail, ...patch } }))))
      .toThrow("Incomplete Lean comparison");
  row.inputs["formal/FChem/WeighingElim.lean"] = "b3:" + "0".repeat(64);
  expect(() => proofRuns(checked, Buffer.from(JSON.stringify(row)))).toThrow("Stale proof input");
});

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
const mu = [100000000105n - 5n * 31n, 100000000105n + 5n * 31n] as const; // 10^-11 g/mol
const cases = [
  ["H2O", { H: 2, O: 1 }],
  ["C6H12O6", { C: 6, H: 12, O: 6 }],
  ["C2H6O2", { C: 2, H: 6, O: 2 }],
  ["C9H6N2O2", { C: 9, H: 6, N: 2, O: 2 }],
  ["CuSO4·5H2O", { Cu: 1, S: 1, O: 9, H: 10 }],
] as const;

test("the admission presets enclose both exact mass endpoints and refuse altered claims", () => {
  const engine = rustAtBuild();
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

test("FW-60.02 K-VER encloses the same homologues in grams and kilograms per mole", () => {
  const engine = rustAtBuild();
  const seen = new Set<string>();
  const orders = ["012", "021", "102", "120", "201", "210"];
  for (let n = 6; n <= 20; n += 2) {
    for (const acid of [true, false]) {
      const h = 2*n + (acid ? 0 : 2), o = acid ? 2 : 1;
      const tokens = [`C${n}`, `H${h}`, acid ? "O2" : "O"];
      for (const order of orders) {
        const formula = Array.from(order, i => tokens[Number(i)]!).join("");
        for (const unit of ["g/mol", "kg/mol"]) {
          for (const fields of orders) {
            const lines = ["formula " + formula, "unit " + unit, "submit honest"];
            const input = Array.from(fields, i => lines[Number(i)]!).join("\n");
            seen.add(input);
            const answer = engine.admit(input);
            expect(answer.status, input).toBe(0);
            expect(answer.json.colour).toBe("Verified");
            expect(answer.json.unit).toBe(unit);
            const rational = answer.json.recomputed as { exact_lo: string; exact_hi: string };
            const bounds = answer.json.admitted as { lo: number; hi: number };
            const scale = unit === "g/mol" ? 10n ** 16n : 10n ** 19n;
            for (const side of [0, 1] as const) {
              const atoms = BigInt(n)*weights.C[side] + BigInt(h)*weights.H[side] + BigInt(o)*weights.O[side];
              const exact = atoms * mu[side];
              const fraction = side === 0 ? rational.exact_lo : rational.exact_hi;
              const [num, den = "1"] = fraction.split("/");
              expect(BigInt(num!) * scale, input).toBe(exact * BigInt(den));
              // Every endpoint exceeds 1/16 kg/mol, hence scaling by 2^56 is exact and integral.
              const actual = BigInt((side === 0 ? bounds.lo : bounds.hi) * 2**56) * scale;
              const delta = (actual - (exact << 56n)) * (side === 0 ? -1n : 1n);
              // Same two-epsilon allowance per operation as the presets, plus one unit conversion.
              const steps = 3 * tokens.length + 2 + Number(unit === "kg/mol");
              expect(delta >= 0n && delta <= BigInt(2 * steps) * (exact << 4n), input).toBe(true);
            }
          }
          const model = engine.admit(`formula ${formula}\nunit ${unit}\nsubmit model`);
          expect(model.status, model.line).toBe(2);
          expect(model.json.code).toBe("FCHEM-CLM-VERIFIER-DENY");
        }
      }
    }
  }
  expect(seen.size).toBe(1152);
}, 30000);
