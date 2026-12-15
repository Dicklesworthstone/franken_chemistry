/**
 * The hero: a polyurethane foam reaction drawn as a constellation. Reactants sit on the left, what they make on the
 * right, and equivalents flow across the stem between them at the rates FrankenChemistry's pu calculator computes.
 * A request it refuses breaks against the stem and makes nothing.
 */
import { engine } from "./engine";
import { $, $$, clamp, fit, loop, mix, range, reduced, rng, seg, toggle, type Loop } from "./lib";
import { FOAM, foamArgs, foamView, receiptValue, span, type FoamView } from "./shared";

const g = (v: number, d = 1) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });

interface Node {
  id: string;
  name: string;
  side: -1 | 1;
  colour: string;
  x: number;
  y: number;
  r: number;
  target: number;
  value: string;
  sub: string;
  pulse: number;
  off: number;
}
interface Flow {
  from: Node;
  to: Node;
  t: number;
  speed: number;
  bend: number;
}

export default async function hero(root: HTMLElement) {
  const e = await engine();
  const canvas = $<HTMLCanvasElement>(root, ".reactor canvas");
  const ctx = canvas.getContext("2d")!;
  const refusal = $(root, "[data-refusal]");
  const okRows = [$(root, "[data-ok]"), $(root, ".tallybar"), $(root, ".tallykeys")];
  const n = (k: string) => $(root, `[data-n="${k}"]`);
  const bar = (k: string) => $(root, `[data-bar="${k}"]`);
  const receipts = $$(root, ".receipts [data-r]");
  const sans = getComputedStyle(document.body).fontFamily;
  const mono = getComputedStyle(document.documentElement).getPropertyValue("--mono") || "ui-monospace, monospace";

  const state = { water: FOAM.water, index: FOAM.index, iso: "tdi", dry: false };
  const node = (id: string, name: string, side: -1 | 1, colour: string): Node => ({
    id,
    name,
    side,
    colour,
    x: 0,
    y: 0,
    r: 6,
    target: 6,
    value: "",
    sub: "",
    pulse: 0,
    off: 0,
  });
  const polyol = node("polyol", "Polyol (triol)", -1, "#c4a7ff");
  const water = node("water", "Water", -1, "#5cc8ff");
  const iso = node("iso", "TDI 80/20", -1, "#fbbf24");
  const urethane = node("urethane", "Urethane links", 1, "#6ee7b7");
  const urea = node("urea", "Urea links", 1, "#a8e1ff");
  const co2 = node("co2", "CO₂ gas", 1, "#e8ecff");
  const spare = node("spare", "Spare NCO", 1, "#ff8f70");
  const left = [polyol, water, iso];
  const right = [urethane, urea, co2, spare];
  const nodes = [...left, ...right];
  let flows: Flow[] = [];
  let refused = false;
  let refusedAt = 0;
  let refusedCode = "";
  const random = rng(11);

  /** Radius for an amount in equivalents or moles. */
  const size = (v: number) => clamp(5 + Math.sqrt(Math.max(0, v)) * 36, 5, 34) * (W < 520 ? 0.72 : 1);

  function routes(v: FoamView | null) {
    // Refused: the reactants still try, and break at the stem. Water left out of the call sends nothing.
    if (!v)
      return [
        [polyol, urethane, 0.6],
        [iso, urethane, 0.6],
        [water, urea, 0.4],
        [iso, urea, 0.4],
      ].filter(([from]) => !(state.dry && from === water)) as [Node, Node, number][];
    const oh = (v.oh[0] + v.oh[1]) / 2;
    const list: [Node, Node, number][] = [
      [polyol, urethane, oh],
      [iso, urethane, oh],
      [water, urea, v.water / 2],
      [water, co2, v.water / 2],
      [iso, urea, v.water],
    ];
    if (state.index > 100) list.push([iso, spare, v.spare]);
    if (state.index < 100) list.push([polyol, spare, v.spare * 0.6], [water, spare, v.spare * 0.4]);
    return list;
  }
  /** Keeps a stream of particles on each route, as many as its share of the reaction. */
  function reflow(v: FoamView | null) {
    const want = routes(v);
    const next: Flow[] = [];
    for (const [from, to, w] of want) {
      const count = Math.round(clamp(Math.sqrt(w) * 46, w > 0.0005 ? 3 : 0, 36));
      const have = flows.filter((f) => f.from === from && f.to === to);
      for (let i = 0; i < count; i++)
        next.push(have[i] ?? { from, to, t: reduced ? i / count : -random() * 1.2, speed: 0.22 + random() * 0.12, bend: random() - 0.5 });
    }
    flows = next;
  }

  function compute() {
    const answer = e.pu(foamArgs(state.dry ? null : state.water, state.index, state.iso));
    const wasRefused = refused;
    refused = answer.status !== 0;
    root.toggleAttribute("data-refused", refused);
    refusal.hidden = !refused;
    for (const el of okRows) el.hidden = refused;
    iso.name = state.iso === "mdi" ? "Polymeric MDI" : "TDI 80/20";
    spare.name = state.index < 100 ? "Unreacted H" : "Spare NCO";
    if (refused) {
      const j = answer.json as { code?: string; next_actions?: string[] };
      refusedCode = j.code ?? "";
      $(refusal, "[data-code]").textContent = refusedCode || "refused";
      $(refusal, "[data-why]").textContent = j.next_actions?.[0] ?? "";
      if (!wasRefused) refusedAt = performance.now();
      for (const el of receipts) el.classList.add("off");
      // The toggle leaves the water amount out of the call: that is what was refused.
      if (state.dry) {
        water.value = "not stated";
        water.sub = "no amount given";
        water.target = size(0.02);
      }
      // The dose is an output, so a refusal has none to show; polyol and water are inputs and keep theirs.
      iso.value = "—";
      iso.sub = "no dose computed";
      for (const p of right) {
        p.value = "—";
        p.sub = "nothing computed";
        p.target = size(0.004);
      }
      reflow(null);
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
    const set = (p: Node, amount: number, value: string, sub: string) => {
      const t = size(amount);
      if (Math.abs(t - p.target) > 0.5 || p.value !== value) p.pulse = 1;
      p.target = t;
      p.value = value;
      p.sub = sub;
    };
    set(polyol, (v.oh[0] + v.oh[1]) / 2, "100 g", `${span(v.oh, 3)} eq OH`);
    set(water, v.water, `${g(state.water)} g`, `${span(v.water, 3)} eq`);
    set(iso, (v.nco[0] + v.nco[1]) / 2, `${span(v.iso)} g`, `${span(v.nco, 3)} eq NCO`);
    // Below index 100 the isocyanate runs short and which hydrogens it reaches is not computed, so these are bounds.
    const most = state.index < 100 ? "≤ " : "";
    set(urethane, (v.oh[0] + v.oh[1]) / 2, `${most}${span(v.oh, 3)} eq`, "from polyol OH");
    set(urea, v.urea, `${most}${span(v.urea, 3)} mol`, "from water");
    set(co2, v.co2, `${most}${span(v.co2, 3)} mol`, "blows the foam");
    set(spare, v.spare, state.index === 100 ? "0 eq" : `${span(v.spare, 3)} eq`, `index ${state.index}`);
    reflow(v);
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
  let ratio = 1;
  let stem = { x: 0, top: 0, bottom: 0, mid: 0 };
  function layout() {
    const phone = W < 520;
    const room = phone ? 112 : 178;
    const cx = W / 2;
    const top = phone ? 44 : 56;
    const bottom = H - (phone ? 18 : 26);
    const rx = Math.max(60, Math.min(cx - room, 240));
    const ry = (bottom - top) / 2 - (phone ? 18 : 30);
    const cy = (top + bottom) / 2 + 6;
    const place = (list: Node[], spread: number) =>
      list.forEach((p, i) => {
        const a = ((i + 0.5) / list.length - 0.5) * spread;
        p.x = cx + p.side * rx * Math.cos(a);
        p.y = cy + ry * Math.sin(a) * 1.08;
      });
    place(left, Math.PI * 0.62);
    place(right, Math.PI * 0.74);
    stem = { x: cx, top: top - 14, bottom, mid: cy };
  }
  fit(canvas, (w, h, r) => {
    W = w;
    H = h;
    ratio = r;
    layout();
    compute();
    for (const p of nodes) p.r = p.target;
    view?.poke();
  });

  const point = (f: Flow, t: number) => {
    const mx = stem.x + f.bend * 24;
    const my = (f.from.y + f.to.y) / 2 + f.bend * 70;
    const u = 1 - t;
    return [u * u * f.from.x + 2 * u * t * mx + t * t * f.to.x, u * u * f.from.y + 2 * u * t * my + t * t * f.to.y] as const;
  };

  view = loop(root, (dt, now) => {
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    ctx.clearRect(0, 0, W, H);
    if (!W || !H) return;
    const k = reduced ? 1 : 1 - Math.exp(-dt * 5);
    for (const p of nodes) {
      p.r = mix(p.r, p.target, k);
      p.pulse = reduced ? 0 : Math.max(0, p.pulse - dt * 1.6);
      p.off = mix(p.off, refused && (p.side === 1 || p === iso || (p === water && state.dry)) ? 1 : 0, k);
    }

    // A faint grid, like graph paper under the glass.
    ctx.fillStyle = "rgba(206,214,255,0.07)";
    for (let x = 12; x < W; x += 24) for (let y = 12; y < H; y += 24) ctx.fillRect(x, y, 1, 1);

    // The stem: reactants left, products right.
    const bar = ctx.createLinearGradient(stem.x - 260, 0, stem.x + 260, 0);
    bar.addColorStop(0, "rgba(196,167,255,0)");
    bar.addColorStop(0.5, "rgba(255,255,255,0.26)");
    bar.addColorStop(1, "rgba(110,231,183,0)");
    ctx.strokeStyle = bar;
    ctx.lineWidth = 1.2;
    ctx.beginPath();
    ctx.moveTo(stem.x - Math.min(W * 0.46, 300), stem.top);
    ctx.lineTo(stem.x + Math.min(W * 0.46, 300), stem.top);
    ctx.stroke();
    const down = ctx.createLinearGradient(0, stem.top, 0, stem.bottom);
    down.addColorStop(0, refused ? "rgba(255,143,112,0.6)" : "rgba(255,255,255,0.3)");
    down.addColorStop(1, "rgba(255,255,255,0)");
    ctx.strokeStyle = down;
    ctx.beginPath();
    ctx.moveTo(stem.x, stem.top);
    ctx.lineTo(stem.x, stem.bottom);
    ctx.stroke();
    ctx.font = `600 10.5px ${mono}`;
    ctx.textAlign = "center";
    ctx.fillStyle = "rgba(196,167,255,0.8)";
    ctx.fillText("REACTANTS", stem.x - 78, stem.top - 11);
    ctx.fillStyle = "rgba(110,231,183,0.85)";
    ctx.fillText("PRODUCTS", stem.x + 78, stem.top - 11);

    // The flows, added together so they glow where they cross.
    ctx.globalCompositeOperation = "lighter";
    for (const f of flows) {
      if (!reduced) f.t += dt * f.speed;
      if (f.t >= 1) f.t -= 1 + random() * 0.15;
      if (f.t < 0) continue;
      const stop = refused ? Math.min(f.t, 0.5) : f.t;
      const [x, y] = point(f, stop);
      if (refused && f.t > 0.5) {
        // Broken against the stem: a spark, then nothing.
        const s = (f.t - 0.5) * 4;
        if (s < 1) {
          ctx.fillStyle = `rgba(255,143,112,${(0.8 * (1 - s)).toFixed(3)})`;
          ctx.beginPath();
          ctx.arc(x + (f.bend - 0.2) * 30 * s, y + f.bend * 34 * s, 1.6 + s * 2, 0, Math.PI * 2);
          ctx.fill();
        }
        continue;
      }
      const c = refused ? "#ff8f70" : f.t < 0.5 ? f.from.colour : f.to.colour;
      ctx.globalAlpha = 0.16;
      ctx.fillStyle = c;
      ctx.beginPath();
      ctx.arc(x, y, 5, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = 0.95;
      ctx.beginPath();
      ctx.arc(x, y, 1.7, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = "source-over";

    // The refusal, written where the reaction would have happened.
    if (refused) {
      const a = reduced ? 1 : clamp((now - refusedAt) / 400, 0, 1);
      ctx.fillStyle = `rgba(255,143,112,${(0.95 * a).toFixed(3)})`;
      ctx.font = `600 ${W < 520 ? 10 : 11.5}px ${mono}`;
      ctx.textAlign = "center";
      ctx.fillText("REFUSED", stem.x, stem.bottom - 34);
      ctx.fillText(refusedCode, stem.x, stem.bottom - 18);
    }

    // The nodes, sized by how much of each takes part.
    for (const p of nodes) {
      const dim = 1 - p.off * 0.7;
      const glow = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, p.r * 2.6);
      glow.addColorStop(0, hexA(p.colour, 0.28 * dim));
      glow.addColorStop(1, hexA(p.colour, 0));
      ctx.fillStyle = glow;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r * 2.6, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = hexA(p.colour, 0.22 * dim);
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
      ctx.lineWidth = 1.6;
      const missing = p === water && refused && state.dry;
      ctx.strokeStyle = missing ? "rgba(255,143,112,0.9)" : hexA(p.colour, 0.9 * dim);
      if (missing) ctx.setLineDash([3, 4]);
      ctx.stroke();
      ctx.setLineDash([]);
      ctx.fillStyle = hexA(p.colour, 0.75 * dim);
      ctx.beginPath();
      ctx.arc(p.x, p.y, Math.max(2, p.r * 0.42), 0, Math.PI * 2);
      ctx.fill();
      if (p.pulse > 0) {
        ctx.strokeStyle = hexA(p.colour, 0.5 * p.pulse);
        ctx.beginPath();
        ctx.arc(p.x, p.y, p.r + (1 - p.pulse) * 16, 0, Math.PI * 2);
        ctx.stroke();
      }
      // Labels sit outside the arc.
      const phone = W < 520;
      const tx = p.x + p.side * (p.r + (phone ? 8 : 12));
      ctx.textAlign = p.side < 0 ? "right" : "left";
      ctx.fillStyle = `rgba(255,255,255,${(0.95 * dim + 0.05).toFixed(3)})`;
      ctx.font = `600 ${phone ? 11 : 13}px ${sans}`;
      ctx.fillText(p.name, tx, p.y - (phone ? 6 : 8));
      ctx.fillStyle = missing ? "#ffb59f" : hexA(p.colour, 0.95 * dim + 0.05);
      ctx.font = `500 ${phone ? 10.5 : 12}px ${mono}`;
      ctx.fillText(p.value, tx, p.y + (phone ? 7 : 8));
      if (!phone) {
        ctx.fillStyle = "rgba(170,176,204,0.75)";
        ctx.font = `400 10.5px ${mono}`;
        ctx.fillText(p.sub, tx, p.y + 23);
      }
    }
  });

  compute();
  root.dataset.live = "";
  view.poke();
}

/** #rrggbb with an alpha. */
function hexA(hex: string, a: number) {
  const v = parseInt(hex.slice(1), 16);
  return `rgba(${v >> 16},${(v >> 8) & 255},${v & 255},${clamp(a, 0, 1).toFixed(3)})`;
}
