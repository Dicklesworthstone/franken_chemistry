import { checkEntry, EntryError, type Sheet } from "../weighing-entry";
import type { Engine } from "../figures/engine";
import type { EntryField } from "../weighing-form";
import { calibration } from "../window-view";

function control(field: EntryField) {
  if (field.kind === "origin") {
    const select = document.createElement("select");
    select.add(new Option("Choose origin…", ""));
    select.add(new Option("Illustrative example", "illustrative"));
    select.add(new Option("Batch record", "batch_record"));
    return select;
  }
  const input = document.createElement("input");
  input.type = "text";
  if (field.kind === "quantity") {
    input.placeholder = "Value or low .. high";
    input.setAttribute("aria-describedby", "entry-guide");
  }
  return input;
}

/** A refusal as one line of text: its code, the reason, and what the engine says to do next. */
export function refusalText(json: Record<string, unknown>) {
  const actions = Array.isArray(json.next_actions) ? json.next_actions : [];
  const reason = String(json.reason);
  return `${json.code} · ${/[.!?]$/.test(reason) ? reason : reason + "."} ` +
    String(actions[0] ?? "Check the documents and try again.");
}

/** Keep a separate, unsaved draft for each exact recipe in this tab. Never copy the open weighing. */
export function connectEntry(
  engine: Pick<Engine, "weighed">, save: (name: string, data: string, type: string) => void,
  recipeChanged: () => void,
) {
  const panel = document.querySelector<HTMLDetailsElement>("#entry")!;
  const legend = panel.querySelector("summary")!;
  const body = document.getElementById("entry-fields")!;
  const status = document.getElementById("entry-status")!;
  const download = document.getElementById("save-entry")!;
  const recipe = document.querySelector<HTMLTextAreaElement>("#recipe")!;
  const drafts = new Map<string, string[]>();
  let sheet: Sheet | undefined;
  let inputs: (HTMLSelectElement | HTMLInputElement)[] = [];
  let checked: { values: string[]; toml: string } | undefined;

  function invalidate() {
    checked = undefined;
    download.hidden = true;
    status.replaceChildren();
    status.removeAttribute("data-outcome");
  }
  function rememberDraft() {
    if (!sheet) return;
    const values = inputs.map(input => input.value);
    if (drafts.has(sheet.digest) || values.some(Boolean)) drafts.set(sheet.digest, values);
  }
  function changed() {
    invalidate();
    rememberDraft();
  }
  body.addEventListener("input", changed);
  body.addEventListener("change", changed);
  window.addEventListener("pagehide", invalidate);
  // A restored control can change without an input event. Textareas expose file line endings as LF.
  function currentRecipe(active: Sheet) {
    if (recipe.value === active.recipe.replace(/\r\n?/g, "\n")) return true;
    invalidate();
    recipeChanged();
    status.textContent = "The recipe changed. Reopen the intended recipe and prepare its blank again.";
    return false;
  }
  document.getElementById("check-entry")!.addEventListener("click", () => {
    invalidate();
    if (!sheet || !currentRecipe(sheet)) return;
    try {
      const values = inputs.map(input => input.value);
      const { answer, evidence, toml } = checkEntry(engine, sheet, values);
      if (toml && evidence) {
        const fits = evidence.command_match.status === "compatible";
        status.dataset.outcome = fits ? "fits" : "conflict";
        status.innerHTML = `<strong>${fits ? "These readings can match the recipe." : "These readings differ from the recipe."}</strong>
          ${calibration(evidence)}`;
        checked = { values, toml };
        download.hidden = false;
      } else {
        status.textContent = refusalText(answer.json);
      }
    } catch (e) {
      status.textContent = "FCHEM-IO-BRIDGE · " + (e instanceof Error ? e.message : String(e));
      if (e instanceof EntryError) inputs[e.index]?.focus();
    }
  });
  function currentEntry() {
    const current = checked;
    if (!current || !sheet || !currentRecipe(sheet)) return;
    if (inputs.some((input, i) => input.value !== current.values[i])) {
      changed();
      status.textContent = "Readings changed. Check them again before saving.";
      return;
    }
    return current;
  }
  window.addEventListener("pageshow", currentEntry);
  download.addEventListener("click", () => {
    const current = currentEntry();
    if (current) save("entered-weighing.toml", current.toml, "text/plain");
  });

  return (next?: Sheet) => {
    // A restored value may never have fired an input event. Keep it with the
    // sheet that supplied these controls, even if the recipe has since changed.
    rememberDraft();
    invalidate();
    panel.open = false;
    body.replaceChildren();
    inputs = [];
    sheet = next;
    if (!next) return;
    const draft = drafts.get(next.digest);
    legend.textContent = draft ? "Continue these readings" : "Enter readings here";
    let section: string | undefined;
    let group: HTMLFieldSetElement;
    for (const field of next.fields) {
      if (field.section !== section) {
        section = field.section;
        group = document.createElement("fieldset");
        const title = document.createElement("legend");
        title.textContent = section;
        group.append(title);
        body.append(group);
      }
      const row = document.createElement("div");
      const input = control(field);
      const label = document.createElement("label");
      input.id = "entry-field-" + inputs.length;
      label.htmlFor = input.id;
      label.textContent = field.label;
      input.autocomplete = "off";
      input.required = true;
      input.value = draft?.[inputs.length] ?? "";
      inputs.push(input);
      row.append(label, input);
      group!.append(row);
    }
  };
}
