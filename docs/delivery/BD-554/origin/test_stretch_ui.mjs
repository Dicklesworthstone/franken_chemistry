// Cross the three interaction surfaces with three inertias at each gas temperature.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
function read(key) {
  const url = new URL('./diagnostics/H2.stretch-'+key+'.json',import.meta.url)
  try {
    return JSON.parse(readFileSync(url))
  } catch (cause) {
    throw new Error('Unreadable stretch archive '+url.pathname,{cause})
  }
}
const { rows, effective_lengths_A: lengths } = read('paths')
const { radial, angular, bond } = read('score')
const { quadrature, integrate, rotation } = read('relax')
const hits = rotation.rows.flatMap(r => r.quadrature).filter(q => q.within).length
const value = x => {
  const digits = x.SE > 0 && x.SE < 0.000005 ? 8 : 5
  assert.ok(x.SE === 0 || +x.SE.toFixed(digits) > 0)
  return x.mean.toFixed(digits)+' ± '+x.SE.toFixed(digits)
}
const browser = await chromium.launch({ headless:true, args:['--disable-gpu','--renderer-process-limit=2'] })
try {
  const page = await browser.newPage()
  const errors = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('request', req => { if (!req.url().startsWith('file:')) errors.push(req.url()) })
  await page.goto(pathToFileURL(process.argv[2]).href+'#stretch')
  let views = 0, cells = 0
  for (const width of [320,390,1024]) {
    await page.setViewportSize({width,height:1150})
    for (const mixture of [0,100,75]) {
      await page.click('#presets [data-value="'+mixture+'"]')
      assert.equal(await page.locator('#stretch').isVisible(),mixture === 75)
    }
    const details = page.locator('#stretch details')
    if (await details.getAttribute('open') === null) await details.locator('summary').click()
    for (const [i,row] of rows.entries()) {
      await page.selectOption(i%2 ? '#spin-temp' : '#stretch-temp',String(i))
      for (const id of ['#spin-temp','#stretch-temp']) assert.equal(await page.inputValue(id),String(i))
      for (let j=0;j<3;++j) {
        await page.selectOption('#stretch-inertia',{index:j})
        const shown = await page.locator('#stretch-models tr td:last-child').allTextContents()
        assert.deepEqual(shown,['rigid','equilibrium','averaged'].map(k => value(row.quantum[k][j])))
        cells += shown.length
        const {net,transfer} = row.changes
        assert.ok((await page.innerText('#stretch-label')).startsWith(row.T_K+' K'))
        assert.equal(await page.innerText('#stretch-value'),value(net.total))
        const split = await page.innerText('#stretch-split')
        for (const k of ['interaction','inertia']) assert.ok(split.includes(value(net[k])))
        const high = await page.innerText('#stretch-transfer')
        assert.ok(high.includes(value(transfer.total)) && high.includes(value(row.quantum.high_averaged[2])))
        const note = await page.innerText('#stretch-relax')
        assert.ok(note.includes(quadrature.filter(x => x.within).length+' of '+quadrature.length))
        assert.ok(note.includes(integrate ? value(row.shifts.relaxed) : 'excludes'))
        const centrifugal = await page.innerText('#stretch-rotation')
        assert.ok(centrifugal.includes(rotation.rows[i].mean_shift_A.toFixed(6)))
        assert.ok(centrifugal.includes(hits+' of 108'))
        assert.ok(centrifugal.includes(rotation.integrate ? value(row.shifts.rotating) : 'excludes'))
        const sign = await page.innerText('#stretch-bands')
        const positives = row.blocks.rotating.filter((a,k) => a[2][2] > row.blocks.averaged[k][2][2]).length
        assert.ok(sign.includes(positives+' of 8 blocks'))
        assert.ok(sign.includes((row.classical.rotating-row.classical.averaged).toFixed(6)))
        const reserve = await page.innerText('#stretch-reserve')
        for (const r of [radial,angular]) assert.ok(reserve.includes(r.hits+' of '+r.count))
        const marker = page.locator('#stretch-curve line').last()
        assert.ok(Math.abs(+await marker.getAttribute('x1')-(38+(lengths[j]-.4)*580))<1e-8)
        const nodes = await page.locator('#stretch-curve circle').evaluateAll(list => list.map(c => [
          (Number(c.getAttribute('cx'))-38)/580+.4, (Number(c.getAttribute('r'))/10)**2
        ]))
        assert.equal(nodes.length,2)
        for (const [k,[r,w]] of nodes.entries()) {
          assert.ok(Math.abs(r-bond.rules[2].length_A[k])<1e-10 && Math.abs(w-bond.rules[2].weight[k])<1e-10)
        }
        assert.ok(await page.locator('#stretch').evaluate(el => el.scrollWidth<=el.clientWidth+1))
        if (process.argv[3] && i===0 && j===2)
          await page.locator('#stretch').screenshot({path:resolve(process.argv[3],'stretch-'+width+'.png')})
        ++views
      }
    }
  }
  assert.deepEqual(errors,[])
  assert.equal(views,54)
  assert.equal(cells,162)
  console.log(views,'stretch views,',cells,'interaction and inertia values at 320/390/1024, no external requests')
} finally {
  await browser.close()
}
