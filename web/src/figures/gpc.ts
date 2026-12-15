/**
 * Moments from a GPC trace: the page shapes a synthetic trace, and FrankenChemistry's polymer crate (fchem-polymer),
 * compiled to WebAssembly, computes Mn, Mw and Đ as exact fractions on the basis the trace states. The same trace is
 * read on the other basis too, to show how far apart the two answers are.
 */
import { engine } from "./engine";
import { $, clamp, fit, loop, range, seg } from "./lib";
import { GPC, gpcAnswers, gpcHtml, gpcTrace, frac } from "./shared";

const fmt = (v: number) => Math.round(v).toLocaleString("en-US");

export default async function gpc(root: HTMLElement) {
  const e = await engine();
  const out = $(root, "[data-out]");
  const canvas = $<HTMLCanvasElement>(root, ".gpc-plot canvas");
  const ctx = canvas.getContext("2d")!;
  const sans = getComputedStyle(document.body).fontFamily;
  const mono = getComputedStyle(document.documentElement).getPropertyValue("--mono") || "ui-monospace, monospace";
  const state = { peak: GPC.peak, breadth: GPC.breadth, shoulder: GPC.shoulder, basis: "number" as "number" | "weight", calibration: GPC.calibrations[0]![0] };
  let trace = gpcTrace(state);
  let answers = gpcAnswers(e, trace, state.calibration);

  function compute() {
    trace = gpcTrace(state);
    const t0 = performance.now();
    answers = gpcAnswers(e, trace, state.calibration);
    const micros = Math.round(((performance.now() - t0) * 1000) / 2);
    out.innerHTML = gpcHtml(answers.number, answers.weight, state.basis, micros);
    root.toggleAttribute("data-refused", !answers.number.ok);
    view.poke();
  }

  range(root, "peak", (v) => `${fmt(10 ** v)} g/mol`, (v) => {
    state.peak = v;
    compute();
  });
  range(root, "breadth", (v) => `${v.toFixed(2)} decades`, (v) => {
    state.breadth = v;
    compute();
  });
  range(root, "shoulder", (v) => `${Math.round(v * 100)}%`, (v) => {
    state.shoulder = v;
    compute();
  });
  seg(root, "basis", (v) => {
    state.basis = v as "number" | "weight";
    compute();
  });
  seg(root, "calibration", (v) => {
    state.calibration = v;
    compute();
  });

  let W = 0;
  let H = 0;
  let ratio = 1;
  const view = loop(
    root,
    () => {
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      ctx.clearRect(0, 0, W, H);
      if (!W || !H) return;
      const pad = { l: 14, r: 14, t: 38, b: 34 };
      const x = (logM: number) => pad.l + ((logM - GPC.lo + 0.05) / (GPC.hi - GPC.lo + 0.1)) * (W - pad.l - pad.r);
      const max = Math.max(...trace.map(([, a]) => a), 1);
      const y = (a: number) => H - pad.b - (a / max) * (H - pad.t - pad.b);
      const refused = !answers.number.ok;
      const tone = state.basis === "number" ? "#bef264" : "#5cc8ff";

      // Decades along the bottom.
      ctx.font = `500 11px ${mono}`;
      ctx.textAlign = "center";
      for (let d = 3; d <= 6; d++) {
        const px = x(d);
        ctx.strokeStyle = "rgba(206,214,255,0.08)";
        ctx.beginPath();
        ctx.moveTo(px, pad.t - 6);
        ctx.lineTo(px, H - pad.b);
        ctx.stroke();
        ctx.fillStyle = "#7d84a3";
        ctx.fillText(`10${["³", "⁴", "⁵", "⁶"][d - 3]} g/mol`, px, H - 12);
      }
      ctx.strokeStyle = "rgba(206,214,255,0.22)";
      ctx.beginPath();
      ctx.moveTo(pad.l, H - pad.b + 0.5);
      ctx.lineTo(W - pad.r, H - pad.b + 0.5);
      ctx.stroke();

      // The trace as a filled area through the slices, with a tick at each slice.
      const pts = trace.map(([m, a]) => [x(Math.log10(m)), y(a)] as const);
      const grad = ctx.createLinearGradient(0, pad.t, 0, H - pad.b);
      grad.addColorStop(0, refused ? "rgba(255,143,112,0.5)" : state.basis === "number" ? "rgba(190,242,100,0.55)" : "rgba(92,200,255,0.55)");
      grad.addColorStop(1, "rgba(92,200,255,0.02)");
      ctx.beginPath();
      ctx.moveTo(pts[0]![0], H - pad.b);
      for (const [px, py] of pts) ctx.lineTo(px, py);
      ctx.lineTo(pts[pts.length - 1]![0], H - pad.b);
      ctx.closePath();
      ctx.fillStyle = grad;
      ctx.fill();
      ctx.beginPath();
      pts.forEach(([px, py], i) => (i ? ctx.lineTo(px, py) : ctx.moveTo(px, py)));
      ctx.strokeStyle = refused ? "#ff8f70" : tone;
      ctx.lineWidth = 2;
      ctx.stroke();
      ctx.fillStyle = refused ? "#ff8f70" : tone;
      for (const [px, py] of pts) {
        if (py >= H - pad.b - 0.5) continue;
        ctx.beginPath();
        ctx.arc(px, py, 2, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.globalAlpha = 1;
      if (refused) return;

      // Mn and Mw on both bases: the chosen one solid, the other faint.
      const mark = (j: Record<string, any>, k: "mn" | "mw", strong: boolean, colour: string) => {
        const v = frac(j[k].lo);
        const px = x(Math.log10(v));
        ctx.strokeStyle = colour;
        ctx.globalAlpha = strong ? 1 : 0.4;
        ctx.setLineDash(k === "mn" ? [5, 4] : []);
        ctx.lineWidth = strong ? 2 : 1.2;
        ctx.beginPath();
        ctx.moveTo(px, 26);
        ctx.lineTo(px, H - pad.b);
        ctx.stroke();
        ctx.setLineDash([]);
        if (strong) {
          ctx.font = `600 11px ${sans}`;
          ctx.textAlign = "left";
          ctx.fillStyle = colour;
          // Mn reads to the left of its line and Mw to the right, kept inside the plot, in a band above the trace.
          const text = `${k === "mn" ? "Mn" : "Mw"} ${fmt(v)}`;
          const tw = ctx.measureText(text).width;
          const at = k === "mn" ? px - 6 - tw : px + 6;
          ctx.fillText(text, clamp(at, 4, W - 4 - tw), 18);
        }
        ctx.globalAlpha = 1;
      };
      const mine = state.basis === "number" ? answers.number : answers.weight;
      const other = state.basis === "number" ? answers.weight : answers.number;
      const otherTone = "#9ba1be";
      mark(other, "mn", false, otherTone);
      mark(other, "mw", false, otherTone);
      mark(mine, "mn", true, "#ffffff");
      mark(mine, "mw", true, "#ffffff");
    },
    false,
  );
  fit(canvas, (w, h, r) => {
    W = w;
    H = h;
    ratio = r;
    view.poke();
  });
  compute();
}
