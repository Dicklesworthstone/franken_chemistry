import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import type { Shell } from "./layout";

export const media = process.env.MEDIA_DIR ? resolve(process.env.MEDIA_DIR) : resolve(import.meta.dir, "../media");
export const hash = (data: string | Uint8Array) => Bun.hash(data).toString(16).padStart(16, "0").slice(0, 10);

/** cpSync preserves read-only modes. Leave generated paths for their one writer.
 * Rejecting the fig directory itself skips its entire subtree.
 */
export function staticCopyFilter(dir: string, generated: Iterable<string>) {
  const skip = new Set([join(dir, "fig")]);
  for (const file of generated) skip.add(join(dir, file));
  return (from: string) => !skip.has(from);
}

/** A page's share card, drawn by `bun run stills`. A page without one yet shows the home card. */
export function share(id: string, alt: string): Shell["share"] {
  const file = (name: string) => {
    const path = `/media/share/${name}.jpg`;
    const disk = join(media, "share", `${name}.jpg`);
    return existsSync(disk) ? `${path}?v=${hash(readFileSync(disk))}` : undefined;
  };
  const home = {
    src: file("home") ?? "/media/share/home.jpg",
    wide: file("home-wide"),
    alt: "A beaker of rising foam beside the headline: Every number in the lab, with its receipts. Receipts from the Rust engine sit beside it: a balanced equation, a MoleculeId, a molar-mass range and a weighing verdict.",
  };
  if (id === "home") return home;
  const src = file(id);
  // X shows a 1200×600 card; every page has its own beside the 1200×630 one.
  return src ? { src, alt, wide: file(`${id}-wide`) } : home;
}

export const researchShare = () => share("notebook", "The lab notebook’s study verdicts and three featured studies.");
