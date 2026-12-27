/**
 * Molecule identity: FrankenChemistry's SMILES reader and canonicaliser (fchem-molgraph), compiled to WebAssembly.
 * A structure is read, drawn from the graph the Rust returns, and given its content-addressed MoleculeId; the other
 * spellings of the same structure are read too, to show they land on the same ID.
 */
import { loadEngineWithRetry, renderLoadError } from "./engine";
import { $, $$, fit, loop, pause, reduced } from "./lib";
import { molview, type Graph } from "./molview";
import { MOLECULES, moleculeCard, spellHtml } from "./shared";

export default async function molecules(root: HTMLElement) {
  const form = $<HTMLFormElement>(root, "[data-mol-form]");
  const input = $<HTMLInputElement>(form, "input");
  const submitButton = $<HTMLButtonElement>(form, "button");
  const presets = $$<HTMLButtonElement>(root, "[data-mol]");
  const controls: (HTMLInputElement | HTMLButtonElement)[] = [input, submitButton, ...presets];
  const card = $(root, "[data-card]");
  const spell = $(root, "[data-spell]");
  const spellBox = $(root, ".spell");
  const stage = $(root, ".mol-view");
  const canvas = $<HTMLCanvasElement>(stage, "canvas");
  const empty = $(stage, "[data-empty]");
  const first = MOLECULES.find((m) => m.id === root.dataset.start) ?? MOLECULES[0]!;

  let view: ReturnType<typeof molview> | undefined;
  let drawing: ReturnType<typeof loop> | undefined;
  let liveRead: ((text: string, presetId?: string) => void) | undefined;
  let pending: { text: string; presetId?: string } | undefined;
  let shownText = first.smiles;

  const setDisabled = (off: boolean) => {
    for (const control of controls) control.disabled = off;
  };
  const markPreset = (presetId?: string) => {
    for (const b of presets) b.setAttribute("aria-pressed", String(b.dataset.mol === presetId));
  };
  const clearStructure = (presetId?: string) => {
    spell.replaceChildren();
    spellBox.hidden = true;
    empty.hidden = false;
    view?.show({ atoms: [], bonds: [], stereo: [] });
    markPreset(presetId);
    drawing?.poke();
  };
  function invalidate() {
    shownText = input.value;
    // Keep the retry control and the last explicit submission while the
    // input is locked. Retry rechecks the actual text before using either.
    if (root.dataset.state === "error" || (root.dataset.state === "loading" && input.disabled)) {
      clearStructure(pending?.text === input.value ? pending.presetId : undefined);
      return;
    }
    pending = undefined;
    card.textContent = "Read the edited SMILES to see its identity.";
    clearStructure();
  }
  window.addEventListener("pageshow", () => {
    if (input.value !== shownText) invalidate();
  });
  function markLoading(presetId?: string) {
    shownText = input.value;
    card.textContent = "Loading the molecule reader…";
    clearStructure(presetId);
  }

  for (const b of presets)
    b.addEventListener("click", () => {
      if (root.dataset.state === "error") return;
      const m = MOLECULES.find((x) => x.id === b.dataset.mol)!;
      input.value = m.smiles;
      if (liveRead) liveRead(m.smiles, m.id);
      else {
        pending = { text: m.smiles, presetId: m.id };
        markLoading(m.id);
      }
    });
  input.addEventListener("input", () => {
    if (root.dataset.state === "error") return;
    invalidate();
  });
  form.addEventListener("submit", (ev) => {
    ev.preventDefault();
    if (root.dataset.state === "error") return;
    const text = input.value;
    const match = MOLECULES.find((m) => m.smiles === text);
    if (liveRead) liveRead(text, match?.id);
    else {
      pending = { text, presetId: match?.id };
      markLoading(match?.id);
    }
  });

  const { engine: e, restoreFocus } = await loadEngineWithRetry({
    onLoading(retrying) {
      root.dataset.state = "loading";
      setDisabled(retrying);
      card.setAttribute("aria-busy", "true");
      if (pending && pending.text !== input.value) pending = undefined;
      if (retrying || pending) markLoading(pending?.presetId);
      else if (input.value !== first.smiles) invalidate();
    },
    onError() {
      root.dataset.state = "error";
      setDisabled(true);
      card.removeAttribute("aria-busy");
      clearStructure(pending?.text === input.value ? pending.presetId : undefined);
      return renderLoadError(card, "The molecule reader could not load. Check your connection and try again.");
    },
  });

  // The figure starts while the page scrolls towards it, so it starts in steps, each its own task: the WebGL view, then
  // the first molecule read and drawn. Done in one task, the start held the page for a frame or more on a phone.
  await pause();
  try {
    view = molview(canvas);
  } catch (error) {
    console.warn("The molecule view needs WebGL", error);
    stage.classList.add("flat");
  }
  // The controls come alive in the same task as the first read, so a click cannot land between them.
  await pause();

  function read(text: string, presetId?: string) {
    shownText = text;
    pending = undefined;
    const a = e.smiles(text);
    const micros = e.lastMicros;
    card.innerHTML = moleculeCard(a.json, micros);
    const preset = MOLECULES.find((m) => m.id === presetId);
    const rows = [{ text, note: preset ? "as typed" : "your input", j: a.json }];
    if (a.status === 0 && preset) for (const s of preset.spellings) rows.push({ text: s.text, note: s.note, j: e.smiles(s.text).json });
    spell.innerHTML = spellHtml(rows);
    spellBox.hidden = rows.length < 2;
    empty.hidden = a.status === 0;
    if (a.status === 0) view?.show(a.json as unknown as Graph);
    else view?.show({ atoms: [], bonds: [], stereo: [] });
    markPreset(presetId);
    drawing?.poke();
  }
  liveRead = read;
  if (view) {
    const v = view;
    fit(canvas, (w, h, r) => {
      v.size(w, h, r);
      drawing?.poke();
    });
    let last: { x: number; y: number } | null = null;
    canvas.addEventListener("pointerdown", (ev) => {
      last = { x: ev.clientX, y: ev.clientY };
      canvas.setPointerCapture(ev.pointerId);
      v.hold(true);
    });
    canvas.addEventListener("pointermove", (ev) => {
      if (!last) return;
      v.drag(ev.clientX - last.x, ev.clientY - last.y);
      last = { x: ev.clientX, y: ev.clientY };
      drawing?.poke();
    });
    const up = () => {
      last = null;
      v.hold(false);
    };
    canvas.addEventListener("pointerup", up);
    canvas.addEventListener("pointercancel", up);
    // Once a molecule has grown in, all that moves is its slow rocking and the halos' pulse: 30 frames a second carry
    // that with half the drawing. Growing in and dragging poke every frame.
    drawing = loop(
      stage,
      (dt) => {
        v.frame(dt, !reduced);
        if (v.busy(!reduced)) drawing?.poke();
      },
      !reduced,
      30,
    );
  }
  card.removeAttribute("aria-busy");
  delete root.dataset.state;
  if (pending && input.value === pending.text) read(pending.text, pending.presetId);
  else if (input.value === first.smiles) read(first.smiles, first.id);
  else invalidate();
  setDisabled(false);
  if (restoreFocus && (!document.activeElement || document.activeElement === document.body)) {
    input.focus({ preventScroll: true });
  }
  stage.dataset.live = "";
}
