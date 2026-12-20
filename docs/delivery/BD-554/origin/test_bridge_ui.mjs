// Run from a checkout with web dependencies installed. The diagram itself is offline.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
const load = name => JSON.parse(readFileSync(new URL('./diagnostics/' + name + '.json', import.meta.url)))
const record = load('bridge-score')
const lock = load('bridge-lock')
const curves = load('rounding')
const drift = load('drift-score')
const shape = load('shape')
const total = values => values.reduce((a, b) => a + b, 0)
const raw = lock.crossing.bias.map((_, n) => total(record.streams.map(s => s.visits[n])))
const corrected = raw.map((v, n) => v * Math.exp(-lock.crossing.bias[n]))

function liquid(values, shift) {
  const w = values.map((v, n) => v * Math.exp(Math.log1p(shift) * n))
  return (100 * total(w.slice(60)) / total(w)).toFixed(1) + '%'
}

const browser = await chromium.launch({ headless: true, args: ['--disable-gpu', '--renderer-process-limit=2'] })
try {
  const page = await browser.newPage()
  const errors = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('request', req => { if (!req.url().startsWith('file:')) errors.push(req.url()) })
  await page.goto(pathToFileURL(process.argv[2]).href + '#crossing')
  const fit = async () => assert.ok(await page.evaluate(() =>
    document.body.scrollWidth <= innerWidth && !/NaN|undefined|Infinity/.test(document.body.innerText)))
  let views = 0
  let commonViews = 0
  for (const width of [320, 390, 1024]) {
    await page.setViewportSize({ width, height: 985 })
    await page.selectOption('#crossing-box', 'bridge')
    assert.equal(await page.locator('#exchange-plot rect').count(), 200)
    assert.ok((await page.innerText('#crossing-summary')).includes(String(record.round_trips)))
    assert.equal(await page.inputValue('#activity-change'), '0')
    assert.ok((await page.innerText('#crossing-time')).includes(record.by_time[1].toFixed(3)))
    for (let i = -30; i <= 30; ++i) {
      await page.locator('#activity-change').fill(String(i))
      assert.equal(await page.innerText('#liquid-share'), 'Liquid ' + liquid(corrected, i / 1000))
      assert.ok((await page.innerText('#crossing-caption')).includes(liquid(lock.reference_probability, i / 1000)))
      assert.equal((await page.getAttribute('#fixed-count-law', 'd')).split('H').length, 201)
      if (i % 10 === 0) await fit()
      views++
    }
    for (const r of record.exploratory_targets) {
      await page.click('[data-target="' + r.probability + '"]')
      assert.equal(await page.innerText('#liquid-share'), 'Liquid ' + (100 * r.probability).toFixed(1) + '%')
      assert.ok((await page.innerText('#inverse-result')).includes(
        r.delta_mu_J_mol.toFixed(2) + ' ± ' + r.SE.delta_mu_J_mol.toFixed(2)))
      await fit()
      views++
    }
    await page.click('#reset-activity')
    await page.click('#bridge-pressure summary')
    const values = await page.locator('#bridge-values tr').allInnerTexts()
    const pressures = [lock, ...Object.values(record.pressure.methods)]
    assert.equal(values.length, pressures.length)
    pressures.forEach((r, i) => assert.ok(values[i].includes(
      (r.pressure_Pa / 1000).toFixed(2) + ' ± ' + ((r.se_Pa ?? r.pressure_se_Pa) / 1000).toFixed(2))))
    await fit()
    if (process.argv[3]) await page.locator('#crossing').screenshot({ path: resolve(process.argv[3], 'bridge-' + width + '.png') })
    await page.click('#raw-law')
    assert.equal(await page.innerText('#liquid-share'), 'N ≥ 60 · ' + liquid(raw, 0))
    assert.equal(await page.isVisible('#activity-controls'), false)
    assert.equal(await page.locator('#fixed-count-law').count(), 0)
    await fit()
    views++
    await page.selectOption('#crossing-box', 'crossing')
    assert.equal(await page.locator('#exchange-plot rect').count(), 128)
    assert.equal(await page.locator('#inverse-controls [data-target]').count(), 3)
    assert.equal(await page.isVisible('#bridge-pressure'), false)
    assert.equal(await page.isVisible('#activity-controls'), true)
    await fit()
    await page.locator('#drift-detail').evaluate(e => { e.open = true })
    const detail = await page.innerText('#drift-detail')
    assert.ok(detail.includes(String(drift.round_trips)))
    for (const r of [drift.time, drift.start]) {
      assert.ok(detail.includes(r.mean.toFixed(3) + ' ± ' + r.se.toFixed(3)))
      assert.ok(detail.includes(r.outcome))
    }
    assert.ok(detail.includes(shape.drift.estimate.width_J_mol.toFixed(3)))
    for (let j = 0; j < curves.activity_A3_inv.length; ++j) {
      const value = String(693 + j)
      await page.locator('#common-z').fill(value)
      assert.equal(await page.innerText('#common-label'), value)
      const pct = v => (100 * v).toFixed(1)
      assert.deepEqual(await page.locator('#common-bars b span').allTextContents(),
        curves.boxes.map(b => pct(b.liquid[j]) + ' ± ' + pct(b.se.liquid[j]) + '%'))
      const lengths = await page.locator('#common-bars .probability span').evaluateAll(spans =>
        spans.map(span => 100 * span.getBoundingClientRect().width / span.parentElement.getBoundingClientRect().width))
      assert.equal(lengths.length, 2)
      lengths.forEach((length, i) => assert.ok(Math.abs(length - Number(pct(curves.boxes[i].liquid[j]))) < 0.02))
      assert.ok((await page.innerText('#common-change')).includes(
        pct(curves.large_minus_small[j]) + ' ± ' + pct(curves.difference_se[j])))
      assert.equal(await page.innerText('#drift-detail'), detail)
      if (j === 7 && process.argv[3]) await page.locator('#common').screenshot({
        path: resolve(process.argv[3], 'common-' + width + '.png')
      })
      await fit()
      commonViews++
    }
  }
  assert.deepEqual(errors, [])
  console.log(views, 'large-box views, pressure and box switching at three widths, no external requests')
  console.log(commonViews, 'common activity points and fixed warmup results')
} finally {
  await browser.close()
}
