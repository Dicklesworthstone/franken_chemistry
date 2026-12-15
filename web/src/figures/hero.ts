/**
 * The hero: a live beaker of polyurethane foam. FrankenChemistry's pu calculator, compiled to WebAssembly, computes
 * the isocyanate dose, the urea links and the CO₂ for the recipe the controls describe; the foam rises with that CO₂,
 * and the readouts pinned to the beaker print the calculator's numbers with what kind of number each one is.
 * A request it refuses (water left out) gets no foam, no dose and the refusal code.
 */
import { beaker, type Pins } from "./beaker";
import { engine } from "./engine";
import { $, $$, fit, loop, range, reduced, seg, toggle } from "./lib";
import { FOAM, foamArgs, foamView, receiptValue, span } from "./shared";

const g = (v: number, d = 1) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });
/** The CO₂ from 5 g of water, the top of the slider: the foam's full rise. */
const MAX_CO2 = 5 / 9.0075 / 2;

export default async function hero(root: HTMLElement) {
  const e = await engine();
  const stage = $(root, ".hero-stage");
  const canvas = $<HTMLCanvasElement>(stage, "canvas");
  const pins = new Map($$(stage, "[data-pin]").map((el) => [el.dataset.pin!, el]));
  const refusal = $(root, "[data-refusal]");
  const okRows = [$(root, "[data-ok]"), $(root, ".tallybar"), $(root, ".tallykeys")];
  const n = (k: string) => $(root, `[data-n="${k}"]`);
  const bar = (k: string) => $(root, `[data-bar="${k}"]`);
  const receipts = $$(root, ".receipts [data-r]");
  const state = { water: FOAM.water, index: FOAM.index, iso: "tdi", dry: false };
  /** The drawing loop; set once the scene exists. Changes before then are drawn by its first frame. */
  let view: { poke(): void } | undefined;
  /** Set when a pin's width may have changed (new text, a resize, a font); the next frame measures them again. */
  let stale = true;

  let gl: ReturnType<typeof beaker> | undefined;
  try {
    gl = beaker(canvas, matchMedia("(max-width: 699px)").matches);
  } catch (error) {
    // No WebGL: the readouts stay, laid out as a list instead of pinned to a picture.
    console.warn("The beaker needs WebGL", error);
    stage.classList.add("flat");
  }

  /** One readout: its value, and the tag that says what kind of number it is. */
  const pin = (id: string, value: string, tag: "input" | "computed" | "refused", label?: string) => {
    const el = pins.get(id);
    if (!el) return;
    $(el, "b").textContent = value;
    if (label) $(el, "span").textContent = label;
    const t = $(el, "em");
    t.className = `tag ${tag}`;
    t.textContent = tag === "input" ? "Input" : tag === "computed" ? "Computed" : "Refused";
    el.classList.toggle("off", tag === "refused");
    stale = true;
  };

  function compute() {
    const answer = e.pu(foamArgs(state.dry ? null : state.water, state.index, state.iso));
    const refused = answer.status !== 0;
    root.toggleAttribute("data-refused", refused);
    refusal.hidden = !refused;
    for (const el of okRows) el.hidden = refused;
    const isoName = state.iso === "mdi" ? "Polymeric MDI" : "TDI 80/20";
    if (refused) {
      const j = answer.json as { code?: string; next_actions?: string[] };
      $(refusal, "[data-code]").textContent = j.code ?? "refused";
      $(refusal, "[data-why]").textContent = j.next_actions?.[0] ?? "";
      for (const el of receipts) el.classList.add("off");
      pin("water", state.dry ? "not stated" : `${g(state.water)} g`, state.dry ? "refused" : "input");
      pin("iso", "—", "refused", `${isoName} to weigh`);
      for (const id of ["co2", "urea", "urethane"]) pin(id, "—", "refused");
      gl?.set({ rise: 0, iso: state.iso, refused: true });
      view?.poke();
      return;
    }
    const v = foamView(answer.json, state.index);
    n("iso").textContent = span(v.iso);
    n("water").textContent = `${Math.round(v.share * 100)}%`;
    n("polyol").textContent = `${Math.round((1 - v.share) * 100)}%`;
    bar("water").style.flexGrow = v.share.toFixed(4);
    bar("polyol").style.flexGrow = (1 - v.share).toFixed(4);
    receipts.forEach((el, i) => {
      el.classList.remove("off");
      const r = v.receipts[i];
      if (r) $(el, "[data-v]").textContent = receiptValue(r, i);
    });
    // Below index 100 the isocyanate runs short and which hydrogens it reaches is not computed, so these are bounds.
    const most = state.index < 100 ? "≤ " : "";
    pin("water", `${g(state.water)} g`, "input");
    pin("iso", `${span(v.iso)} g`, "computed", `${isoName} to weigh`);
    pin("co2", `${most}${span(v.co2, 3)} mol`, "computed");
    pin("urea", `${most}${span(v.urea, 3)} mol`, "computed");
    pin("urethane", `${most}${span(v.oh, 3)} eq`, "computed");
    gl?.set({ rise: Math.min(1, v.co2 / MAX_CO2), iso: state.iso, refused: false });
    view?.poke();
  }

  seg(root, "iso", (v) => {
    state.iso = v;
    compute();
  });
  toggle(root, "dry", (on) => {
    state.dry = on;
    compute();
  });
  range(root, "water", (v) => `${g(v)} g`, (v) => {
    state.water = v;
    compute();
  });
  range(root, "index", (v) => String(v), (v) => {
    state.index = v;
    compute();
  });

  if (!gl) {
    compute();
    return;
  }
  const scene = gl;
  const at: Pins = {};
  // Where a pin may sit: inside the stage, and to the right of the copy where the two overlap.
  const copy = document.querySelector<HTMLElement>(".hero-copy");
  let minX = 10;
  let maxX = 1e6;
  const bounds = () => {
    const s = stage.getBoundingClientRect();
    const c = copy?.getBoundingClientRect();
    maxX = s.width - 10;
    minX = c && c.right > s.left && c.top < s.bottom && c.bottom > s.top ? c.right - s.left + 16 : 10;
  };
  fit(canvas, (w, h, ratio) => {
    scene.size(w, h, ratio);
    bounds();
    view?.poke();
  });
  stage.addEventListener(
    "pointermove",
    (ev) => {
      const box = stage.getBoundingClientRect();
      scene.lean(((ev.clientX - box.left) / box.width) * 2 - 1);
      view?.poke();
    },
    { passive: true },
  );
  // Each pin's width is read only after something that can change it, and all of them before any pin is moved, so a
  // frame never forces a style pass between pins; a pin is written only when where it sits or whether it shows changes.
  const placed = [...pins].map(([id, el]) => ({ id, el, left: el.classList.contains("l"), w: 0, moved: "" }));
  const remeasure = () => {
    stale = true;
  };
  const sizes = new ResizeObserver(remeasure);
  for (const p of placed) sizes.observe(p.el, { box: "border-box" });
  addEventListener("resize", remeasure);
  document.fonts.addEventListener("loadingdone", remeasure);
  const drawing = loop(stage, (dt) => {
    scene.frame(dt, at, !reduced);
    if (stale) {
      stale = false;
      for (const p of placed) p.w = p.el.offsetWidth;
    }
    for (const p of placed) {
      const a = at[p.id];
      if (!a) continue;
      // The dot sits 0.42rem inside the pill's end, which the CSS translate accounts for.
      const x = p.left ? Math.max(a.x, minX + p.w - 7) : Math.min(a.x, maxX - p.w + 7);
      const moved = `translate3d(${x.toFixed(1)}px, ${a.y.toFixed(1)}px, 0)`;
      if (moved !== p.moved) {
        p.el.style.transform = moved;
        p.moved = moved;
      }
      if (p.el.hidden !== a.hidden) {
        p.el.hidden = a.hidden;
        stale = true;
      }
    }
    // With reduced motion the scene jumps to each new state, so one more frame settles it.
    if (reduced && !scene.settled()) drawing.poke();
  });
  view = drawing;
  compute();
  stage.dataset.live = "";
}
