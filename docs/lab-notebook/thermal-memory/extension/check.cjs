"use strict";
// Offline control and model checks for the generated page. Browser layout is separate.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const load = file => fs.readFileSync(path.join(__dirname, file), "utf8");
const source = load("design.html");
const reference = JSON.parse(load("witness.json"));
const elements = {};
for (const [, id] of source.matchAll(/ id="(\w+)"/g)) {
  assert.ok(!elements[id], id);
  elements[id] = {style: {}};
}
const context = vm.createContext({document: {getElementById: id => elements[id]}});
Object.assign(elements.cold, {value: 120});
elements.read.value = 60;
elements.contact.value = 1;
elements.depth.value = 100;
elements.speed.value = 1;
for (const id of ["event","loss","inventory"]) {
  const select = source.split('<select id="'+id+'">')[1].split("</select>")[0];
  elements[id].value = select.match(/<option value="([^"]+)" selected>/)[1];
}
vm.runInContext(source.match(/<script>([\s\S]+?)<\/script>/)[1], context);
assert.match(elements.simultaneous.textContent, /Model inside\. Assay unresolved\./);
const grid = vm.runInContext("grid", context);
const choices = source.match(/<select id="contact">([\s\S]+?)<\/select>/)[1];
const selectable = Array.from(choices.matchAll(/value="([^"]+)"/g), m => m[1]);
assert.deepEqual(selectable, ["0.25", "0.4", "0.9", "0.95", "0.96", "1"]);
assert.equal(Object.keys(grid).length, selectable.length + 1);
const {grams, hot_s} = reference.assumptions;
const masses = grams.map(([a,b]) => a+b);
const pool = (grams[0][0]+grams[1][0]) / (masses[0]+masses[1]);
const [lo, hi] = reference.acid_mass_window;
function band(a,b) {
  return (a === b ? a.toFixed(2) : a.toFixed(2)+"–"+b.toFixed(2))+"%";
}
for (const [key, item] of Object.entries(grid)) {
  const remaining = Math.exp(-Number(key)*hot_s*(1/masses[0]+1/masses[1]));
  const fractions = grams.map(([a],i) => pool + (a/masses[i]-pool)*remaining);
  const inside = fractions.every(x => lo < x && x < hi);
  assert.equal(item.contact.status, inside ? "inside" : "outside");
  assert.equal(item.rows.length, 475);
  for (const [i, row] of item.rows.entries()) {
    const [a,b,c,d] = row;
    assert.ok(0 <= a && a <= b && b <= 100 && 0 <= c && c <= d && d <= b);
    if (i < 19) assert.equal(row.join(","),"100,100,0,0");
    if (i % 19) assert.ok(row.every((v,j) => v >= item.rows[i-1][j]));
    if (key === "0") continue;
    elements.contact.value = key;
    elements.cold.value = Math.floor(i/19)*15;
    elements.read.value = (i%19)*5;
    elements.contact.oninput();
    assert.equal(elements.hit.textContent, band(c,d));
    assert.equal(elements.raw.textContent, band(...grid[0].rows[i]));
    assert.equal(elements.false.textContent, band(...grid[0].rows[i].slice(2)));
    assert.equal(elements.ref.textContent, band(...grid[1].rows[i].slice(2)));
    assert.ok(elements.result.textContent.includes(inside ? "inside" : "outside"));
  }
}
elements.reset.onclick();
const nominal = elements.hit.textContent;
assert.equal(elements.time.textContent, "46.0 s");
assert.equal(nominal, "79.08–89.89%");
elements.contact.value = "0.4";
elements.contact.oninput();
assert.equal(elements.hit.textContent, nominal);
assert.match(elements.result.textContent, /outside/);
assert.match(elements.result.textContent, /overlaps the 1.00 g\/s reference/);
elements.quick.onclick();
assert.equal(elements.false.textContent, "0.00%");
assert.equal(elements.raw.textContent, "100.00%");
elements.depth.value = 1000;
elements.depth.oninput();
assert.equal(elements.time.textContent, "76.7 min");
console.log("Checked 3,325 modeled cell pairs, all timing controls, two layer thicknesses and the partial-exchange counterexample.");
const splits = JSON.parse(load("challenge.json")).route;
assert.deepEqual(JSON.parse(vm.runInContext("JSON.stringify(splits, (k,v)=>k==='uncertain'?undefined:v)", context)), splits);
for (const [key, split] of Object.entries(splits)) {
  const [a,b] = split.grams.map(([u,v]) => u+v);
  const acid = split.grams[0][0]+split.grams[1][0];
  assert.ok(Math.abs(a+b-100) < 1e-10);
  for (const [event, item] of Object.entries(split.cases)) {
    const [k, delay] = event.split("@").map(Number);
    const remaining = Math.exp(-k*(60-delay)*(1/a+1/b));
    const y = acid/(a+b) + remaining*(split.grams[1][0]/b-acid/(a+b));
    assert.ok(Math.abs(item.fractions[1]-y) < 1e-12);
    const min = Math.max(b*lo, acid-a*hi), max = Math.min(b*hi, acid-a*lo);
    assert.equal(item.contact, min < b*y && b*y < max ? "inside" : "outside");
    elements.event.value = event;
    elements.event.oninput();
    for (const loss of [0,.1]) {
      elements.loss.value = String(loss);
      elements.inventory.value = "B_screen";
      elements.loss.oninput();
      const lower = (b-loss)*(y-.003), upper = (b-loss)*(y+.003)+loss;
      const call = lower > min && upper < max ? "inside" :
                   upper < min || lower > max ? "outside" : "unresolved";
      assert.equal(item.B_screen[loss],call);
      assert.ok(elements[key].textContent.includes("Model "+item.contact+". Assay "+call+"."));
      elements.inventory.value = "uncertain";
      elements.inventory.oninput();
      const fits = lower > b*lo && upper < b*hi && acid-.45-upper > a*lo && acid+.45-lower < a*hi;
      const misses = upper < b*lo || lower > b*hi || acid-.45-upper > a*hi || acid+.45-lower < a*lo;
      const stressed = fits ? "inside" : misses ? "outside" : "unresolved";
      assert.ok(elements[key].textContent.includes("Assay "+stressed+"."));
    }
  }
}
console.log("Checked all 60 split, delay, inventory and recovery cases against independent acid-inventory limits.");
