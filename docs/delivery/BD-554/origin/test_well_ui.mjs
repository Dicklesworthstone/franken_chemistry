// Exercise both QZ phase curves, every holdout and each angular comparison in the standalone page.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
function read(k) {
  const file = new URL('./diagnostics/H2.well-' + k + '.json', import.meta.url)
  try {
    return JSON.parse(readFileSync(file))
  } catch (cause) {
    throw new Error('Unreadable well archive ' + file.pathname, { cause })
  }
}
const { rows, classical } = read('paths')
const { reserved, transfer, angular, QZ_increment_K: actual } = read('score')
const lock = read('lock')
const radii = read('prediction').reserved_A
const formatted = (m, se) => {
  const digits = se > 0 && se < 0.000005 ? 8 : 5
  assert.ok(se === 0 || Number(se.toFixed(digits)) > 0)
  return m.toFixed(digits) + ' ± ' + se.toFixed(digits)
}
const value = x => formatted(x.mean, x.SE)
const browser = await chromium.launch({ headless: true, args: ['--disable-gpu', '--renderer-process-limit=2'] })
try {
  const page = await browser.newPage()
  const errors = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('request', r => { if (!r.url().startsWith('file:')) errors.push(r.url()) })
  await page.goto(pathToFileURL(process.argv[2]).href + '#well')
  let checks = 0, poses = 0, points = 0
  for (const width of [320, 390, 1024]) {
    await page.setViewportSize({ width, height: 980 })
    for (const [key, result] of Object.entries(classical)) {
      await page.selectOption('#gas', 'H2')
      await page.selectOption('#model', key)
      assert.match(await page.innerText('#warning'), /MP2 5Z with a QZ/)
      assert.ok((await page.innerText('#warning')).includes(key.endsWith('_19') ? 'ends at 19' : 'joins'))
      const views = await page.evaluate(name => data.H2[name].points.map((p, i) => {
        const step = document.getElementById('step')
        step.value = String(i)
        step.dispatchEvent(new Event('input'))
        return [p,...['temperature','vapor','liquid','pressure','heat'].map(id => document.getElementById(id).textContent)]
      }), key)
      assert.equal(views.length, 61)
      assert.deepEqual(views[0][0], result.normal)
      assert.equal(views.at(-1)[0].pressure_Pa, result.critical.pressure_Pa)
      for (const [i, [p, ...text]] of views.entries()) {
        assert.deepEqual(text, [p.T_K.toFixed(2)+' K', p.vapor_mol_L.toFixed(3)+' mol/L',
          p.liquid_mol_L.toFixed(3)+' mol/L', (p.pressure_Pa/1000).toFixed(i ? 1 : 3)+' kPa',
          (p.heat_J_mol/1000).toFixed(3)+' kJ/mol'])
        if (i) assert.ok(p.pressure_Pa > views[i-1][0].pressure_Pa)
        ++points
      }
      await page.selectOption('#gas','N2')
      assert.equal(await page.inputValue('#model'),'primary')
      assert.ok(await page.locator('#model option[value='+key+']').isDisabled())
    }
    await page.click('#presets [data-value="0"]')
    assert.ok(await page.locator('#well').isHidden())
    await page.click('#presets [data-value="75"]')
    const detail = page.locator('#well-details')
    if (await detail.getAttribute('open') === null) await detail.locator('summary').click()
    for (const [i,row] of rows.entries()) {
      await page.selectOption('#spin-temp',String(i))
      assert.equal(await page.innerText('#well-value'),value(row.matched.quantum))
      if (row.T_K === 100) {
        assert.ok(row.terms.total.mean > 0 && row.matched.quantum.mean > 0)
        assert.ok(!row.terms.triples_larger)
        assert.match(await page.innerText('#well-verdict'), /wrong sign/)
      }
      assert.ok((await page.innerText('#well-shift')).includes(value(row.matched.shift)))
      assert.deepEqual(await page.locator('#well-terms td:last-child').allTextContents(),
        [row.terms.ccsd,row.terms.triples,row.terms.total,row.quantum.qz].map(value))
      for (const method of ['fine','smooth']) {
        assert.ok((await page.innerText('#well-mesh')).includes(value(row.angular[method])))
      }
      for (const [method,s] of Object.entries(reserved)) {
        await page.selectOption('#well-method',method)
        const e = row.quantum_error[method]
        const message = await page.innerText('#well-result')
        assert.ok(message.includes(s.hits+' of 207'))
        assert.ok(message.includes(formatted(e.error,e.paired_SE)))
        assert.ok(message.includes(e.within?'met the sign':'missed the sign'))
        assert.equal(await page.locator('#well-grid path').count(),207-s.hits)
        assert.ok(await page.evaluate(() => document.body.scrollWidth <= innerWidth &&
          !/undefined|Infinity|NaN/.test(document.body.innerText)))
        ++checks
        if (i) continue
        const table = await page.evaluate(() => {
          const choice = document.getElementById('well-radius')
          return Array.from(choice.options, option => {
            choice.value=option.value
            choice.dispatchEvent(new Event('change'))
            return Array.from(document.querySelectorAll('#well-poses tr'), tr => Array.from(tr.cells, td => td.textContent))
          })
        })
        assert.equal(table.length,23)
        for (const [j, column] of table.entries()) {
          assert.equal(column.length,9)
          for (const [a, cells] of column.entries()) {
            const limit = Math.max(lock.floor_K,lock.relative*Math.abs(actual[a][lock.r_A.indexOf(radii[j])]))
            const diff = s.signed_K[a][j]
            assert.deepEqual(cells,[String(a+1),diff.toFixed(5)+(Math.abs(diff)>limit?' ×':''),limit.toFixed(5)])
            ++poses
          }
        }
      }
    }
    const grid = page.locator('#well-grid')
    const box = await grid.boundingBox()
    await grid.click({position:{x:box.width*45/640,y:box.height/2}})
    assert.equal(await page.inputValue('#well-radius'),'0')
    for (const rec of Object.values(transfer.methods)) {
      const body = await page.innerText('#well-transfer')
      assert.ok(body.includes(rec.rms_K.toFixed(4)) && body.includes(rec.max_K.toFixed(4)))
    }
    if (angular.supported) for (const rec of Object.values(angular.methods)) {
      assert.ok((await page.innerText('#well-angles')).includes(rec.rms_K.toFixed(4)))
    }
    await page.selectOption('#spin-temp','0')
    await page.selectOption('#well-method','sparse')
    await page.selectOption('#well-radius',String(radii.indexOf(2.95)))
    if (process.argv[3]) await page.locator('#well').screenshot({path:resolve(process.argv[3],'well-'+width+'.png')})
  }
  assert.deepEqual(errors,[])
  console.log(points,'phase points,',checks,'temperature and method views,',poses,'individual pose errors, no external requests')
} finally {
  await browser.close()
}
