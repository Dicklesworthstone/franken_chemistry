// Offline interaction checks for the single-file viewer. Optional screenshots use exclusive file creation.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const { chromium, webkit } = createRequire(new URL("../../../../web/package.json", import.meta.url))("playwright-core");
const url = process.env.PAD_VIEW ? pathToFileURL(process.env.PAD_VIEW).href : new URL("compression.html", import.meta.url).href;
const browser = process.argv.includes("--webkit") ? await webkit.launch({ headless: true, timeout: 90000 }) :
  await chromium.launch({ channel: "chrome", headless: true, timeout: 90000,
    args: ["--disable-gpu", "--renderer-process-limit=1", "--disable-background-networking"] });
const errors = [];
try {
  for (const width of [1320, 375, 320, 820]) {
    const mobile = width < 500;
    const page = await browser.newPage({ viewport: { width, height: 945 }, offline: true,
      isMobile: mobile, hasTouch: mobile, reducedMotion: "reduce" });
    page.setDefaultTimeout(30000);
    page.on("request", r => { if (r.url() !== url) errors.push(r.url()); });
    page.on("pageerror", e => errors.push(e.message));
    page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
    const click = locator => mobile ? locator.tap() : locator.click();
    const read = id => page.locator("#"+id).innerText();
    const pick = (id, i) => click(page.locator("#"+id+" button").nth(i));
    const tab = name => click(page.locator('[data-target="'+name+'"]'));
    async function review(id, capture=false) {
      await page.locator("#"+id).waitFor({state:"visible"});
      if (capture && process.env.PAD_SHOTS && [1320, 375].includes(width)) {
        const shot = await page.screenshot({ fullPage: true });
        writeFileSync(process.env.PAD_SHOTS+"-"+id+"-"+width+".png", shot, { flag:"wx" });
      }
      const issues = await page.locator("#"+id).evaluate(section => {
        const flags=[];
        if (document.documentElement.scrollWidth > innerWidth+1) flags.push("viewport");
        for (const el of section.querySelectorAll(".panel, .line, table, .picker, output, td, th")) {
          if (el.scrollWidth > el.clientWidth+2 && el.clientWidth) flags.push("overflow "+el.tagName+" "+el.className);
        }
        const svg=section.querySelector("svg.chart"), frame=svg.getBoundingClientRect();
        const labels=Array.from(svg.querySelectorAll("text")).map(el=>[el.textContent,el.getBoundingClientRect()]);
        if (labels.length<6) flags.push("missing plot labels");
        for (let i=0;i<labels.length;i++) {
          const [key,r]=labels[i];
          if (r.left<frame.left-2 || r.right>frame.right+2 || r.top<frame.top-2 || r.bottom>frame.bottom+2)
            flags.push("outside chart "+key);
          for (let j=0;j<i;j++) {
            const [other,s]=labels[j];
            if (r.left<s.right-.5 && r.right>s.left+.5 && r.top<s.bottom-.5 && r.bottom>s.top+.5)
              flags.push("overlap "+key+" / "+other);
          }
        }
        if (svg.innerHTML.includes("NaN") || svg.innerHTML.includes("Infinity")) flags.push("bad coordinates");
        return flags;
      });
      if (issues.length) errors.push(width+" "+id+" "+issues.join(", "));
    }
    await page.goto(url, { waitUntil:"load" });
    const ids=await page.locator("[id]").evaluateAll(elements=>elements.map(e=>e.id));
    assert.equal(new Set(ids).size,ids.length,"duplicate element ID");
    assert.equal(await page.locator(".cap").first().evaluate(e=>getComputedStyle(e).textTransform),"none");
    await review("pulse",true);
    assert.match(await read("pulseTable"), /2 \/ 4/);
    assert.match(await read("pulseTable"), /−18.70/);
    assert.match(await read("pulseTable"), /\+2.73/);
    assert.match(await read("separation"), /agree exactly/);
    await page.locator("#hz").selectOption({label:"20"});
    assert.match(await read("separation"), /2276 Pa/);
    for (const i of [0,2,3,1]) {
      await pick("weights",i);
      assert.match(await read("decision"), [/Both clear/,/decisions differ/,/Both miss/,/Both miss/][i]);
      await review("pulse");
    }
    await page.locator("#which").selectOption("travel");
    await page.locator("#time").press("ArrowRight");
    assert.match(await read("timeVal"),/125\.5/);
    await review("pulse");
    await page.locator("#which").selectOption("weak");
    await review("pulse");
    await tab("train");
    await review("train",true);
    assert.match(await read("trainTable"),/1 \/ 6/);
    assert.match(await read("trainVerdict"),/second strong/);
    await pick("gaps",1);
    assert.match(await read("same"),/opposite/);
    assert.match(await read("trainVerdict"),/clear all six/);
    await review("train");
    await pick("gaps",2);
    assert.match(await read("trainVerdict"),/bounces/);
    await pick("gaps",3);
    assert.match(await read("trainVerdict"),/touch twice/);
    assert.match(await read("trainTable"),/\+18.95/);
    await review("train");
    await tab("static");
    await review("static",true);
    assert.match(await read("probe"),/4684.5 Pa/);
    assert.match(await read("loads"),/12.870%/);
    for (const i of [0,2,3,1]) {
      await pick("picks",i);
      assert.match(await read("staticVerdict"), [/No common/,/changes/,/All fitted/,/All fitted/][i]);
    }
    await page.locator("#layers").press("ArrowRight");
    assert.match(await read("count"),/^201 /);
    await page.locator("#units").press("Home");
    assert.match(await read("staticVerdict"), /No common/);
    await click(page.locator("#map"));
    assert.match(await read("count"),/^2[34]\d /);
    await review("static");
    await tab("pulse");
    assert.match(await read("timeVal"),/52.0/);
    assert.equal(await page.locator("main section:visible").count(),1);
    await page.close();
    console.log(width+" px, three experiments, both decisions and controls exercised");
  }
  assert.deepEqual([...new Set(errors)],[]);
  console.log("No layout overflow, chart label collisions, script errors or external requests.");
} finally {
  await browser.close();
}
