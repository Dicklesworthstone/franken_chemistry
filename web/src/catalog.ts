/** A publication extract, kept separate from the simulated studies and from the unfilled matrix profile. */
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import { escape } from "./html";
import { blob } from "./layout";
import { title } from "./parts";
import { SCAN_PATH } from "./scan-model";

export const CATALOG_PATH = "/research/measurements/catalog/";
const reader = "docs/delivery/FW-50/inspect_anchors.py";
const reviewed = "f7bcd4ed496086df1f6cedd5b495f84e8b2ba598531674cfd579b011432721ed";

export type Row = {
  claim: string;
  observation: string;
  specimen: string;
  property: string;
  value: string;
  unit: string;
  method: string;
  context: string;
  model: string | null;
  uncertainty: { half_width: string; confidence: string; unit: string } | null;
};
type Source = {
  pack: string;
  doi: string;
  pmcid: string;
  attribution: string;
  rows: Row[];
  exclusions: string[];
};
export type Extract = { seal: string; scope: string; grants: never[]; sources: Source[] };

/** Verify rights, source and pack seals in the owning reader. Publish just the reviewed fields. */
export function readCatalog() {
  const raw = execFileSync("python3", ["-IB", reader, "--json"], {
    cwd: resolve(import.meta.dir, "../.."), encoding: "utf8", timeout: 120_000,
  });
  const { seal, scope, grants, sources } = JSON.parse(raw);
  return JSON.stringify({ seal, scope, grants, sources }) + "\n";
}

const studies: Record<string, string> = {
  PMC6212961: "Gama · 2018",
  PMC8235355: "Sobolciak · 2021",
  PMC8069015: "Morales-Cerrada · 2021",
  PMC9319899: "Kordovan · 2022",
};
const units: Record<string, string> = {
  "m^-3*kg": "kg/m³", "m^-3*mol": "mol/m³", "m^-1*kg*s^-2": "Pa", "m^2*s^-2": "J/kg",
  "m^2*s^-2*K^-1": "J/(kg·K)", "m*kg*s^-3*K^-1": "W/(m·K)", "m^2*s^-1": "m²/s",
  "1": "unitless", K: "K", s: "s",
};
const labels: Record<string, string> = {
  bulk_density: "Bulk density",
  compressive_stress_10pct: "Compressive stress at 10% strain",
  compressive_toughness: "Compressive toughness",
  compressive_young_modulus: "Young’s modulus in compression",
  latent_heat_melting_dsc: "Latent heat of melting · DSC",
  melting_end_temperature_dsc: "End of melting · DSC",
  melting_onset_temperature_dsc: "Melting onset · DSC",
  melting_peak_temperature_dsc: "Melting peak · DSC",
  pcm_mass_fraction_dsc_eq4: "Phase change material mass fraction · DSC",
  specific_heat_capacity_sensible: "Sensible heat capacity per mass",
  thermal_conductivity_kd2pro: "Thermal conductivity · KD2 Pro",
  gel_content_wt: "Gel content by mass",
  lldpe_crystallization_enthalpy_dsc: "LLDPE crystallization enthalpy · DSC",
  lldpe_crystallization_temperature_dsc: "LLDPE crystallization temperature · DSC",
  lldpe_melting_enthalpy_dsc: "LLDPE melting enthalpy · DSC",
  lldpe_melting_temperature_dsc: "LLDPE melting temperature · DSC",
  paraffin_crystallization_enthalpy_dsc: "Paraffin crystallization enthalpy · DSC",
  paraffin_crystallization_temperature_dsc: "Paraffin crystallization temperature · DSC",
  paraffin_melting_enthalpy_dsc: "Paraffin melting enthalpy · DSC",
  paraffin_melting_temperature_dsc: "Paraffin melting temperature · DSC",
  paraffin_solid_liquid_cryst_enthalpy_dsc: "Paraffin solidification enthalpy · DSC",
  paraffin_solid_liquid_cryst_temp_dsc: "Paraffin solidification temperature · DSC",
  paraffin_solid_liquid_melting_enthalpy_dsc: "Paraffin fusion enthalpy · DSC",
  paraffin_solid_liquid_melting_temp_dsc: "Paraffin fusion temperature · DSC",
  paraffin_solid_solid_enthalpy_cool_dsc: "Solid paraffin transition enthalpy on cooling · DSC",
  paraffin_solid_solid_enthalpy_heat_dsc: "Solid paraffin transition enthalpy on heating · DSC",
  paraffin_solid_solid_temp_cool_dsc: "Solid paraffin transition temperature on cooling · DSC",
  paraffin_solid_solid_temp_heat_dsc: "Solid paraffin transition temperature on heating · DSC",
  pore_volume_fraction: "Pore volume fraction",
  specific_heat_capacity_dsc_sapphire: "Specific heat capacity · DSC with sapphire",
  thermal_conductivity_tps: "Thermal conductivity · transient plane source",
  thermal_diffusivity_tps: "Thermal diffusivity · transient plane source",
  Eprime_DMA_Talpha_minus50: "Storage modulus at Tα − 50 K · DMA",
  Eprime_DMA_Talpha_plus50: "Storage modulus at Tα + 50 K · DMA",
  GC_pct: "Gel content",
  SI_THF_pct: "Swelling index in THF",
  ShoreA: "Shore A hardness",
  Talpha_DMA_1Hz: "Alpha relaxation temperature · DMA at 1 Hz",
  Tg_DSC_mid: "Glass transition midpoint · DSC",
  crosslink_density_dma_affine: "Crosslink density · DMA at 1 Hz",
  gelation_time_rheology_avg: "Mean gelation time · rheology",
  tga_char_800C_air: "Char fraction at 800 °C in air · TGA",
  tga_char_800C_argon: "Char fraction at 800 °C in argon · TGA",
  tga_td5_air: "Temperature at 5% mass loss in air · TGA",
  tga_td5_argon: "Temperature at 5% mass loss in argon · TGA",
  Tg_DSC_onset: "Glass transition onset · DSC",
  Tm_DSC_onset: "Melting onset · DSC",
  crosslink_density_dma_10Hz_affine: "Crosslink density · DMA at 10 Hz",
  crosslink_density_flory_rehner_toluene: "Crosslink density · swelling in toluene",
  degree_of_swelling_toluene_295K: "Degree of swelling in toluene at 295 K",
  gel_content_toluene_pct: "Gel content in toluene",
  swollen_polymer_volume_fraction: "Polymer volume fraction after swelling",
  tensile_strength_break: "Tensile strength at break",
  tensile_young_modulus: "Young’s modulus in tension",
  ultimate_elongation_pct: "Elongation at break",
};

