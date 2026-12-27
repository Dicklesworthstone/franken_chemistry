/** Cooling foam, touched three times. The browser reruns the study's heat calculation for the rest and freezing times set
 *  here; scenes/contact-model.test.ts holds that calculation to the archived run. */
import { $, mix, range, reduced } from "./lib";
import { contacts, FOAMS, PROTOCOL, type Moment } from "../scenes/contact-model";
import { foamScene } from "../scenes/foam";
import { bars, chart, clock, minutes, outcome, START } from "../scenes/foam-view";
import { start, track, type Live, type Scene } from "../scenes/stage";

type Pair = Record<"wax" | "plain", Moment>;
const EVERY = 10;
/** Seconds one run of the timeline takes to play, and how long it holds at the end. */
const PLAY = 26;
const HOLD = 1.6;

export default async function stageFoam(root: HTMLElement) {
  const set = { ...START };
  // Keep the time scale with the solution on screen until the next
  // animation frame commits both sliders and their new solution together.
  const solve = () => {
    const o = { ...set, every: EVERY };
    return {
      duration: 3 * (PROTOCOL.contact + o.rest),
      wax: contacts(FOAMS.wax, o),
      plain: contacts(FOAMS.plain, o),
    };
  };
  let live: Live<Scene>;
  let run = solve();
  const total = () => run.duration;
  let time = 0;
  let held = 0;

  const between = (list: Moment[], t: number): Moment => {
    let lo = 0;
    let hi = list.length - 1;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (list[mid]!.time <= t) lo = mid;
      else hi = mid;
    }
    const [a, b] = [list[lo]!, list[hi]!];
    const k = b.time > a.time ? Math.min(1, Math.max(0, (t - a.time) / (b.time - a.time))) : 0;
    // The probe lifts and lands at once; everything else moves smoothly between two recorded moments.
    if (a.touching !== b.touching) return k < 0.5 ? a : b;
    const lerp = (p: number[], q: number[]) => p.map((v, i) => mix(v, q[i]!, k));
    return { ...a, time: t, heat: mix(a.heat, b.heat, k), probe: mix(a.probe, b.probe, k), foam: lerp(a.foam, b.foam), molten: lerp(a.molten, b.molten) };
  };
  /** Heat flowing now, as a share of a brisk flow. It only sets how lively the sparks are. */
  const flow = (list: Moment[], t: number) => (between(list, t + 5).heat - between(list, Math.max(0, t - 5)).heat) / 10 / 130;

  const words = $(root, ".word");
  const why = $(root, ".why");
  const out = $(root, ".stage-out");
  const list = $(root, ".touches");
  const svg = $(root, ".scrub svg");
  const now = $(root, "[data-clock]");
  const phase = $(root, "[data-phase]");
  const head = $(root, ".scrub .head");

  const place = () => {
    const m = between(run.wax.moments, time);
    head.style.left = `${(time / total()) * 100}%`;
    now.textContent = clock(time);
    phase.textContent = m.touching ? `Touch ${m.use + 1}` : `Rest ${m.use + 1}`;
    bar.set((time / total()) * 1000, `${clock(time)}, ${phase.textContent}`);
  };
  const bar = track(root, (v) => {
    root.setAttribute("data-used", "");
    time = (v / 1000) * total();
    held = 0;
    place();
    live?.view.poke();
  });
  let due = 0;
  const change = () => {
    // One solve a frame at most, however fast the slider moves.
    cancelAnimationFrame(due);
    due = requestAnimationFrame(() => {
      const share = time / total();
      run = solve();
      const lead = run.wax.uses.map((v, i) => (v - run.plain.uses[i]!) / 1000);
      const o = outcome(lead);
      words.textContent = o.word;
      why.textContent = o.why;
      out.dataset.tone = o.tone;
      list.innerHTML = bars(lead);
      svg.innerHTML = chart(run.wax.moments, total());
      time = share * total();
      place();
      live?.view.poke();
    });
  };
  const rest = range(root, "rest", minutes, (v) => {
    set.rest = v;
    change();
  });
  const freeze = range(root, "freeze", minutes, (v) => {
    set.freeze = v;
    change();
  });
  bar.restore();
  place();
  const syncFromDom = () => {
    const restSeconds = $<HTMLInputElement>(root, '[data-range="rest"] input').valueAsNumber;
    const freezeSeconds = $<HTMLInputElement>(root, '[data-range="freeze"] input').valueAsNumber;
    if (restSeconds === set.rest && freezeSeconds === set.freeze) return;
    rest.set(restSeconds);
    freeze.set(freezeSeconds);
    Object.assign(set, { rest: restSeconds, freeze: freezeSeconds });
    change();
  };
  syncFromDom();
  window.addEventListener("pageshow", syncFromDom);

  live = await start(root, foamScene, (scene, dt): boolean => {
    if (bar.playing) {
      if (time >= total() - 0.01) {
        held += dt;
        if (held > HOLD) {
          time = 0;
          held = 0;
        }
      } else time = Math.min(total(), time + (dt * total()) / PLAY);
      place();
    }
    const pair: Pair = { wax: between(run.wax.moments, time), plain: between(run.plain.moments, time) };
    return scene.draw(dt, pair, { wax: flow(run.wax.moments, time), plain: flow(run.plain.moments, time) }, !reduced) || bar.playing;
  });
}
