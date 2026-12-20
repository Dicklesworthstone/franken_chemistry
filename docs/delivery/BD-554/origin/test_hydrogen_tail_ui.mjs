// Check every displayed state, electronic control and normal-mixture comparison offline.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
const read = name => JSON.parse(readFileSync(new URL('./diagnostics/H2.' + name + '.json', import.meta.url)))
const phases = read('phase-tail').classical
const { rows } = read('matched-tail')
const check = read('asymptote-score')
const charge = read('charge-score').results
const fixed = read('constrained-score')
const b2 = v => v.mean.toFixed(5) + ' ± ' + v.SE.toFixed(5)
const browser = await chromium.launch({ headless: true, args: ['--disable-gpu', '--renderer-process-limit=2'] })
try {
  const page = await browser.newPage()
  const errors = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('request', r => { if (!r.url().startsWith('file:')) errors.push(r.url()) })
  await page.goto(pathToFileURL(process.argv[2]).href)
  const fits = () => page.evaluate(() => document.body.scrollWidth <= innerWidth &&
    !/NaN|undefined|Infinity/.test(document.body.innerText))
  let count = 0
  let panels = 0
  for (const width of [320, 390, 1024]) {
    await page.setViewportSize({ width, height: 980 })
    for (const [key, { normal, critical }] of Object.entries(phases)) {
      await page.selectOption('#gas', 'H2')
      assert.equal(await page.locator('#model option[value=qz]').isDisabled(), true)
      await page.selectOption('#model', key)
      assert.match(await page.locator('#warning').innerText(), /Retrospective classical H₂/)
      assert.ok(await page.locator('#bond-option').isHidden())
      const views = await page.evaluate(name => {
        const step = document.querySelector('#step')
        return data.H2[name].points.map((p, i) => {
          step.value = String(i)
          step.dispatchEvent(new Event('input', { bubbles: true }))
          return { p, text: ['temperature', 'vapor', 'liquid', 'pressure', 'heat'].map(id =>
            document.getElementById(id).textContent) }
        })
      }, key)
      assert.equal(views.length, 61)
      assert.deepEqual(views[0].p, normal)
      for (const [i, { p, text }] of views.entries()) {
        const t = critical.T_K - (critical.T_K - normal.T_K) * ((60 - i) / 60) ** 2
        assert.ok(Math.abs(t - p.T_K) < 1e-12)
        assert.deepEqual(text, [t.toFixed(2) + ' K', p.vapor_mol_L.toFixed(3) + ' mol/L',
          p.liquid_mol_L.toFixed(3) + ' mol/L', (p.pressure_Pa / 1000).toFixed(i ? 1 : 3) + ' kPa',
          (p.heat_J_mol / 1000).toFixed(3) + ' kJ/mol'])
        if (i) {
          const prev = views[i - 1].p
          assert.ok(prev.pressure_Pa < p.pressure_Pa && prev.vapor_mol_L < p.vapor_mol_L &&
            prev.liquid_mol_L > p.liquid_mol_L)
        }
        ++count
      }
      const last = views.at(-1).p
      assert.equal(last.liquid_mol_L, critical.mol_L)
      assert.equal(last.vapor_mol_L, critical.mol_L)
      assert.equal(last.pressure_Pa, critical.pressure_Pa)
      assert.equal(last.heat_J_mol, 0)
      assert.ok(await fits())
      await page.selectOption('#gas', 'N2')
      assert.equal(await page.inputValue('#model'), 'primary')
      assert.ok(await page.locator('#model option[value=' + key + ']').isDisabled())
      assert.equal(await page.locator('#model option[value=' + key + ']').getAttribute('hidden'), '')
    }
    await page.click('#presets [data-value="0"]')
    assert.ok(await page.locator('#tail-match').isHidden())
    await page.click('#presets [data-value="75"]')
    const details = page.locator('#match-charge')
    if (await details.getAttribute('open') === null) await details.locator('summary').click()
    for (const [i, row] of rows.entries()) {
      await page.selectOption('#spin-temp', String(i))
      assert.ok(await page.locator('#match-label').isVisible())
      assert.ok((await page.innerText('#match-label')).startsWith(row.T_K + ' K'))
      assert.equal(await page.innerText('#match-value'), b2(row.quantum))
      assert.equal(await page.innerText('#match-before'), '19 Å cutoff · ' + b2(row.inner))
      const note = await page.innerText('#match-solver')
      assert.ok(note.includes(check.energy.count + ' of 36') &&
        note.includes(check.energy.mean_within.filter(Boolean).length + ' of 4') &&
        note.includes((check.energy.noise_K * 1e6).toFixed(3)))
      assert.deepEqual(await page.locator('#match-terms td:last-child').allTextContents(),
        ['join', 'to_40', 'past_40'].map(k => row.classical_terms[0][k].toFixed(6)))
      const changes = await page.innerText('#match-switch')
      for (const v of [check.rows[i].direct.classical, ...row.switch_changes.map(v => v.mean)]) {
        assert.ok(changes.includes(v.toFixed(6)))
      }
      assert.deepEqual(await page.locator('#charge-errors td').allTextContents(),
        Object.entries(charge).flatMap(([key, v]) => [key + ' · ' + v.cases,
          (v.raw_rms_K * 1e6).toFixed(4), (v.corrected_rms_K * 1e6).toFixed(4)]))
      const comparison = await page.innerText('#match-composite')
      const delta = fixed.rows[i].direct.classical - check.rows[i].direct.classical
      for (const token of [fixed.energy.count + ' of 36', fixed.old_forecast_count + ' of these 36',
        (1e6 * fixed.energy.noise_K).toFixed(3), delta.toFixed(6)]) assert.ok(comparison.includes(token))
      assert.ok(await fits())
      if (!i && process.argv[3]) await page.locator('#tail-match').screenshot({
        path: resolve(process.argv[3], 'matched-' + width + '.png')
      })
      ++panels
    }
  }
  assert.deepEqual(errors, [])
  console.log(count + ' hydrogen coexistence views, ' + panels + ' matched comparisons, no external requests')
} finally {
  await browser.close()
}
