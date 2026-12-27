/** A reversible coating, heated once and left to recover. The slider steps through the archived run's own samples. */
import { $, reduced } from "./lib";
import { bondScene, type Stage } from "../scenes/bonds";
import { percent, verdict, when, type Coat } from "../scenes/coat-view";
import { start, track, type Live } from "../scenes/stage";

/** Seconds each sample is shown while playing, and how long the hot plate stays down in the picture. */
const DWELL = 3;
const HOT = 1.5;

export default async function stageBonds(root: HTMLElement) {
  const rows = JSON.parse(root.dataset.coat!) as Coat[];
  const out = $(root, ".stage-out");
  const [word, why, kept, skin, stamp, head] = [".word", ".why", "[data-kept]", "[data-skin]", "[data-when]", ".scrub .head"].map((s) => $(root, s));
  let live: Live<ReturnType<typeof bondScene>>;
  let i = 0;
  let clock = 0;
  let hot = 0;

  const show = () => {
    const c = rows[i]!;
    const v = verdict(c);
    word!.textContent = v.word;
    why!.textContent = v.why;
    out.dataset.tone = v.tone;
    kept!.textContent = percent(c.kept);
    skin!.textContent = c.skin ? "Yes" : "No";
    stamp!.textContent = when(c.at);
    head!.style.left = `${(i / (rows.length - 1)) * 100}%`;
    bar.set(i, when(c.at));
  };
  const picture = (): Stage => {
    const c = rows[i]!;
    // The record has no count of new strands over time. They are drawn growing in as the film recovers.
    return hot > 0
      ? { kept: c.kept, fresh: 0, heat: 1, skin: false }
      : { kept: c.kept, fresh: i ? 0.08 + 0.035 * i : 0, heat: 0, skin: c.skin };
  };
  const go = (next: number) => {
    if (!i && next && !reduced) hot = HOT;
    if (!next) hot = 0;
    i = next;
    clock = 0;
    show();
    live?.scene.set(picture());
    live?.view.poke();
  };
  const bar = track(root, (v) => {
    root.setAttribute("data-used", "");
    if (v !== i) go(v);
    else live?.view.poke();
  });
  bar.restore();
  show();

  live = await start(root, bondScene, (scene, dt) => {
    if (hot > 0) {
      hot -= dt;
      if (hot <= 0) scene.set(picture());
    }
    if (bar.playing) {
      clock += dt;
      if (clock > (i ? DWELL : DWELL * 0.8)) go((i + 1) % rows.length);
    }
    return scene.draw(dt, !reduced) || bar.playing;
  });
  live?.scene.set(picture());
}
