import { decodeDocument, fileLimit } from "../batch-input";
import { padWeighing } from "../pad-weighing";
import { connectDuty } from "../duty-view";
import { editableEngine } from "../index-scale";
import { indexWindow } from "../index-window";
import { prepareWeighing } from "../weighing-form";
import { connectEntry, refusalText } from "./weighing-entry";
import { windowExample, windowView } from "../window-view";

const get = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
const state = get("state");
const answer = get("answer");
const notice = get("notice");
const documents = get<HTMLFieldSetElement>("documents");
const prepare = get("prepare");
const prepareLabel = prepare.textContent;
const formStatus = get("form-status");
const preview = get("form-preview");
const examples = get<HTMLFieldSetElement>("examples");
const cases = document.querySelectorAll<HTMLButtonElement>("[data-case]");
const settings = document.querySelector<HTMLFieldSetElement>("#settings");
const fields = [...document.querySelectorAll<HTMLInputElement>("[data-field]")];
const include = get<HTMLInputElement>("include");
type Inputs = { recipe: string; record: string; limits?: string[]; include?: boolean };
let inputs: Inputs;
let saved: Inputs | undefined;
let response = "";
let command = "";
const saveCheck = document.querySelector<HTMLButtonElement>("#save-check");

function save(name: string, text: string, type: string) {
  const link = document.createElement("a");
  link.download = name;
  link.href = URL.createObjectURL(new Blob([text], { type }));
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}

const duty = connectDuty(save, syncInputs);
let entry: ReturnType<typeof connectEntry> | undefined;

function clearForm() {
  entry?.();
  prepare.setAttribute("aria-expanded", "false");
  prepare.textContent = prepareLabel;
  get("blank").hidden = true;
  formStatus.textContent = preview.textContent = "";
}

function reset(message: string, keepEntry = false) {
  if (keepEntry) {
    // The open entry still needs to show why this draft cannot be saved.
    get("save-blank").hidden = true;
    formStatus.textContent = preview.textContent = "";
  } else clearForm();
  duty();
  answer.replaceChildren();
  get("tools").hidden = get("raw").hidden = true;
  get("inspect").setAttribute("aria-expanded", "false");
  get("raw").textContent = response = "";
  command = "";
  if (saveCheck) saveCheck.hidden = true;
  state.textContent = notice.textContent = message;
}

function remember(keepEntry = false) {
  saved = { ...inputs };
  get("edit").textContent = "My inputs ↓";
  for (const button of cases) button.setAttribute("aria-pressed", "false");
  reset("Inputs changed. Calculate to see a new answer.", keepEntry);
}

// Restoring a form can bypass input events. Keep the original file bytes when
// the only difference is the textarea's normalization of line endings.
function syncInputs(keepEntry = false) {
  let changed = false;
  for (const name of ["recipe", "record"] as const) {
    const visible = get<HTMLTextAreaElement>(name).value;
    if (visible !== inputs[name].replace(/\r\n?/g, "\n")) {
      inputs[name] = visible;
      changed = true;
    }
  }
  if (settings && (include.checked !== inputs.include || fields.some((field, i) => field.value !== inputs.limits![i]))) {
    inputs.limits = fields.map(field => field.value);
    inputs.include = include.checked;
    changed = true;
  }
  if (changed) remember(keepEntry);
}

function onBatchClick(button: Element, action: () => void) {
  button.addEventListener("click", () => {
    syncInputs();
    action();
  });
}

