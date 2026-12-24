/** Build a standalone, offline view of the reviewed Rust weighed-article example. */
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { decodeDocument } from "./batch-input";
import { padWeighing } from "./pad-weighing";
import { dutyPanel } from "./duty-view";
import { indexWindow } from "./index-window";
import { windowControls, windowExample, windowMethod, windowView } from "./window-view";
import { reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { escape, origin, pageMetadata, type Shell } from "./layout";

const file = (name: string) => resolve(import.meta.dir, name);

export const batchTools = [
  {
    path: "/research/measurements/pad/", filename: "FrankenChemistry-pad.html", index: false,
    title: "Melting after a rest",
    description: "Compare two melting scans of the same sample. Check whether a pad can take up a steady heat load for half an hour.",
  },
  {
    path: "/research/measurements/index-window/", filename: "FrankenChemistry-coating.html", index: true,
    title: "An index within limits",
    description: "Find which balance readings keep the isocyanate index in range. Check a separate weighing against the recipe.",
  },
] as const;

export async function batchPage(index = false, share?: Shell["share"]) {
  const tool = index ? batchTools[1] : batchTools[0];
  const metadata = share ? pageMetadata({ ...tool, share }) : `<title>${tool.title} · FrankenChemistry</title>`;
  const back = share ? `<a href="${origin}/research/measurements/#calculators">Measurements online ↗</a>` : "";
  const pins = enginePins();
  const bytes = readFileSync(pins.path);
  const engine = reviewedEngine(bytes, pins);
  const data = "../../crates/fchem-formulation/tests/data";
  const recipe = decodeDocument(readFileSync(file(data + (index ? "/recipes/illustrative-2k-pu-a.toml" : "/recipes/illustrative-visco-pcm-b.toml"))));
  const record = decodeDocument(readFileSync(file(index ? data + "/weighings/illustrative-2k-pu-a.toml" : "../examples/paired-melt.toml")));
  if (index) {
    const example = indexWindow(engine, recipe, windowExample, record);
    if (!windowView(example).includes('id="indications"')) throw Error("The installed calculator did not return an index range.");
  } else {
    const example = padWeighing(engine, recipe, record);
    if (!example.check || !example.html.includes('id="ratio"'))
      throw Error("The installed calculator did not return the pad weighing check and two usable scans.");
  }

  const build = await Bun.build({
    entrypoints: [file("client/batch.ts")], target: "browser", format: "iife", minify: true, splitting: false,
  });
  if (!build.success || build.outputs.length !== 1) throw Error("Cannot bundle the local batch calculator.");
  const script = await build.outputs[0]!.text();
  if (/<\/script/i.test(script)) throw Error("Unexpected script ending in client code.");
  const hash = Bun.SHA256.hash(script, "base64");
  const exampleText = JSON.stringify({ recipe, record }).replaceAll("<", "\\u003c");
  const editor = (id: string, title: string) => `<div class="editor">
    <label for="${id}">${title}</label>
    <textarea id="${id}" spellcheck="false" autocapitalize="off" autocomplete="off" wrap="off" rows="13"></textarea>
    <div class="row"><button data-load="${id}">Open ${id}…</button><button data-save="${id}">Save ${id} ↓</button></div>
    <input type="file" id="file-${id}" hidden></div>`;
  return `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'sha256-${hash}' 'wasm-unsafe-eval'; base-uri 'none'; form-action 'none'">
${metadata}
<style>${readFileSync(file("batch.css"), "utf8")}</style></head>
<body>
<header><strong><svg width="26" height="26" viewBox="0 0 26 26" aria-hidden="true"><path d="M13 1 24 7v12l-11 6L2 19V7Z M13 1v12l11 6M13 13 2 19" fill="none" stroke="currentColor" stroke-width="2"/></svg>FrankenChemistry</strong>${back}<a href="#about">Offline · Rust / WASM</a></header>
<main>
  ${index ? `<h1>An index <em>within limits</em></h1>
  <p class="intro">Can a balance reading keep the isocyanate index inside your band across every allowed assay?
    Compare the answer with the recipe and a separate weighing record.</p>` :
    `<h1>Melting after <em>a rest</em></h1>
  <p class="intro">How much heat does the same sample absorb the next time it melts?
    Compare two core scans and check the finished pad’s heat budget.
    <a href="#duty" id="jump-duty" hidden>Test a steady heat load ↓</a></p>`}
  <noscript>Enable JavaScript to run the local calculator.</noscript>
  <fieldset id="examples" disabled><legend>Try a synthetic batch</legend>
    ${index ? `<button data-case="example">Coating</button><button data-case="tight">Tighter band</button>
    <button data-case="coarse">Coarse display</button><button data-case="water">61 mg water</button>
    <button data-case="moisture">Up to 20 mg moisture</button><button data-case="article">161.1 g article</button>` :
    `<button data-case="example">Paired scans</button><button data-case="larger">Stronger repeat</button>
    <button data-case="different">Mismatched rates</button>`}<button id="edit">Use my files ↓</button>
  </fieldset>
  ${index ? windowControls() : ""}
  <p id="state" role="status">Checking the local module…</p>
  <div id="answer" tabindex="-1"></div>
  <div class="row" id="tools" hidden><button id="copy">${index ? "Save answer" : "Save weighing"} ↓</button>
    ${index ? "" : `<button id="save-check" hidden>Save command check ↓</button>`}
    <button id="inspect" aria-expanded="false" aria-controls="raw">${index ? "Index JSON" : "Weighing JSON"}</button></div>
  <pre id="raw" hidden></pre>
  ${index ? "" : dutyPanel()}
  <details id="input"><summary>Recipe and weighing record</summary>
    <p>Open both TOML files or edit these inputs. Up to 256 KiB each. Your files stay in this tab.
      Editing text uses LF line endings. The example buttons replace both inputs.</p>
    <fieldset id="documents" disabled>
      <div class="new-record">
        <div class="row"><button id="prepare" aria-controls="blank" aria-expanded="false">Prepare blank record</button>
          <span>Start a new weighing from the recipe below. Your current record stays intact.</span></div>
        <p id="form-status" role="status"></p>
        <div id="blank" hidden>
          <details id="entry">
            <summary>Enter readings here</summary>
            <p id="entry-guide">Record each separate dispense on one balance. Enter a value, a fraction or a range
              such as 69.9 .. 70.1. Corrected grams = scale factor × reading + offset.
              Use a scale factor from 0.5 to 2. Enter 100% as 1.
              ${index ? "Cite the water estimate even if zero. Explain each exclusion from the active hydrogen balance."
                : "This checks the feed. Add your own article and scans separately for a heat calculation."}</p>
            <p>Drafts stay in this tab with the matching recipe until you reload or close it.
              Checking a draft leaves the open record and its answer unchanged.</p>
            <div id="entry-fields"></div>
            <button type="button" id="check-entry">Check these readings</button>
            <div id="entry-status" role="status"></div>
            <button type="button" id="save-entry" hidden>Save entered record ↓</button>
          </details>
          <h3>Working with a file</h3>
          <p>Fill the empty fields in a separate file, then choose <strong>Open record</strong>.
            Never use a new recipe ID to relabel an earlier weighing.
            ${index ? "Include the source for residual water and each exclusion." : "Add your own article and scans for a heat calculation."}</p>
          <button id="save-blank">Save blank record ↓</button>
          <pre id="form-preview" tabindex="0" aria-label="Blank weighing record"></pre>
        </div>
      </div>
      <div class="editors">${editor("recipe", "Recipe · TOML")}${editor("record", index ? "Weighing · TOML" : "Weighing and scans · TOML")}</div>
      <div class="row"><button id="run">Calculate ↑</button><span id="notice" role="status"></span></div>
    </fieldset>
  </details>
  <details id="about"><summary>Method, module and license</summary>
    ${index ? windowMethod : `<p>Each trace is a series of time in seconds, indicated power and baseline power in mW.
      The signed area uses linear segments. The window correction and omitted heat use the record's assumptions.
      The two melting cycles must share a core, mass, gain and scan rate. The second cycle must come later.</p>
    <p>This calculator takes scan sample masses from 0.01 mg upward, gain factors from 0.5 to 2,
      core enthalpies up to 3000 J/g-core and rest temperatures from 100 K upward.
      Enter 0.001 g as 1 mg, 200000 J/kg as 200 J/g-core and 20 °C as 293.15 K.</p>
    <p>The shipped example uses a 5 s return time. The last excess powers of 4 and 2 mW contribute
      20 and 10 mJ beyond the recorded windows. The stronger example changes only the second acquisition and
      its label. The mismatch changes the second rate to 10 K/min.</p>
    <p>Terminal replay after saving the files</p>
    <pre>bun web/src/calculate.ts weighed recipe.toml record.toml
bun web/src/calculate.ts weighed recipe.toml record.toml --check-command</pre>`}
    <p>WebAssembly SHA-256</p><code id="digest">${pins.reviewed}</code>
    <p>Source closure</p><code>${escape(pins.manifest.closure_b3)}</code>
    <pre>${escape(readFileSync(file("../../LICENSE"), "utf8"))}</pre>
  </details>
</main>
<script type="application/json" id="example">${exampleText}</script>
<script type="application/octet-stream" id="module">${bytes.toString("base64")}</script>
<script>${script}</script>
</body></html>
`;
}

if (import.meta.main) {
  const args = Bun.argv.slice(2);
  const index = args[0] === "--index-window";
  if (index) args.shift();
  const [out] = args;
  if (!out || args.length !== 1 || !/\.html$/i.test(out)) {
    console.error("Usage: bun web/src/batch.ts [--index-window] NEW-FILE.html");
    process.exitCode = 2;
  } else {
    try {
      writeFileSync(out, await batchPage(index), { flag: "wx" });
      console.log(resolve(out));
    } catch (e) {
      console.error(e instanceof Error ? e.message : String(e));
      process.exitCode = 1;
    }
  }
}
