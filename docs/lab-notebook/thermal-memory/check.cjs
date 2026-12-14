"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const source = fs.readFileSync(path.join(__dirname, "explorer.html"), "utf8");
const elements = {};
for (const [, id] of source.matchAll(/ id="(\w+)"/g)) {
  elements[id] = {setAttribute(name, value) { this[name] = value; }};
}
elements.temp.value = 320;
elements.mix.value = 0;
const context = vm.createContext({document: {getElementById: id => elements[id]}});
vm.runInContext(source.match(/<script>([\s\S]+?)<\/script>/)[1], context);
const table = vm.runInContext("curves", context);
assert.equal(table.length, 101);
for (const [i, line] of table.entries()) {
  assert.equal(line.length, 191);
  assert.equal(line[0], 100);
  assert.equal(line.at(-1), 0);
  for (const [j, g] of line.entries()) {
    assert.ok(0 <= g && g <= 100);
    assert.ok(!i || g <= table[i-1][j]);
    assert.ok(!j || g <= line[j-1]);
  }
}
assert.equal(elements.chosen.textContent, "61.46 g");
elements.half.onclick();
assert.equal(elements.chosen.textContent, "6.71 g");
elements.full.onclick();
assert.equal(elements.chosen.textContent, "0.00 g");
elements.reset.onclick();
elements.temp.value = 240;
elements.temp.oninput();
assert.equal(elements.chosen.textContent, "100.00 g");
assert.equal(elements.after.textContent, "100.00 g");
console.log("Estimated crystal masses checked at 101 mixing fractions and 191 temperatures.");
