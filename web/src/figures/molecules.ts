/**
 * Molecule identity: FrankenChemistry's SMILES reader and canonicaliser (fchem-molgraph), compiled to WebAssembly.
 * A structure is read, drawn from the graph the Rust returns, and given its content-addressed MoleculeId; the other
 * spellings of the same structure are read too, to show they land on the same ID.
 */
import { engine } from "./engine";
import { $, $$, fit, loop, pause, reduced } from "./lib";
import { molview, type Graph } from "./molview";
import { MOLECULES, moleculeCard, spellHtml } from "./shared";

export default async function molecules(root: HTMLElement) {
  const e = await engine();
  const form = $<HTMLFormElement>(root, "[data-mol-form]");
  const input = $<HTMLInputElement>(form, "input");
  const presets = $$<HTMLButtonElement>(root, "[data-mol]");
  const card = $(root, "[data-card]");
  const spell = $(root, "[data-spell]");
  const spellBox = $(root, ".spell");
  const stage = $(root, ".mol-view");
  const canvas = $<HTMLCanvasElement>(stage, "canvas");
  const empty = $(stage, "[data-empty]");

  // The figure starts while the page scrolls towards it, so it starts in steps, each its own task: the WebGL view, then
  // the first molecule read and drawn. Done in one task, the start held the page for a frame or more on a phone.
  await pause();
  let view: ReturnType<typeof molview> | undefined;
  try {
    view = molview(canvas);
  } catch (error) {
    console.warn("The molecule view needs WebGL", error);
    stage.classList.add("flat");
  }
  // The controls come alive in the same task as the first read, so a click cannot land between them.
  await pause();

  function read(text: string, presetId?: string) {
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
    for (const b of presets) b.setAttribute("aria-pressed", String(b.dataset.mol === presetId));
    drawing?.poke();
  }

  for (const b of presets)
    b.addEventListener("click", () => {
      const m = MOLECULES.find((x) => x.id === b.dataset.mol)!;
      input.value = m.smiles;
      read(m.smiles, m.id);
    });
  function invalidate() {
    card.textContent = "Read the edited SMILES to see its identity.";
    spell.replaceChildren();
    spellBox.hidden = true;
    empty.hidden = false;
    view?.show({ atoms: [], bonds: [], stereo: [] });
    for (const b of presets) b.setAttribute("aria-pressed", "false");
    drawing?.poke();
  }
  input.addEventListener("input", invalidate);
  form.addEventListener("submit", (ev) => {
    ev.preventDefault();
    const text = input.value.trim();
    const match = MOLECULES.find((m) => m.smiles === text);
    read(text, match?.id);
  });

  let drawing: ReturnType<typeof loop> | undefined;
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
  const first = MOLECULES.find((m) => m.id === root.dataset.start) ?? MOLECULES[0]!;
  if (input.value === first.smiles) read(first.smiles, first.id);
  else invalidate();
  stage.dataset.live = "";
}
