/** The words and the chart beside the cooling-foam scene, written the same way by the build and by the browser. */
import { fmt } from "../figures/lib";
import type { Moment } from "./contact-model";

export const START = { rest: 300, freeze: 600 };
const TOUCH = ["first", "second", "third"];

export const signed = (v: number) => (v > 0 ? "+" : "") + fmt(v, 2);
export const minutes = (s: number) => (s < 60 ? `${s} s` : s % 60 ? `${Math.floor(s / 60)} min ${s % 60} s` : `${s / 60} min`);
export const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;

/** The outcome in words, from the wax foam's lead (kJ/m²) on each touch. */
export function outcome(lead: number[]): { word: string; tone: "yes" | "no"; why: string } {
  const lost = lead.findIndex((v) => v < 0);
  if (lost < 0)
    return { word: "Wax stays ahead", tone: "yes", why: "Enough wax froze between touches to melt again on all three." };
  return {
    word: `Behind on the ${TOUCH[lost]} touch`,
    tone: "no",
    why: "Much of the wax was still liquid when the probe came back, so it had less heat left to soak up.",
  };
}

/** Diverging bars, one for each touch, on one fixed scale so that they can be compared between settings. */
export const bars = (lead: number[]) =>
  lead
    .map((v, i) => {
      const share = Math.min(50, Math.abs(v) * 14);
      return `<li data-sign="${v < 0 ? "no" : "yes"}"><span>Touch ${i + 1}</span><i style="--w:${share.toFixed(1)}%"></i><b>${signed(v)}</b></li>`;
    })
    .join("");

/** The timeline: shaded where the probe is down, filled by how much of the wax is liquid. */
export function chart(moments: Moment[], total: number) {
  const x = (t: number) => ((t / total) * 1000).toFixed(1);
  const melted = moments.map((m) => [m.time, m.molten.reduce((a, b) => a + b, 0) / m.molten.length] as const);
  const line = melted.map(([t, v], i) => `${i ? "L" : "M"}${x(t)} ${(96 - v * 84).toFixed(1)}`).join("");
  const downs: string[] = [];
  let from = -1;
  moments.forEach((m, i) => {
    if (m.touching && from < 0) from = i ? moments[i - 1]!.time : 0;
    const last = i === moments.length - 1 || !moments[i + 1]!.touching;
    if (m.touching && last) {
      downs.push(`<rect x="${x(from)}" y="0" width="${(Number(x(m.time)) - Number(x(from))).toFixed(1)}" height="100"/>`);
      from = -1;
    }
  });
  return `<g class="downs">${downs.join("")}</g><path class="melt" d="${line}V100H0Z"/><path class="meltline" d="${line}"/>`;
}
