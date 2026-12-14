/** The hero: a polyurethane foam rising in a beaker, and the isocyanate dose from FrankenChemistry's pu calculator. */
import { engine } from "./engine";
import { $, clamp, fit, loop, mix, range, reduced, rng, seg, toggle, type Loop } from "./lib";
import { FOAM, foamArgs, frac } from "./shared";

interface Quantities {
  quantities: Record<string, { lo: string; hi: string }>;
}
const g = (v: number, d = 1) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });

export default async function hero(root: HTMLElement) {
  const e = await engine();
  const canvas = $<HTMLCanvasElement>(root, ".beaker canvas");
  const ctx = canvas.getContext("2d")!;
  const out = $(root, "[data-out]");
  const refusal = $(root, "[data-refusal]");
  const okRows = [$(root, "[data-ok]"), $(root, ".tallybar"), $(root, ".tallykeys")];
  const n = (k: string) => $(root, `[data-n="${k}"]`);
  const bar = (k: string) => $(root, `[data-bar="${k}"]`);

  const state = { water: FOAM.water, index: FOAM.index, iso: "tdi", dry: false };
  /** What the drawing eases toward: foam height (0–1), bubbling rate, and whether the run was refused. */
  const target = { rise: 0.6, fizz: 1, refused: false };

  function compute() {
    const answer = e.pu(foamArgs(state.dry ? null : state.water, state.index, state.iso));
    const refused = answer.status !== 0;
    root.toggleAttribute("data-refused", refused);
    refusal.hidden = !refused;
    for (const el of okRows) el.hidden = refused;
    if (refused) {
      const j = answer.json as { code?: string; next_actions?: string[] };
      $(refusal, "[data-code]").textContent = j.code ?? "refused";
      $(refusal, "[data-why]").textContent = j.next_actions?.[0] ?? "";
      target.rise = 0.04;
      target.fizz = 0;
      target.refused = true;
      return;
    }
    const q = (answer.json as unknown as Quantities).quantities;
    const lo = frac(q.required_isocyanate_mass!.lo);
    const hi = frac(q.required_isocyanate_mass!.hi);
    const water = frac(q.water_equivalents!.lo);
    const oh = (frac(q.hydroxyl_equivalents!.lo) + frac(q.hydroxyl_equivalents!.hi)) / 2;
    const share = water / (water + oh);
    n("iso").textContent = `${g(lo)}–${g(hi)}`;
    n("water").textContent = `${Math.round(share * 100)}%`;
    n("polyol").textContent = `${Math.round((1 - share) * 100)}%`;
    bar("water").style.flexGrow = share.toFixed(4);
    bar("polyol").style.flexGrow = (1 - share).toFixed(4);
    // Carbon dioxide from water blows the foam; a low index leaves it soft and a high one cures it fast.
    target.rise = clamp(0.06 + (state.water / 5) * 0.86 * (0.75 + 0.25 * clamp((state.index - 80) / 40, 0, 1)), 0.05, 0.94);
    target.fizz = state.water / 3.5;
    target.refused = false;
    out.dataset.iso = state.iso;
  }

  seg(root, "iso", (v) => {
    state.iso = v;
    compute();
    view?.poke();
  });
  toggle(root, "dry", (on) => {
    state.dry = on;
    compute();
    view?.poke();
  });
  range(root, "water", (v) => `${g(v)} g`, (v) => {
    state.water = v;
    compute();
    view?.poke();
  });
  range(root, "index", (v) => String(v), (v) => {
    state.index = v;
    compute();
    view?.poke();
  });

  /* ---------- The drawing ---------- */
  let view: Loop | undefined;
  let W = 0;
  let H = 0;
  fit(canvas, (w, h, ratio) => {
    W = w;
    H = h;
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    view?.poke();
  });
  const random = rng(7);
  // Foam cells, in the beaker's own coordinates: x across (0–1), y up from the liquid (0–1).
  const cells = Array.from({ length: 340 }, () => ({ x: random(), y: random(), r: 0.018 + random() ** 2 * 0.05 }));
  cells.sort((a, b) => a.y - b.y);
  const bubbles = Array.from({ length: 46 }, () => ({ x: random(), y: random(), r: 0.004 + random() * 0.01, v: 0.3 + random() * 0.7 }));
  const now = { rise: reduced ? target.rise : 0.02, fizz: 0, refused: 0 };

  function beakerBox() {
    const wide = W / H > 1.15;
    const bh = Math.min(H * 0.74, wide ? W * 0.46 : W * 0.95);
    const bw = bh * 0.62;
    const cx = wide ? W * 0.74 : W * 0.5;
    const top = wide ? H * 0.16 : H * 0.12;
    return { x: cx - bw / 2, y: top, w: bw, h: bh };
  }

  view = loop(root, (dt) => {
    const k = reduced ? 1 : 1 - Math.exp(-dt * 1.6);
    now.rise = mix(now.rise, target.rise, k * 0.7);
    now.fizz = mix(now.fizz, target.fizz, k);
    now.refused = mix(now.refused, target.refused ? 1 : 0, k);
    draw(dt);
  });

  function draw(dt: number) {
    ctx.clearRect(0, 0, W, H);
    if (!W || !H) return;
    const b = beakerBox();
    const liquidTop = b.y + b.h * 0.72;
    const glowX = b.x + b.w / 2;
    // The lamp behind the glass.
    const glow = ctx.createRadialGradient(glowX, b.y + b.h * 0.55, 0, glowX, b.y + b.h * 0.55, b.h * 0.95);
    glow.addColorStop(0, now.refused > 0.5 ? "rgba(255,143,112,0.16)" : "rgba(92,200,255,0.16)");
    glow.addColorStop(1, "rgba(5,5,11,0)");
    ctx.fillStyle = glow;
    ctx.fillRect(0, 0, W, H);

    ctx.save();
    beakerPath(b);
    ctx.clip();
    // Liquid: the mixed polyol and isocyanate.
    const tdi = out.dataset.iso !== "mdi";
    const liquid = ctx.createLinearGradient(0, liquidTop, 0, b.y + b.h);
    liquid.addColorStop(0, tdi ? "rgba(214,196,150,0.85)" : "rgba(176,128,64,0.9)");
    liquid.addColorStop(1, tdi ? "rgba(120,98,60,0.9)" : "rgba(98,62,26,0.95)");
    ctx.fillStyle = liquid;
    ctx.fillRect(b.x, liquidTop, b.w, b.h);
    // Bubbles of carbon dioxide, from water meeting isocyanate.
    ctx.fillStyle = "rgba(255,255,255,0.55)";
    for (const p of bubbles) {
      if (!reduced) p.y = (p.y + dt * p.v * 0.22 * now.fizz) % 1;
      if (now.fizz < 0.02) continue;
      const by = b.y + b.h - p.y * (b.y + b.h - liquidTop);
      ctx.globalAlpha = Math.min(1, now.fizz) * (1 - p.y * 0.6);
      ctx.beginPath();
      ctx.arc(b.x + 6 + p.x * (b.w - 12), by, p.r * b.w, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.globalAlpha = 1;
    // The foam column above the liquid: cells under the current rise.
    const foamH = (liquidTop - b.y) * 1.0 * now.rise;
    if (foamH > 1) {
      const top = liquidTop - foamH;
      const body = ctx.createLinearGradient(0, top, 0, liquidTop);
      body.addColorStop(0, tdi ? "rgba(250,246,232,0.96)" : "rgba(236,206,140,0.96)");
      body.addColorStop(1, tdi ? "rgba(226,214,180,0.96)" : "rgba(196,150,84,0.96)");
      ctx.fillStyle = body;
      ctx.beginPath();
      ctx.moveTo(b.x, liquidTop);
      const crown = Math.min(foamH * 0.22, b.w * 0.12);
      ctx.lineTo(b.x, top + crown);
      ctx.quadraticCurveTo(b.x + b.w / 2, top - crown, b.x + b.w, top + crown);
      ctx.lineTo(b.x + b.w, liquidTop);
      ctx.closePath();
      ctx.fill();
      ctx.save();
      ctx.clip();
      ctx.strokeStyle = tdi ? "rgba(150,132,96,0.35)" : "rgba(110,72,30,0.4)";
      ctx.lineWidth = 1;
      for (const c of cells) {
        const y = liquidTop - c.y * foamH;
        if (y < top - crown) break;
        ctx.beginPath();
        ctx.arc(b.x + c.x * b.w, y, c.r * b.w * (0.6 + 0.4 * now.rise), 0, Math.PI * 2);
        ctx.stroke();
      }
      ctx.restore();
    }
    // A refused run: the beaker waits for an answer.
    if (now.refused > 0.02) {
      ctx.fillStyle = `rgba(255,143,112,${0.18 * now.refused})`;
      ctx.fillRect(b.x, b.y, b.w, b.h);
    }
    ctx.restore();

    // Glass, graduations and rim.
    ctx.save();
    beakerPath(b);
    ctx.strokeStyle = "rgba(206,214,255,0.55)";
    ctx.lineWidth = 2;
    ctx.stroke();
    ctx.restore();
    const sheen = ctx.createLinearGradient(b.x, 0, b.x + b.w, 0);
    sheen.addColorStop(0, "rgba(255,255,255,0.10)");
    sheen.addColorStop(0.18, "rgba(255,255,255,0.02)");
    sheen.addColorStop(0.8, "rgba(255,255,255,0)");
    sheen.addColorStop(1, "rgba(255,255,255,0.07)");
    ctx.fillStyle = sheen;
    ctx.fillRect(b.x, b.y, b.w, b.h);
    ctx.strokeStyle = "rgba(206,214,255,0.32)";
    ctx.fillStyle = "rgba(206,214,255,0.5)";
    ctx.font = `500 ${Math.max(9, b.w * 0.045)}px "JetBrains Mono", ui-monospace, monospace`;
    ctx.textAlign = "right";
    for (let i = 1; i <= 5; i++) {
      const y = b.y + b.h - (b.h * 0.9 * i) / 5;
      ctx.beginPath();
      ctx.moveTo(b.x + b.w * 0.06, y);
      ctx.lineTo(b.x + b.w * (i % 2 ? 0.16 : 0.24), y);
      ctx.stroke();
      if (i % 2 === 0) ctx.fillText(`${i * 100}`, b.x + b.w * 0.36, y + 4);
    }
  }

  function beakerPath(b: { x: number; y: number; w: number; h: number }) {
    const r = b.w * 0.07;
    ctx.beginPath();
    ctx.moveTo(b.x - b.w * 0.04, b.y);
    ctx.lineTo(b.x, b.y + b.w * 0.04);
    ctx.lineTo(b.x, b.y + b.h - r);
    ctx.quadraticCurveTo(b.x, b.y + b.h, b.x + r, b.y + b.h);
    ctx.lineTo(b.x + b.w - r, b.y + b.h);
    ctx.quadraticCurveTo(b.x + b.w, b.y + b.h, b.x + b.w, b.y + b.h - r);
    ctx.lineTo(b.x + b.w, b.y);
  }

  compute();
  root.dataset.live = "";
  view.poke();
}
