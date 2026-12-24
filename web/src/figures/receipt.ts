/** Read the two molar-mass calculations recorded by K-VER. This is a display check.
 * Only Rust can admit the claim. An old or inconsistent record earns no badge. */
import { escape } from "../html";

type Hashes = Record<string, string>;
type Check = { checker: string; code: Hashes; tables: Hashes; toolchain: string; outcome: string };
type Receipt = Record<string, unknown>;
const object = (v: unknown): v is Receipt => typeof v === "object" && v !== null && !Array.isArray(v);

function hashes(value: unknown, expected: string[]): value is Hashes {
  return object(value) && Object.keys(value).length === expected.length &&
    expected.every(name => typeof value[name] === "string" && /^b3:[0-9a-f]{64}$/.test(value[name]));
}

function check(row: unknown, checker: string, crates: string[], tables: string[]): row is Check {
  return object(row) && row.checker === checker && typeof row.outcome === "string" &&
    typeof row.toolchain === "string" && row.toolchain.startsWith("rustc ") &&
    hashes(row.code, crates) && hashes(row.tables, tables);
}

export function massChecks(result: Receipt) {
  const rows = result.independent_checks;
  if (result.ok !== true || result.colour !== "Verified" || result.semantics !== "CertifiedEnclosure" ||
      typeof result.receipt !== "string" || !/^fchem:admission-receipt:[0-9a-f]{64}$/.test(result.receipt) ||
      !Array.isArray(rows) || rows.length !== 2) return;
  const [primary, other] = rows;
  const weights = "ciaaw-2024.tsv", nuclides = "nuclide-masses-ame2020.tsv";
  const labelled = object(primary?.tables) && Object.hasOwn(primary.tables, nuclides);
  if (!check(primary, "K-VER", ["fchem-admit", "fchem-elements", "fchem-formula"],
        labelled ? [weights, nuclides] : [weights]) ||
      !check(other, "fchem-xcheck", ["fchem-xcheck"], ["ciaaw-2024-second.tsv", "codata-2022-mu.tsv"]) ||
      primary.outcome !== "passed" || primary.toolchain !== other.toolchain ||
      typeof result.table !== "string" || !result.table.endsWith("@" + primary.tables[weights]!.slice(3))) return;

  const overlap = (a: Hashes, b: Hashes) => Object.values(a).some(hash => Object.values(b).includes(hash));
  const shared = overlap(primary.code, other.code) || overlap(primary.tables, other.tables);
  if (other.outcome !== "passed" && other.outcome !== "disagreed" && !/^xcheck\/[a-z0-9-]+$/.test(other.outcome)) return;
  if (labelled && other.outcome === "passed") return;
  const count = result.effective_passes;
  if (count !== (other.outcome === "passed" && !shared ? 2 : 1)) return;
  return { primary, other, count, shared, labelled };
}

/** Shared by the build, interactive admission figure and formula console. */
export function receiptHtml(result: Receipt) {
  if (result.ok !== true) return "";
  const checks = massChecks(result);
  if (!checks) return '<p class="check-missing">This receipt has no readable checker evidence.</p>';
  const { primary, other, count, shared, labelled } = checks;
  const summary = count === 2 ? "Two calculations agree on both endpoints" :
    other.outcome === "disagreed" ? "The second calculation disagreed" :
    other.outcome === "xcheck/isotope-label"
      ? (labelled ? "The second checker skips isotope labels" : "The second checker does not parse bracket groups") :
    shared ? "Shared code or data counts once" : "The second calculation was unavailable";
  const list = (record: Check) => Object.entries({ ...record.code, ...record.tables })
    .map(([name, digest]) => `<div><dt>${escape(name)}</dt><dd><code>${escape(digest)}</code></dd></div>`).join("");
  return `<details class="mass-checks" data-passes="${count}">
<summary><b>${count} ${count === 1 ? "pass" : "passes"}</b> ${summary}</summary>
<p>Only K-VER decides admission. The comparison covers the exact endpoints. Both calculations use the same published references.</p>
${[primary, other].map(row => `<h4>${row.checker} · ${escape(row.outcome)}</h4><dl>${list(row)}</dl>`).join("")}
<p>Source and table hashes use BLAKE3.</p><code>${escape(primary.toolchain)}</code>
<p>Receipt</p><code>${escape(String(result.receipt))}</code></details>`;
}
