// Check the self-contained page against archived path components, without loading any private records.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
const read = name => JSON.parse(readFileSync(new URL('./diagnostics/H2.' + name + '.json', import.meta.url)))
const spin = read('spin')
const full = read('5z-score')
const outer = read('tail-score')
const precision = read('precision-score')
const browser = await chromium.launch({ headless: true, args: ['--disable-gpu', '--renderer-process-limit=2'] })
try {
  const page = await browser.newPage()
  const failures = []
  page.on('pageerror', e => failures.push(String(e)))
  page.on('request', r => { if (!r.url().startsWith('file:')) failures.push(r.url()) })
  await page.goto(pathToFileURL(process.argv[2]).href + '#spin')
  let views = 0
  for (const width of [320, 390, 1024]) {
    await page.setViewportSize({ width, height: 980 })
    for (const [i, record] of spin.rows.entries()) {
      const row = full.rows[i]
      await page.selectOption('#spin-temp', String(i))
      const series = await page.locator('#fraction').evaluate(input => {
        const values = []
        for (let j = 0; j <= 100; j++) {
          input.value = String(j)
          input.dispatchEvent(new Event('input', { bubbles: true }))
          values.push(['five-value', 'five-label', 'five-normal'].map(id => {
            const el = document.getElementById(id)
            return id === 'five-normal' ? el.hidden : el.textContent
          }))
        }
        return values
      })
      for (const [j, [value, label, hidden]] of series.entries()) {
        const x = j / 100
        const blocks = record.blocks.map(([a, b, c]) =>
          a[2] + 2 * x * (b[2] - a[2]) + x * x * (c[2] + a[2] - 2 * b[2]))
        const mean = blocks.reduce((a, b) => a + b) / 8
        const se = Math.sqrt(blocks.reduce((s, b) => s + (mean - b) ** 2, 0) / 56)
        assert.equal(value, mean.toFixed(5) + ' ± ' + se.toFixed(5))
        assert.ok(label.startsWith(record.T_K + ' K · ' + j + '% ortho'))
        assert.equal(hidden, j !== 75)
        ++views
      }
      await page.click('#presets [data-value="75"]')
      const five = page.locator('#five-study')
      const range = await five.locator('#five-range').innerText()
      for (const key of ['min', 'max']) assert.ok(range.includes(record.range[key].toFixed(5)))
      const span = await five.locator('#five-sensitivity').innerText()
      for (const v of record.sensitivity) assert.ok(span.includes(v.toFixed(5)))
      const counts = await five.locator('#five-holdout').innerText()
      for (const { reserved } of Object.values(full.energy)) assert.ok(counts.includes(String(reserved.within)))
      const errors = await five.locator('#five-errors td:last-child').allTextContents()
      assert.deepEqual(errors, ['QZ_dTZ', 'inverse_cube', 'nine', 'scalar'].map(k => {
        const e = row.quantum_error[k]
        assert.ok(Number(e.paired_SE.toFixed(6)) > 0)
        return e.error.toFixed(6) + ' ± ' + e.paired_SE.toFixed(6)
      }))
      if (await five.locator('#five-bands').getAttribute('open') === null) await five.locator('#five-bands summary').click()
      const tail = five.locator('#tail-comparison')
      if (await tail.getAttribute('open') === null) await tail.locator('summary').click()
      const note = await tail.locator('#tail-note').innerText()
      assert.ok(note.includes(outer.within_count + ' of 36'))
      assert.ok(note.includes(precision.within_count + ' met it'))
      const inputs = [outer.rows[i].predicted, outer.rows[i].direct, precision.rows[i].same_edge, precision.rows[i].tight]
      assert.deepEqual(await tail.locator('td:last-child').allTextContents(), inputs.map(v => v.classical.toFixed(6)))
      for (const [column, k] of ['inverse_cube', 'nine'].entries()) {
        const terms = row.classical_error_bands[k].signed
        const cells = await five.locator('#five-shells td:nth-child(' + (column + 2) + ')').allTextContents()
        assert.deepEqual(cells, [...terms, row.classical_error[k].error].map(v => v.toFixed(5)))
      }
      assert.ok(await page.evaluate(() =>
        document.body.scrollWidth <= innerWidth && !/NaN|undefined|Infinity/.test(document.body.innerText)))
      if (process.argv[3] && i === 0) {
        await five.screenshot({ path: resolve(process.argv[3], 'five-' + width + '.png') })
      }
    }
  }
  assert.deepEqual(failures, [])
  console.log(views + ' spin mixtures, 18 normal comparisons with distance bands, no external requests')
} finally {
  await browser.close()
}
