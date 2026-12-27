/**
 * Batch weighing: the recipe example's weighed mode (fchem-formulation), compiled to WebAssembly. The page edits the
 * water reading in the repository's synthetic weighing record; the Rust decides whether one balance calibration, inside
 * the balance's stated scale and offset, turns every reading into its programmed mass at once.
 *
 * The plot draws each reading as the band of calibrations (scale s, offset o) that would explain it,
 * s × reading + o = programmed mass, from the numbers the Rust echoes back. The verdict and the witness are the Rust's.
 */
import { loadEngineWithRetry, renderLoadError } from "./engine";
import { $, fit, range } from "./lib";
import { WEIGH, WEIGH_SLOTS, frac, waterText, weighOutcome, weighText, weighView } from "./shared";

type Json = Record<string, any>;

export default async function weigh(root: HTMLElement) {
  const out = $(root, "[data-out]");
  const line = root.querySelector<HTMLElement>("[data-water-line]");
  const marker = root.querySelector<HTMLElement>(".wg-map b");
  const input = $<HTMLInputElement>(root, '[data-range="water"] input');
  const syncReading = (mg: number) => {
    if (line) line.textContent = waterText(mg);
    if (marker) marker.style.left = `${(((mg - WEIGH.min) / (WEIGH.max - WEIGH.min)) * 100).toFixed(2)}%`;
  };
  let compute: ((mg: number) => void) | undefined;
  const markLoading = (mg: number, force = false) => {
    syncReading(mg);
    if (force || mg !== WEIGH.record) {
      out.textContent = "Loading the batch weighing calculator…";
      root.dataset.outcome = "loading";
    }
  };
  const readingChanged = (mg: number) => {
    if (compute) compute(mg);
    else if (input.disabled) syncReading(mg); // Keep a failure's retry button in place.
    else markLoading(mg);
  };
  const slider = range(root, "water", (v) => `${waterText(v)} g`, readingChanged);
  window.addEventListener("pageshow", () => {
    const mg = input.valueAsNumber;
    if (mg === slider.value) return;
    slider.set(mg);
    readingChanged(mg);
  });

  const { engine: e, restoreFocus } = await loadEngineWithRetry({
    onLoading(retrying) {
      input.disabled = retrying;
      out.setAttribute("aria-busy", "true");
      if (retrying) slider.set(Number(input.value));
      markLoading(slider.value, retrying);
    },
    onError() {
      input.disabled = true;
      slider.set(Number(input.value));
      syncReading(slider.value);
      out.removeAttribute("aria-busy");
      root.dataset.outcome = "refused";
      return renderLoadError(out, "The batch weighing calculator could not load. Check your connection and try again.");
    },
  });
  out.removeAttribute("aria-busy");

  const src = JSON.parse($(root, "script[data-src]").textContent!) as { recipe: string; record: string; requireCertificate: boolean };
  const canvas = $<HTMLCanvasElement>(root, ".wg-plot canvas");
  const ctx = canvas.getContext("2d")!;
  const mono = getComputedStyle(document.documentElement).getPropertyValue("--mono") || "ui-monospace, monospace";
  let j: Json = {};
  let cited: string[] = [];

  function run(mg: number) {
    syncReading(mg);
    try {
      const a = e.weighed(weighText(src.recipe, src.record, mg));
      if ((a.status === 0) !== (a.json.ok === true)) throw Error("Inconsistent weighing status");
      const view = weighView(a.json, mg, e.lastMicros, src.requireCertificate);
      j = a.json;
      cited = view.cited;
      out.innerHTML = view.html;
      root.dataset.outcome = weighOutcome(j);
    } catch (error) {
      // A previous witness belongs to a different reading. Clear both the text and the plot.
      j = {};
      cited = [];
      out.textContent = "This reading could not be checked. Reload the page to try again.";
      root.dataset.outcome = "refused";
      console.error("Weighing evidence unavailable", error);
    }
    draw();
  }
  compute = run;

  let W = 0;
  let H = 0;
  let ratio = 1;
  type View = { s0: number; s1: number; o0: number; o1: number };
  type Box = { l: number; t: number; w: number; h: number };
  /** Draws the reading bands, the spec box and the witness for one view of the calibration plane into one box. */
  function plane(v: View, box: Box, spec: View, zoom: boolean) {
    const x = (s: number) => box.l + ((s - v.s0) / (v.s1 - v.s0)) * box.w;
    const y = (o: number) => box.t + ((v.o1 - o) / (v.o1 - v.o0)) * box.h;
    ctx.save();
    ctx.beginPath();
    ctx.rect(box.l, box.t, box.w, box.h);
    if (zoom) {
      ctx.fillStyle = "#0b0d1a";
      ctx.fill();
    }
    ctx.clip();
    // Each reading [a, b] of a slot programmed at p: the calibrations with s·r + o = p for some r in [a, b].
    // Draw the conflicting bands last so the other four cannot cover their edges.
    const priority = (id: string) => Number(cited.includes(id));
    for (const [id, , tone] of [...WEIGH_SLOTS].sort(([a], [b]) => priority(a) - priority(b))) {
      const slot = (j.slots as Json[]).find((q) => q.slot === id);
      if (!slot) continue;
      const p = frac(slot.programmed_g);
      const a = frac(slot.indicated.lo);
      const b = frac(slot.indicated.hi);
      const pass = (j.command_match.projections as Json[]).find((q) => q.slot === id)?.contains_programmed;
      const focus = cited.includes(id);
      const muted = cited.length > 0 && !focus;
      ctx.globalAlpha = muted ? 0.22 : 1;
      ctx.beginPath();
      ctx.moveTo(x(v.s0), y(p - v.s0 * a));
      ctx.lineTo(x(v.s1), y(p - v.s1 * a));
      if (a === b) {
        ctx.strokeStyle = tone;
        ctx.lineWidth = focus ? 3 : id === "water" ? 2.5 : 2;
        if (!pass) ctx.setLineDash([5, 4]);
        ctx.stroke();
        ctx.setLineDash([]);
      } else {
        ctx.lineTo(x(v.s1), y(p - v.s1 * b));
        ctx.lineTo(x(v.s0), y(p - v.s0 * b));
        ctx.closePath();
        ctx.fillStyle = tone;
        ctx.globalAlpha = focus ? 0.28 : muted ? 0.035 : zoom ? 0.1 : 0.13;
        ctx.fill();
        ctx.globalAlpha = focus ? 1 : muted ? 0.18 : 0.55;
        ctx.strokeStyle = tone;
        ctx.lineWidth = focus ? 2 : 1;
        ctx.stroke();
      }
    }
    ctx.globalAlpha = 1;
    // The balance's spec box.
    ctx.setLineDash([4, 4]);
    ctx.strokeStyle = "rgba(240,243,255,0.5)";
    ctx.lineWidth = 1.2;
    ctx.strokeRect(x(spec.s0), y(spec.o1), x(spec.s1) - x(spec.s0), y(spec.o0) - y(spec.o1));
    ctx.setLineDash([]);
    // The Rust's witness, when there is one.
    const w = j.command_match.witness;
    if (w) {
      const px = x(frac(w.scale));
      const py = y(frac(w.offset_g));
      const glow = ctx.createRadialGradient(px, py, 0, px, py, 22);
      glow.addColorStop(0, "rgba(110,231,183,0.55)");
      glow.addColorStop(1, "rgba(110,231,183,0)");
      ctx.fillStyle = glow;
      ctx.fillRect(px - 22, py - 22, 44, 44);
      ctx.beginPath();
      ctx.arc(px, py, zoom ? 4 : 5, 0, Math.PI * 2);
      ctx.fillStyle = "#6ee7b7";
      ctx.fill();
      ctx.strokeStyle = "#0b0d1a";
      ctx.lineWidth = 2;
      ctx.stroke();
    }
    ctx.restore();
    return { x, y };
  }

  function draw() {
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    ctx.clearRect(0, 0, W, H);
    if (!W || !H || !j.ok) return;
    const cal = j.calibration;
    const spec = { s0: frac(cal.scale.lo), s1: frac(cal.scale.hi), o0: frac(cal.offset.lo), o1: frac(cal.offset.hi) };
    // The view: the balance's spec box with half its size again on every side.
    const ds = spec.s1 - spec.s0;
    const dO = spec.o1 - spec.o0;
    const v = { s0: spec.s0 - ds / 2, s1: spec.s1 + ds / 2, o0: spec.o0 - dO / 2, o1: spec.o1 + dO / 2 };
    const pad = { l: 50, r: 12, t: 12, b: 30 };
    const box = { l: pad.l, t: pad.t, w: W - pad.l - pad.r, h: H - pad.t - pad.b };
    const x = (s: number) => box.l + ((s - v.s0) / (v.s1 - v.s0)) * box.w;
    const y = (o: number) => box.t + ((v.o1 - o) / (v.o1 - v.o0)) * box.h;

    // Axes and grid at the spec limits and the identity calibration.
    ctx.font = `500 10.5px ${mono}`;
    ctx.fillStyle = "#7d84a3";
    ctx.strokeStyle = "rgba(206,214,255,0.07)";
    ctx.lineWidth = 1;
    ctx.textAlign = "center";
    for (const s of [spec.s0, 1, spec.s1]) {
      ctx.beginPath();
      ctx.moveTo(x(s), box.t);
      ctx.lineTo(x(s), box.t + box.h);
      ctx.stroke();
      ctx.fillText(`×${Number(s.toFixed(4))}`, x(s), H - 10);
    }
    ctx.textAlign = "right";
    for (const o of [spec.o0, 0, spec.o1]) {
      ctx.beginPath();
      ctx.moveTo(box.l, y(o));
      ctx.lineTo(box.l + box.w, y(o));
      ctx.stroke();
      ctx.fillText(`${o > 0 ? "+" : ""}${Number(o.toFixed(4))} g`, box.l - 6, y(o) + 3.5);
    }
    plane(v, box, spec, false);
    ctx.textAlign = "left";
    ctx.fillStyle = "rgba(240,243,255,0.7)";
    ctx.fillText("balance spec", x(spec.s0) + 6, y(spec.o1) + 14);

    // The inset spans one tenth of each axis. Follow water when its line leaves the central window.
    const zs = (v.s1 - v.s0) / 20;
    const zo = (v.o1 - v.o0) / 20;
    const cs = (spec.s0 + spec.s1) / 2;
    const water = (j.slots as Json[]).find((row) => row.slot === "water")!;
    const required = frac(water.programmed_g) - cs * frac(water.indicated.lo);
    const co = Math.max(v.o0 + zo, Math.min(v.o1 - zo, Math.abs(required) < 1.8 * zo ? required / 2 : required));
    const zv = { s0: cs - zs, s1: cs + zs, o0: co - zo, o1: co + zo };
    const zw = Math.min(box.w * 0.36, 190);
    const zh = Math.min(box.h * 0.42, 120);
    const zb = { l: box.l + box.w - zw - 8, t: box.t + box.h - zh - 8, w: zw, h: zh };
    // Where the inset sits in the main plot.
    ctx.strokeStyle = "rgba(240,243,255,0.35)";
    ctx.lineWidth = 1;
    ctx.strokeRect(x(zv.s0), y(zv.o1), x(zv.s1) - x(zv.s0), y(zv.o0) - y(zv.o1));
    plane(zv, zb, spec, true);
    ctx.strokeStyle = "rgba(240,243,255,0.45)";
    ctx.strokeRect(zb.l + 0.5, zb.t + 0.5, zb.w - 1, zb.h - 1);
    ctx.fillStyle = "rgba(240,243,255,0.75)";
    ctx.font = `600 9.5px ${mono}`;
    ctx.textAlign = "left";
    ctx.fillText("×10", zb.l + 6, zb.t + 13);
  }
  fit(canvas, (w, h, r) => {
    W = w;
    H = h;
    ratio = r;
    draw();
  });
  // The browser can restore a value before the engine has loaded.
  slider.set(Number(input.value));
  run(slider.value);
  input.disabled = false;
  if (restoreFocus && (!document.activeElement || document.activeElement === document.body)) {
    input.focus({ preventScroll: true });
  }
}
