"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const source = fs.readFileSync(path.join(__dirname,"indicator.html"), "utf8");
const ids = [...source.matchAll(/ id="(\w+)"/g)].map(match => match[1]);
const controls = Object.fromEntries(ids.map(id => [id, {}]));
const {bath,design,status,states,reset,note} = controls;
bath.value="20";
design.value="new";
const context={document:{getElementById: id => controls[id]}};
vm.runInNewContext(source.match(/<script>([\s\S]+?)<\/script>/)[1],context);
assert.match(status.textContent, /6\/6 .*3\.76 °C/);
assert.match(note.textContent,/Untested/);
let checks=0;
// The upper bath limit is B at 80 MPa for the proposed pair and A at 40 MPa on the published grid.
for (const [key, low, high] of [["new",16.241683,23.790733],["published",16.618462,23.802598]]) {
  design.value=key;
  design.onchange();
  for (let i=120;i<=280;i++) {
    const t=i/10;
    bath.value=String(t);
    bath.oninput();
    assert.equal(states.innerHTML.match(/<td /g).length,10);
    assert.equal(status.textContent.startsWith("6/6"), t>low && t<high);
    assert.equal(status.textContent.includes("clear 1 °C"), t>low+1 && t<high-1);
    assert.doesNotMatch(states.innerHTML+status.textContent,/NaN|undefined/);
    checks++;
  }
  reset.onclick();
  assert.equal(bath.value,"20");
}
assert.match(status.textContent,/6\/6 .*3\.38 °C/);
assert.match(note.textContent,/Published/);
assert.match(states.innerHTML,/Near/);
console.log(checks+" temperature and design combinations passed");
