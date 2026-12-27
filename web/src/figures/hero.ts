/**
 * The hero: a live beaker of polyurethane foam. FrankenChemistry's pu calculator, compiled to WebAssembly, computes
 * the isocyanate dose, the urea links and the CO₂ for the recipe the controls describe; the foam rises with that CO₂,
 * and the readouts pinned to the beaker print the calculator's numbers with what kind of number each one is.
 * A request it refuses (water left out) gets no foam, no dose and the refusal code.
 */
import { beaker, prepare, type Pins } from "./beaker";
import { loadEngineWithRetry, renderLoadError } from "./engine";
import { $, $$, fit, loop, range, reduced, seg, toggle } from "./lib";
import { FOAM, foamArgs, foamView, receiptDigits, setIv, type Iv } from "./shared";

const g = (v: number, d = 1) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });
/** The CO₂ from 5 g of water, the top of the slider: the foam's full rise. */
const MAX_CO2 = 5 / 9.0075 / 2;

/** Ends the task the hero is starting in and goes on in a new one, so a tap or a paint can run in between. */
const pause = (): Promise<void> => {
  const s = (globalThis as { scheduler?: { yield?: () => Promise<void> } }).scheduler;
  return s?.yield ? s.yield() : new Promise((resolve) => setTimeout(resolve, 0));
};