// Match the CLI’s 12 significant digits. Preserve the sealed strings in the download.
const number = new Intl.NumberFormat("en-US", { maximumSignificantDigits: 12 });
const show = (raw: string) => number.format(Number(raw));

function entry(paper: Source, row: Row) {
  const unit = units[row.unit];
  const label = labels[row.property];
  if (!unit || !label) throw Error(`Review the display of ${row.property} [${row.unit}]`);
  const spread = row.uncertainty;
  const reported = spread ? ` ± ${show(spread.half_width)}` : "";
  const model = row.model ? `<small class="cat-model">Model estimate · ${escape(row.model)}</small>` : "";
  return `<details class="cat-entry" data-study="${paper.pmcid}" data-sample="${escape(row.specimen)}"
      data-spread="${spread ? "stated" : "missing"}" data-model="${row.model !== null}" id="${paper.pmcid}-${row.claim}">
    <summary>
      <span class="cat-specimen">${escape(row.specimen)}<small>${studies[paper.pmcid]}</small></span>
      <span class="cat-property">${label}${model}</span>
      <span class="cat-value">${show(row.value)}${reported} <span>${unit}</span>${spread ? "" : "<small>Spread unstated</small>"}</span>
    </summary>
    <div class="cat-origin">
      <p>${escape(row.context)}</p>
      <p><strong>Method</strong> <code>${escape(row.method)}</code></p>
      <p><strong>Property</strong> <code>${escape(row.property)}</code> · SI unit <code>${escape(row.unit)}</code></p>
      <p><a href="#${paper.pmcid}">Source ${paper.pmcid}</a> · <code>${escape(paper.pack)} / ${row.observation} / ${row.claim}</code></p>
    </div>
  </details>`;
}

function attribution(paper: Source) {
  return `<li id="${paper.pmcid}">
    <strong>${studies[paper.pmcid]} · ${paper.rows.length} values</strong>
    <p>${escape(paper.attribution)}</p>
    <a href="https://doi.org/${escape(paper.doi)}">Open article · ${escape(paper.doi)}</a>
  </li>`;
}

/** Pin only the reviewed public projection, including complete attribution and limitations. */
export function reviewedCatalog(data: string): Extract {
  if (Bun.SHA256.hash(data, "hex") !== reviewed) throw Error("Unreviewed published material data");
  return JSON.parse(data);
}

