/** The home page's behaviour: figures that load as they come near, endless pulses that sleep off screen, and the
 *  chapter marker. */

type Figure = { default: (root: HTMLElement) => void | Promise<void> };
const figures: Record<string, () => Promise<Figure>> = {
  hero: () => import("../figures/hero"),
  losses: () => import("../figures/losses"),
  molecules: () => import("../figures/molecules"),
  balance: () => import("../figures/balance"),
  gpc: () => import("../figures/gpc"),
  history: () => import("../figures/history"),
  admit: () => import("../figures/admit"),
  weigh: () => import("../figures/weigh"),
  compiler: () => import("../figures/compiler"),
  passport: () => import("../figures/passport"),
  replay: () => import("../figures/replay"),
  nulls: () => import("../figures/nulls"),
  agent: () => import("../figures/agent"),
  "stage-foam": () => import("../figures/stage-foam"),
  "stage-boxes": () => import("../figures/stage-boxes"),
  "stage-bonds": () => import("../figures/stage-bonds"),
};

async function mount(el: HTMLElement) {
  const load = figures[el.dataset.fig!];
  if (!load) return;
  try {
    await (await load()).default(el);
    el.dataset.ready = "";
  } catch (error) {
    console.error(`Figure ${el.dataset.fig} did not start`, error);
    const note = document.createElement("p");
    note.className = "noscript";
    note.textContent = "This didn’t load. Reloading the page usually brings it back.";
    el.append(note);
  }
}

const near = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      near.unobserve(e.target);
      void mount(e.target as HTMLElement);
    }
  },
  { rootMargin: "900px 0px" },
);
for (const el of document.querySelectorAll<HTMLElement>("[data-fig]")) near.observe(el);

// The Live badges' pulse and the terminal cursor's blink repeat forever, and even off screen they restyled the page
// every frame; their blocks sleep (no animation, static/fig/10-chem.css) while out of view.
const sleep = new IntersectionObserver((entries) => {
  for (const e of entries) e.target.classList.toggle("asleep", !e.isIntersecting);
});
for (const el of document.querySelectorAll("#glance, #fig-agent")) sleep.observe(el);

// Marks the chapter being read, in the header and in the dock: the one crossing a line 42% of the way down the window.
// Measuring the chapters from script forced the page's layout inside this script while it loaded, and a style pass on
// scroll frames; an observer whose root is shrunk to that line hears from each chapter as it starts or stops touching
// it, after the browser's own layout.
const spies = [...document.querySelectorAll<HTMLElement>("[data-spy]")];
const chapters = [...document.querySelectorAll<HTMLElement>("[data-chapter]")];
const touching = new Set<Element>();
let current = "";
const line = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (e.isIntersecting) touching.add(e.target);
      else touching.delete(e.target);
    }
    // Where one chapter ends exactly on the line and the next begins there, both touch it; the next is being read.
    let hit: HTMLElement | undefined;
    for (const c of chapters) if (touching.has(c)) hit = c;
    const id = hit?.dataset.chapter ?? "";
    if (id === current) return;
    current = id;
    for (const a of spies) {
      if (a.dataset.spy === id) a.setAttribute("aria-current", "true");
      else a.removeAttribute("aria-current");
    }
  },
  { rootMargin: "-42% 0px -58% 0px" },
);
for (const c of chapters) line.observe(c);