export default async function hero(root: HTMLElement) {
  // The hero starts in steps, each its own task, so that the first seconds of the page answer a tap: the calculator
  // downloads and compiles while the beaker is built, and is waited for before anything is computed.
  const state = { water: FOAM.water, index: FOAM.index, iso: "tdi", dry: false };
  /** Runs once the engine is loaded; pre-load control clicks and drags update `state` immediately. */
  let recompute: (() => void) | undefined;
  const iso = seg(root, "iso", (v) => {
    state.iso = v;
    recompute?.();
  });
  const dry = toggle(root, "dry", (on) => {
    state.dry = on;
    recompute?.();
  });
  const water = range(root, "water", (v) => `${g(v)} g`, (v) => {
    state.water = v;
    recompute?.();
  });
  const index = range(root, "index", (v) => String(v), (v) => {
    state.index = v;
    recompute?.();
  });
  // The user or browser form restoration can move a control before the figure mounts.
  if (iso.value in FOAM.iso) state.iso = iso.value;
  state.dry = dry.on;
  if (Number.isFinite(water.value)) state.water = water.value;
  if (Number.isFinite(index.value)) state.index = index.value;
  const waterInput = $<HTMLInputElement>(root, '[data-range="water"] input');
  const indexInput = $<HTMLInputElement>(root, '[data-range="index"] input');
  function syncSliders() {
    const w = waterInput.valueAsNumber, i = indexInput.valueAsNumber;
    if (w === state.water && i === state.index) return false;
    water.set(w);
    index.set(i);
    state.water = w;
    state.index = i;
    return true;
  }

  const stage = $(root, ".hero-stage");
  const canvas = $<HTMLCanvasElement>(stage, "canvas");
  const pins = new Map($$(stage, "[data-pin]").map((el) => [el.dataset.pin!, el]));
  const refusal = $(root, "[data-refusal]");
  const okRows = [$(root, "[data-ok]"), $(root, ".tallybar"), $(root, ".tallykeys")];
  const n = (k: string) => $(root, `[data-n="${k}"]`);
  const bar = (k: string) => $(root, `[data-bar="${k}"]`);
  const receipts = $$(root, ".receipts [data-r]");
  const receiptStatus = $(root, ".receipts-head .cs");
  const computedLabel = receiptStatus.textContent;
  const clearReading = (el: HTMLElement) => {
    setIv(el, null);
    el.textContent = "—";
  };
  /** The drawing loop; set once the scene exists. Changes before then are drawn by its first frame. */
  let view: { poke(): void } | undefined;
  /** Set when a pin's width may have changed (new text, a resize, a font); the next frame measures them again. */
  let stale = true;

  const out = $(root, "[data-out]");
  const notice = document.createElement("div");
  notice.setAttribute("role", "status");
  const controls = $$<HTMLInputElement | HTMLButtonElement>(root, ".console-place button, .console-dials input");

  function clearResult() {
    clearReading(n("iso"));
    for (const key of ["water", "polyol"]) {
      n(key).textContent = "—";
      bar(key).style.removeProperty("flex-grow");
    }
    for (const el of receipts) {
      el.classList.add("off");
      clearReading($(el, "[data-v]"));
    }
  }

  // The example from the static page describes only the initial recipe. Drop its
  // dose and exact receipts as soon as the displayed inputs differ or loading fails.
  function pending(failed = false) {
    root.removeAttribute("data-status");
    for (const el of okRows) el.hidden = true;
    clearResult();
    receiptStatus.className = "cs";
    receiptStatus.textContent = failed ? "Unavailable" : "Loading";
    for (const [id, el] of pins) {
      if (id === "polyol") continue; // Fixed recipe input, independent of the engine.
      if (id === "water") {
        $(el, "b").textContent = state.dry ? "not stated" : `${g(state.water)} g`;
        continue;
      }
      if (id === "iso") $(el, "span").textContent = state.iso === "mdi" ? "Polymeric MDI to weigh" : "TDI 80/20 to weigh";
      clearReading($(el, "b"));
      const tag = $(el, "em");
      tag.className = "tag";
      tag.textContent = receiptStatus.textContent;
    }
    if (!notice.parentNode) out.append(notice);
    if (!failed) notice.textContent = "Loading the foam calculator…";
  }

  recompute = () => pending(!!notice.querySelector("[data-retry]"));
  window.addEventListener("pageshow", () => {
    if (syncSliders()) recompute?.();
  });
  const ready = loadEngineWithRetry({
    onLoading(retrying) {
      out.setAttribute("aria-busy", "true");
      syncSliders();
      if (retrying || state.iso !== "tdi" || state.dry || state.water !== FOAM.water || state.index !== FOAM.index) {
        pending();
      }
    },
    onError() {
      for (const el of controls) el.disabled = true;
      out.removeAttribute("aria-busy");
      pending(true);
      return renderLoadError(notice, "The foam calculator could not load. Check your connection and try again.");
    },
  });

  // Build the beaker on the next task, in parallel with the first download.
  await pause();
  let gl: ReturnType<typeof beaker> | undefined;
  try {
    prepare();
    await pause();
    gl = beaker(canvas, matchMedia("(max-width: 699px)").matches);
  } catch (error) {
    // No WebGL: the readouts stay, laid out as a list instead of pinned to a picture.
    console.warn("The beaker needs WebGL", error);
    stage.classList.add("flat");
  }
  await pause();
  // The shaders compile in the GPU process while the controls are wired up; the first frame waits for them, not on them.
  const compiled = gl?.compile();
  await pause();
  const { engine: e, restoreFocus } = await ready;
  notice.remove();
  out.removeAttribute("aria-busy");
  for (const el of controls) el.disabled = false;
  syncSliders();
  if (restoreFocus && (!document.activeElement || document.activeElement === document.body)) {
    $(root, '[data-seg="iso"] [aria-pressed="true"]').focus({ preventScroll: true });
  }

  /** One readout: its value, and the tag that says what kind of number it is. A computed value is written from the
   * engine's exact endpoints and carries them (FW-69.02); plain text replaces it, endpoints and all. */
  type Computed = { pre?: string; v: Iv; d?: number; unit: string };
  const pin = (id: string, value: string | Computed, tag: "input" | "computed" | "refused", label?: string) => {
    const el = pins.get(id);
    if (!el) return;
    const b = $(el, "b");
    if (typeof value === "string") b.textContent = value;
    else {
      const s = document.createElement("span");
      setIv(s, value.v, value.d ?? 1);
      b.replaceChildren(value.pre ?? "", s, ` ${value.unit}`);
    }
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
    root.setAttribute("data-status", String(answer.status));
    refusal.hidden = !refused;
    for (const el of okRows) el.hidden = refused;
    receiptStatus.classList.toggle("refused", refused);
    receiptStatus.classList.toggle("computed", !refused);
    receiptStatus.textContent = refused ? "Refused" : computedLabel;
    const isoName = state.iso === "mdi" ? "Polymeric MDI" : "TDI 80/20";
    if (refused) {
      const j = answer.json as { code?: string; next_actions?: string[] };
      $(refusal, "[data-code]").textContent = j.code ?? "refused";
      $(refusal, "[data-why]").textContent = j.next_actions?.[0] ?? "";
      clearResult();
      pin("water", state.dry ? "not stated" : `${g(state.water)} g`, state.dry ? "refused" : "input");
      pin("iso", "—", "refused", `${isoName} to weigh`);
      for (const id of ["co2", "urea", "urethane"]) pin(id, "—", "refused");
      gl?.set({ rise: 0, iso: state.iso, refused: true });
      view?.poke();
      return;
    }
    const v = foamView(answer.json, state.index);
    setIv(n("iso"), v.exact.iso);
    n("water").textContent = `${Math.round(v.share * 100)}%`;
    n("polyol").textContent = `${Math.round((1 - v.share) * 100)}%`;
    bar("water").style.flexGrow = v.share.toFixed(4);
    bar("polyol").style.flexGrow = (1 - v.share).toFixed(4);
    receipts.forEach((el, i) => {
      el.classList.remove("off");
      const r = v.receipts[i];
      if (r) setIv($(el, "[data-v]"), r.x, receiptDigits(i));
    });
    // Below index 100 the isocyanate runs short and which hydrogens it reaches is not computed, so these are bounds.
    const most = state.index < 100 ? "≤ " : "";
    pin("water", `${g(state.water)} g`, "input");
    pin("iso", { v: v.exact.iso, unit: "g" }, "computed", `${isoName} to weigh`);
    pin("co2", { pre: most, v: v.exact.half, d: 3, unit: "mol" }, "computed");
    pin("urea", { pre: most, v: v.exact.half, d: 3, unit: "mol" }, "computed");
    pin("urethane", { pre: most, v: v.exact.oh, d: 3, unit: "eq" }, "computed");
    gl?.set({ rise: Math.min(1, v.co2 / MAX_CO2), iso: state.iso, refused: false });
    view?.poke();
  }
  recompute = compute;
  // The calculator is usable even while the scene's shaders are compiling.
  compute();
  if (!gl) return;
  const scene = gl;
  scene.onDrag(() => view?.poke());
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
  await pause();
  await compiled;
  /** Until the first frame the canvas is empty; that frame fades in rather than cutting in whole. */
  let first = true;
  const drawing = loop(stage, (dt) => {
    scene.frame(dt, at, !reduced);
    if (first) {
      first = false;
      if (!reduced) canvas.animate({ opacity: [0, 1] }, { duration: 600, easing: "ease-out" });
    }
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
  if (syncSliders()) compute();
  else drawing.poke();
  stage.dataset.live = "";
}