export function catalog(data: string) {
  const { sources } = reviewedCatalog(data);
  const rows = sources.flatMap(s => s.rows);
  const noSpread = rows.filter(r => !r.uncertainty).length;
  const models = rows.filter(r => r.model).length;
  const specimen = rows.filter(r => r.specimen === "SUPUR-1" && r.model);
  const bars = [
    ["crosslink_density_dma_10Hz_affine", "Elasticity at 10 Hz"],
    ["crosslink_density_flory_rehner_toluene", "Swelling in toluene"],
  ] as const;
  return `<article class="rn wrap cat" data-pagefind-body>
    <header class="rn-head">
      <a class="crumbs" href="/research/measurements/">← Measurement tools</a>
      <p class="kick"><span class="joint on" aria-hidden="true"></span>Published data · ${sources.length} papers</p>
      <div class="cat-intro">
        <div>
          <h1 class="d2" data-pagefind-meta="title">${title("Material *data*")}</h1>
          <p class="lede">Find a foam or polymer by sample, property or test method. Open a row to see how the authors obtained the value.</p>
          <nav aria-label="Data and papers"><a href="${SCAN_PATH}">Compare melting curves →</a>
            <a href="#sources">Sources and limits</a>
            <a href="${CATALOG_PATH}data.json" download="material-data.json">Download all ${rows.length} values ↓</a></nav>
        </div>
        <figure class="cat-chart">
          <figcaption>One sample, two estimates</figcaption>
          <p>SUPUR-1 · crosslink density in mol/m³</p>
          ${bars.map(([key, name]) => {
            const value = specimen.find(r => r.property === key)!.value;
            return `<div><span>${name}</span><b>${show(value)}</b>
              <meter min="0" max="4000" value="${Number(value)}" aria-label="${name} in mol/m³"></meter></div>`;
          }).join("")}
          <p>Both depend on a model. Neither has a reported spread.</p>
        </figure>
      </div>
    </header>
    <form id="cat-filters" role="search" hidden>
      <div class="cat-fields">
        <label>Search the tables<input name="q" type="search" placeholder="Sample, property or method" maxlength="120" autocomplete="off"></label>
        <label>Paper<select name="paper"><option value="">All papers</option>
          ${sources.map(s => `<option value="${s.pmcid}">${studies[s.pmcid]}</option>`).join("")}</select></label>
        <label>Reported spread<select name="spread"><option value="">All values</option>
          <option value="stated">Stated</option><option value="missing">Unstated</option></select></label>
      </div>
      <div class="cat-choices">
        <label><input type="checkbox" name="model" value="1"> Model estimates only</label>
        <button type="button" data-example="SUPUR-1 crosslink">SUPUR-1 crosslinks</button>
        <button type="button" data-example="PUF-PCM5.0">PUF-PCM5.0</button>
        <button type="button" data-example="thermal conductivity">Thermal conductivity</button>
      </div>
    </form>
    <div class="cat-count">
      <strong id="cat-total" role="status">${rows.length} values</strong>
      <button type="reset" form="cat-filters" hidden>Clear filters</button>
    </div>
    <p class="cat-help">± marks a reported standard deviation. A missing spread stays unknown. Shares use fractions, so 0.748 means 74.8%.</p>
    <p id="cat-empty" hidden>Try a shorter search or clear the filters to see every paper.</p>
    <div id="cat-list">
      ${sources.map(paper => paper.rows.toSorted((a, b) =>
        a.specimen.localeCompare(b.specimen, "en", { numeric: true }) || a.property.localeCompare(b.property, "en")
      ).map(row => entry(paper, row)).join("")).join("")}
    </div>
    <section id="sources" aria-labelledby="cat-notes">
      <h2 class="d3" id="cat-notes">Sources and limits</h2>
      <p>FrankenChemistry transcribed these article tables, converted the quantities to SI and shows up to 12 significant digits.
      The download keeps the stored decimals. Unit 1 denotes a pure number. A name ending in <code>_pct</code> still uses a ratio.</p>
      <p>The curators stored standard deviations as half-widths under a normal one-sigma convention.
      ${noSpread} values have no stated spread. They marked ${models} results as model estimates. Other entries may also involve calculations.
      Rows from one sample can share observations. These papers establish no independent acquisitions or validation grants.</p>
      <p>The tables omit the disputed apparent heat capacity of PUF-PCM5.0 and an unreported affine crosslink density for D1.
      <a href="${blob("docs/delivery/FW-50/ANOMALIES.md")}">Read the exclusions</a>.</p>
      <p>All four papers use <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>. Keep the article credits with reused data.</p>
      <ol>${sources.map(attribution).join("")}</ol>
      <a href="#main">Back to material data ↑</a>
    </section>
  </article>`;
}