function editor(name: "recipe" | "record") {
  const area = get<HTMLTextAreaElement>(name);
  const file = get<HTMLInputElement>("file-" + name);
  function changed(text: string) {
    inputs[name] = text;
    remember();
  }
  area.addEventListener("input", () => changed(area.value));
  document.querySelector(`[data-load="${name}"]`)!.addEventListener("click", () => file.click());
  onBatchClick(document.querySelector(`[data-save="${name}"]`)!, () => save(name + ".toml", inputs[name], "text/plain"));
  file.addEventListener("change", async () => {
    const chosen = file.files?.[0];
    if (!chosen) return;
    // Neither a new calculation nor a second import can race an unfinished read.
    file.value = "";
    documents.disabled = examples.disabled = true;
    if (settings) settings.disabled = true;
    reset("Reading " + name + "…");
    try {
      if (chosen.size > fileLimit) throw Error("Input exceeds 256 KiB.");
      const text = decodeDocument(new Uint8Array(await chosen.arrayBuffer()));
      // A textarea displays LF line endings. Keep the input bytes for replay until the user edits it.
      area.value = text;
      changed(text);
    } catch (e) {
      area.value = "";
      changed("");
      reset(`FCHEM-IO-BRIDGE · Check the ${name} file and select it again. ${message(e)}`);
    } finally {
      documents.disabled = examples.disabled = false;
      if (settings) settings.disabled = false;
    }
  });
}

function message(e: unknown) {
  return e instanceof Error ? e.message : String(e);
}

function showInputs(next: Inputs) {
  inputs = { ...next };
  get<HTMLTextAreaElement>("recipe").value = inputs.recipe;
  get<HTMLTextAreaElement>("record").value = inputs.record;
  if (settings) {
    fields.forEach((field, i) => field.value = inputs.limits![i]!);
    include.checked = inputs.include!;
  }
}

