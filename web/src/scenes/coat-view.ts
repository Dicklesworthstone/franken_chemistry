/** The words beside the coating scene, written the same way by the build and by the browser. */
export interface Coat {
  /** Seconds after cooling, with −1 for the film before it is heated. */
  at: number;
  /** Share of the original strands still unbroken in the weakest layer of the body. */
  kept: number;
  /** Whether the skin is connected through. */
  skin: boolean;
}
export const when = (s: number) =>
  s < 0 ? "Before heating" : !s ? "Just cooled" : s < 3600 ? `${s / 60} min later` : s === 3600 ? "1 hour later" : `${s / 3600} hours later`;
export const percent = (share: number) => (share === 1 ? "100%" : `${(share * 100).toFixed(2)}%`);

export function verdict(c: Coat): { word: string; tone: "yes" | "no" | "maybe"; why: string } {
  if (c.at < 0) return { word: "One network", tone: "yes", why: "Every strand has held since the film was made." };
  if (!c.skin) return { word: "The skin has come apart", tone: "no", why: "Heat opened the bonds in the top layer. They haven’t joined up again yet." };
  return { word: "Joined up again, with new bonds", tone: "maybe", why: "The skin is connected, so a gel test would pass. In the weakest layer of the body, almost none of the original strands are left." };
}
