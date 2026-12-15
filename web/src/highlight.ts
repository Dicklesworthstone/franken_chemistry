/**
 * Syntax colours for the code on the site: recipes (TOML), CLI output (JSON), the plan's Rust and the notebook's shell
 * commands. A small scanner, shared by the build and the browser; it only wraps tokens and never changes the text.
 */

type Rule = [cls: string, source: string];
const STRING = String.raw`"(?:\\.|[^"\\\n])*"`;
const LANGS: Record<string, Rule[]> = {
  toml: [
    ["c", String.raw`#[^\n]*`],
    // A table header is alone on its line; a line that opens an array of values is not one.
    ["h", String.raw`^[ \t]*\[\[?[A-Za-z0-9_."' -]+\]\]?(?=[ \t]*(?:#|$))`],
    ["s", String.raw`"""[\s\S]*?"""|` + STRING + String.raw`|'[^'\n]*'`],
    ["key", String.raw`[A-Za-z_][A-Za-z0-9_.-]*(?=[ \t]*=)`],
    ["b", String.raw`\b(?:true|false)\b`],
    ["n", String.raw`[-+]?\b\d[\d_]*(?:\.\d+)?(?:[eE][-+]?\d+)?\b`],
    ["p", String.raw`[{}\[\],=]`],
  ],
  json: [
    ["key", STRING + String.raw`(?=\s*:)`],
    ["s", STRING],
    ["b", String.raw`\b(?:true|false|null)\b`],
    ["n", String.raw`-?\b\d+(?:\.\d+)?(?:[eE][-+]?\d+)?\b`],
    ["p", String.raw`[{}\[\],:]`],
  ],
  rust: [
    ["c", String.raw`//[^\n]*|/\*[\s\S]*?\*/`],
    ["a", String.raw`#!?\[[^\]\n]*\]`],
    ["s", String.raw`b?"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\\n])'(?!\w)`],
    ["l", String.raw`'[a-z_]\w*\b(?!')`],
    [
      "k",
      String.raw`\b(?:pub|fn|struct|enum|impl|trait|for|let|mut|const|type|use|where|match|if|else|return|self|Self|mod|crate|as|in|ref|move|dyn|static|loop|while|unsafe|async|await|true|false|super|break|continue)\b`,
    ],
    ["m", String.raw`\b[a-z_][a-z0-9_]*!(?!=)`],
    ["t", String.raw`\b[A-Z][A-Za-z0-9_]*\b`],
    ["f", String.raw`\b[a-z_][a-z0-9_]*(?=\s*(?:::<[^>]*>)?\()`],
    ["n", String.raw`\b\d[\d_]*(?:\.\d+)?(?:e-?\d+)?(?:_?[iuf](?:8|16|32|64|128|size))?\b`],
  ],
  sh: [
    ["c", String.raw`(?:^|(?<=\s))#[^\n]*`],
    ["s", STRING + String.raw`|'[^'\n]*'`],
    ["v", String.raw`\$\{?[A-Za-z_][A-Za-z0-9_]*\}?`],
    ["f", String.raw`(?:^|(?<=(?:^|[|;&(])[ \t]*))(?:sudo |env )?[A-Za-z_./][A-Za-z0-9_./-]*`],
    ["flag", String.raw`(?<=[ \t])--?[A-Za-z0-9][A-Za-z0-9-]*`],
    ["n", String.raw`\b\d+(?:\.\d+)?\b`],
  ],
};
const ALIAS: Record<string, string> = { rs: "rust", bash: "sh", shell: "sh", zsh: "sh", console: "sh", jsonc: "json", json5: "json" };
const compiled = new Map<string, RegExp>();

const escape = (s: string) => s.replace(/[&<>"]/g, (c) => `&${{ "&": "amp", "<": "lt", ">": "gt", '"': "quot" }[c as "&"]};`);

/** The language a fence or file name refers to, or "" when the site has no colours for it. */
export const language = (name: string) => {
  const k = name.toLowerCase();
  const lang = ALIAS[k] ?? k;
  return LANGS[lang] ? lang : "";
};

/** Code as HTML with each token in a span of class tk-<kind>. Unknown languages are only escaped. */
export function highlight(code: string, name: string) {
  const lang = language(name);
  if (!lang) return escape(code);
  const rules = LANGS[lang]!;
  let re = compiled.get(lang);
  if (!re) compiled.set(lang, (re = new RegExp(rules.map(([, r]) => `(${r})`).join("|"), "gm")));
  re.lastIndex = 0;
  let out = "";
  let last = 0;
  for (const m of code.matchAll(re)) {
    if (!m[0]) continue;
    const i = m.slice(1).findIndex((g) => g !== undefined);
    let cls = rules[i]![0];
    // Refusal codes and content hashes stand out from ordinary strings.
    if (cls === "s" && /^"FCHEM-[A-Z0-9-]+"$/.test(m[0])) cls = "s tk-rc";
    else if (cls === "s" && /^"(?:blake3|sha256):/.test(m[0])) cls = "s tk-hash";
    out += escape(code.slice(last, m.index)) + `<span class="tk-${cls}">${escape(m[0])}</span>`;
    last = m.index! + m[0].length;
  }
  return out + escape(code.slice(last));
}