async function start() {
  let preset: Inputs;
  try {
    const parsed = JSON.parse(get("example").textContent ?? "");
    if (typeof parsed?.recipe !== "string" || typeof parsed?.record !== "string") throw Error();
    preset = { recipe: parsed.recipe, record: parsed.record };
  } catch {
    throw Error("The embedded example is missing or unreadable.");
  }
  const binary = atob(get("module").textContent!);
  const bytes = Uint8Array.from(binary, c => c.charCodeAt(0));
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  if (Array.from(digest, b => b.toString(16).padStart(2, "0")).join("") !== get("digest").textContent)
    throw Error("The embedded module no longer matches its reviewed SHA-256.");
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const engine = editableEngine(instance);
  const showEntry = connectEntry(engine, save, () => syncInputs(true));
  entry = showEntry;

  function run() {
    reset("");
    try {
      const pad = settings ? null : padWeighing(engine, inputs.recipe, inputs.record);
      const result = pad?.weighing ?? indexWindow(engine, inputs.recipe, inputs.limits!, inputs.include ? inputs.record : undefined);
      answer.innerHTML = pad?.html ?? windowView(result);
      if (result.status === 0) {
        response = result.line.endsWith("\n") ? result.line : result.line + "\n";
        get("raw").textContent = JSON.stringify(result.json, null, 2);
        get("tools").hidden = false;
        if (saveCheck && pad?.check) {
          command = pad.check.endsWith("\n") ? pad.check : pad.check + "\n";
          saveCheck.hidden = false;
        }
        notice.textContent = "Calculated.";
        const article = result.json.article as { latent_capacity?: { branch: string } } | undefined;
        if (pad && article?.latent_capacity?.branch === "melting")
          duty({ weighed: result, recipe: engine.recipe(inputs.recipe) });
      } else {
        notice.textContent = "Refused. Check the reason above.";
      }
    } catch (e) {
      reset("FCHEM-IO-BRIDGE · " + message(e) + " Check the inputs and retry.");
    }
  }

  function select(kind: string) {
    let { record } = preset;
    if (kind === "larger") {
      record = record.replace('["10","9","2"], ["20","5","3"]', '["10","23","2"], ["20","9","3"]')
        .replace("paired-melt-v1 repeat control", "paired-melt-v1 high control")
        .replace("29a33a8f386ddd90d60e6bd4ab98546f9bd211624906a59838885734dabbef5d",
          "22ce80f9822a53fc4112e1b8a202fd05e473aafbab157eea9f2f8ccd8e2a1e23");
    }
    if (kind === "different")
      record = record.replace('scan_rate_k_per_min = "5"\ncycle_index = "3"', 'scan_rate_k_per_min = "10"\ncycle_index = "3"');
    for (const button of cases) button.setAttribute("aria-pressed", String(button.dataset.case === kind));
    if (settings) {
      const limits = [...windowExample];
      if (kind === "tight") [limits[0], limits[1]] = ["101", "109"];
      if (kind === "coarse") limits[2] = "1";
      if (kind === "water") record = record.replace('water = "0.06"', 'water = "0.061"');
      if (kind === "moisture") {
        record = record.replace('residual_water_g = "0"', 'residual_water_g = ["0", "0.02"]')
          .replace("assume no additional moisture", "assume up to 20 mg additional moisture in the other feeds");
      }
      if (kind === "article") record = record.replace('indicated_g = ["124", "126"]', 'indicated_g = "161.1"');
      showInputs({ recipe: preset.recipe, record, limits, include: true });
    } else {
      showInputs({ recipe: preset.recipe, record });
    }
    run();
  }

  if (settings) {
    settings.addEventListener("input", () => {
      inputs.limits = fields.map(field => field.value);
      inputs.include = include.checked;
      remember();
      state.textContent = "Settings changed. Check the band to see a new answer.";
    });
    onBatchClick(get("apply"), run);
    settings.disabled = false;
  }

  editor("recipe");
  editor("record");
  prepare.addEventListener("click", () => {
    // Synchronization can clear the form. Honor the action the button offered.
    const closing = prepare.getAttribute("aria-expanded") === "true";
    syncInputs();
    clearForm();
    if (closing) return;
    try {
      const { answer: { json }, sheet } = prepareWeighing(engine, inputs.recipe, !!settings);
      if (!sheet) {
        formStatus.textContent = refusalText(json);
        return;
      }
      showEntry(sheet);
      preview.textContent = String(json.toml);
      formStatus.textContent = `${json.slot_count} separate readings. ` + (json.programmed_total_g === null
        ? "Enter the programmed batch mass in grams. The recipe gives proportions only."
        : `Programmed total · ${json.programmed_total_g} g. Keep the full value.`);
      get("save-blank").hidden = false;
      get("blank").hidden = false;
      prepare.textContent = "Close preview";
      prepare.setAttribute("aria-expanded", "true");
    } catch (e) {
      formStatus.textContent = "FCHEM-IO-BRIDGE · " + message(e) + " Check the recipe and retry.";
    }
  });
  onBatchClick(get("save-blank"), () => {
    if (preview.textContent) save("new-weighing.toml", preview.textContent, "text/plain");
  });
  for (const button of cases) onBatchClick(button, () => select(button.dataset.case!));
  onBatchClick(get("edit"), () => {
    if (saved && [...cases].some(b => b.getAttribute("aria-pressed") === "true")) {
      showInputs(saved);
      for (const button of cases) button.setAttribute("aria-pressed", "false");
      reset("Restored your inputs. Calculate to see a new answer.");
    }
    const panel = get<HTMLDetailsElement>("input");
    panel.open = true;
    panel.scrollIntoView();
    get("recipe").focus({ preventScroll: true });
  });
  onBatchClick(get("run"), () => {
    run();
    const target = answer.childElementCount ? answer : state;
    target.scrollIntoView();
    target.focus({ preventScroll: true });
  });
  onBatchClick(get("copy"), () => {
    if (response) save(settings ? "index-window.json" : "weighed.json", response, "application/json");
  });
  if (saveCheck) onBatchClick(saveCheck, () => {
    if (command) save("weighed-check.json", command, "application/json");
  });
  onBatchClick(get("inspect"), () => {
    if (!response) return;
    const raw = get("raw");
    raw.hidden = !raw.hidden;
    get("inspect").setAttribute("aria-expanded", String(!raw.hidden));
  });
  documents.disabled = examples.disabled = false;
  select("example");
  window.addEventListener("pageshow", () => {
    if (!documents.disabled) syncInputs();
  });
}

start().catch(e => reset(`FCHEM-IO-BRIDGE · ${message(e)} Generate a fresh page from the reviewed module.`));
