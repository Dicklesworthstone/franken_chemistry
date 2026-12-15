/** Strong words require a reviewed passage at the actual address carrying it.
 * Inspect with OUT_DIR=<preview> bun src/claim-language.ts. This command never approves new text. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import MarkdownIt from "markdown-it";

const md = new MarkdownIt({ html: true });
const vocabulary = /\b(?:verified|exact|proven|guaranteed|certified|validated|independent|novel)\b/i;
const blocks = "title,p,div,li,td,th,tr,section,aside,header,footer,h1,h2,h3,h4,h5,h6,figure,figcaption,summary,pre,br";
const normal = (s: string) => md.utils.unescapeAll(s).normalize("NFKC").replace(/[\u200b\u2060\u00ad]/g, "").replace(/\s+/g, " ").trim();

export function strongPassages(html: string) {
  const result: string[] = [];
  let text = "";
  let hidden = false;
  const record = (s: string) => {
    const passage = normal(s);
    if (vocabulary.test(passage)) result.push(passage);
  };
  const flush = () => { record(text); text = ""; };
  // Keep inline markup together. Exempt only the literal state names in code style.
  const body = html.replace(/<code>(?:Verified|Validated\(regime\))<\/code>/g, " [claim state] ");
  new HTMLRewriter()
    .on("script,style", { element(el) {
      hidden = true;
      el.onEndTag(() => { hidden = false; });
    } })
    .on(blocks, { element(el) {
      flush();
      if (el.tagName !== "br") el.onEndTag(flush);
    } })
    .on("[aria-label],[aria-description],[title],[alt],meta[content]", { element(el) {
      for (const name of ["aria-label", "aria-description", "alt", "title", "content"]) {
        const attribute = el.getAttribute(name);
        if (attribute) record(name + " · " + attribute);
      }
    } })
    .onDocument({ text(chunk) { if (!hidden) text += chunk.text; } })
    .transform(body);
  flush();
  return result;
}

/** The reader publishes the checked plan. Study cards and copied reports belong to
 * their notebook records. The other pages and README share the public claim registry.
 * Keep order and duplicates, so a quote moved to another page needs review there. */
export function languageInventory(out: string) {
  const groups: Record<string, [string, string][]> = { public: [], plan: [], notebook: [], readme: [] };
  for (const name of [...new Bun.Glob("**/*.html").scanSync({ cwd: out })].sort()) {
    const group = name.startsWith("plan/") ? "plan" : name.startsWith("notebook/") ? "notebook" : "public";
    const html = readFileSync(join(out, name), "utf8");
    for (const passage of strongPassages(html)) groups[group]!.push([name, passage]);
  }
  const readme = readFileSync(join(import.meta.dir, "../../README.md"), "utf8");
  for (const passage of strongPassages(md.render(readme))) groups.readme!.push(["README.md", passage]);
  return groups;
}

const stamp = (group: [string, string][]) => createHash("sha256").update(JSON.stringify(group)).digest("hex");

export function checkLanguage(out: string) {
  const registered = JSON.parse(readFileSync(join(import.meta.dir, "claim-language.json"), "utf8"));
  const errors: string[] = [];
  for (const [scope, entries] of Object.entries(languageInventory(out))) {
    if (registered[scope] !== stamp(entries)) errors.push(scope);
  }
  if (errors.length) throw Error("Unregistered strong language or missing passage in " + errors.join(", ") +
    ". Inspect the preview with OUT_DIR=<preview> bun src/claim-language.ts");
}

if (import.meta.main) {
  const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : join(import.meta.dir, "../out");
  for (const [scope, entries] of Object.entries(languageInventory(out))) {
    for (const [page, passage] of entries) console.log(page + "\t" + passage);
    console.log(`# ${scope} ${entries.length} ${stamp(entries)}`);
  }
}
