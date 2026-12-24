import { expect, test } from "bun:test";
import { bytes, definitions, entries, ref, words } from "./plan";

test("each reader chapter keeps its own source positions, headings and complete blocks", () => {
  const source = bytes.toString("utf8");
  const lines = source.split("\n");
  expect(words).toBe(source.match(/\S+/g)!.length);
  expect(entries[0]!.start).toBe(0);
  for (const [i, entry] of entries.entries()) {
    const end = entries[i + 1]?.start ?? lines.length;
    const part = lines.slice(entry.start, end);
    if (part.at(-1) === "") part.pop();
    expect(entry.words).toBe(part.join("\n").match(/\S+/g)?.length ?? 0);
    expect(ref(entry.id)).toBe(entry.url);
    const headings = [];
    const stack: string[] = [];
    for (const t of entry.body) {
      if (t.map && !(0 <= t.map[0] && t.map[0] <= t.map[1] && t.map[1] <= part.length))
        throw Error(entry.id + " contains a token outside its chapter at " + t.map);
      if (t.nesting === 1) stack.push(t.tag);
      if (t.nesting === -1 && stack.pop() !== t.tag) throw Error(entry.id + " has an unmatched " + t.tag);
      if (t.type === "heading_open" && t.tag !== "p") {
        const [start, stop] = t.map!;
        const heading = part.slice(start, stop).join("\n");
        expect(heading.trim()).toStartWith("#");
        headings.push([t.attrGet("id"), Number(t.tag.slice(1))]);
      }
    }
    expect(stack).toEqual([]);
    expect(headings).toEqual(entry.sub.map(s => [s.id, s.level]));
  }
  expect(() => ref("nonexistent-entry")).toThrow("The plan has no");
});

test("the plan index points to the defining row or list item in the correct chapter", () => {
  const anchors = new Set<string>();
  for (const entry of entries) {
    for (const t of entry.body) {
      if (t.type !== "tr_open" && t.type !== "list_item_open") continue;
      const id = t.attrGet("id");
      if (id) anchors.add(entry.url + "#" + id);
    }
  }
  const missing = [...definitions.values()].filter(d => !anchors.has(d.href));
  expect(definitions.size).toBeGreaterThan(0);
  expect(missing.map(d => d.id)).toEqual([]);
});
