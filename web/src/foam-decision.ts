/** Publish the offline J-A experiment with its own CSP. No site scripts or second implementation. */
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { blob, pageMetadata, type Shell } from "./layout";

export const FOAM_PATH = "/research/measurements/foam/";
const root = resolve(import.meta.dir, "../..");
const chart = "docs/delivery/FW-73/decision.html";
const grid = "docs/delivery/FW-77/touch_grid.json";
const reviewedChart = "b287db85a2f6b0776330bb41279dbb428999760e7595604bb1814f86948e089d";
const reviewedGrid = "2c35cc5d9e62a0f7f32b4d3b05b98ad94dee7f999a618d1cfc87e64af0a40d82";

function checkedChart(read: (path: string) => Buffer) {
  const page = read(chart);
  const table = read(grid);
  if (Bun.SHA256.hash(table, "hex") !== reviewedGrid) throw Error("Unreviewed cooling grid: " + grid);
  const json = table.toString();
  const html = page.toString();
  if (!html.includes('<script id="data" type="application/json">\n' + json + "</script>"))
    throw Error("Cooling chart and published grid disagree");
  if (Bun.SHA256.hash(page, "hex") !== reviewedChart) throw Error("Unreviewed cooling chart: " + chart);
  const record = JSON.parse(json);
  if (record.colour !== "Estimated" || record.grants?.length !== 0) throw Error("Expected estimates without grants");
  // The paths come from the pinned record. Check the inputs on disk, including the fixed contact and recharge scenario.
  for (const [path, digest] of Object.entries(record.inputs)) {
    const hash = execFileSync("b3sum", ["--num-threads", "1", "--no-names"], { input: read(path), encoding: "utf8" });
    if ("b3:" + hash.trim() !== digest) throw Error("Stale cooling grid input: " + path);
  }
  return html;
}

const navigation = `<a class="back" href="/research/measurements/#foam">← Measurements</a>`;
const styles = `
.top{flex-wrap:wrap}.back,.references a{display:inline-flex;align-items:center;min-height:44px;text-underline-offset:.2em;font-weight:600}
.back{font-size:15px}.references{font-size:14px;color:var(--muted);max-width:85ch}
.references nav{display:flex;flex-wrap:wrap;column-gap:1.25rem;margin:8px 0}
.references a:hover,.back:hover{color:var(--ink)}
@media(max-width:670px){.back{order:-1;flex-basis:100%}.top{row-gap:0}main{padding-top:4px}}
`;
const references = `<footer class="references">
<nav aria-label="Model and sources">
<a href="${blob("docs/delivery/FW-73/scenario.toml")}">Scenario</a>
<a href="${blob("docs/delivery/FW-73/ACCURACY.md")}">Numerical checks</a>
<a href="${blob(grid)}">Model grid</a>
<a href="${blob(chart)}">Offline chart</a>
</nav>
<p>We used published foam properties in a heat transfer model and interpolated the results. The comparison and recharge estimates come from this model.</p>
<p>Foam data from N. V. Gama, C. Amaral, T. Silva, R. Vicente, J. A. P. Coutinho, A. Barros-Timmons and A. Ferreira (2018), <a href="https://doi.org/10.3390/ma11101896">Materials 11, 1896</a> · <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a></p>
</footer>`;

export function foamDecision(share: Shell["share"], read = (path: string) => readFileSync(resolve(root, path))) {
  const meta = pageMetadata({
    title: "Which cooling foam wins?",
    description: "Compare two phase-change materials in a foam layer. See when measurement errors change the ranking or leave overnight recharge uncertain.",
    path: FOAM_PATH,
    share,
  });
  return checkedChart(read)
    .replace("<title>Which cooling foam wins? · FrankenChemistry</title>", () => meta)
    .replace("</style>", styles + "</style>")
    .replace("FrankenChemistry</div>", "$&" + navigation)
    .replace("</main>", references + "\n</main>");
}
