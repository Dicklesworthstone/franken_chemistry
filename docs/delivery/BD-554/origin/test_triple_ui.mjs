// Check every orientation, tolerance and local radial change against the packaged archives.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
const read = suffix => JSON.parse(readFileSync(new URL('./diagnostics/H2.triple-'+suffix+'.json', import.meta.url)))
const plan = read('lock'), score = read('score'), c = score.comparison
function fmt(x) {
  const value = x && Math.abs(x)<1e-4 ? x.toExponential(2) : x.toFixed(5)
  assert.ok(!x || Number(value)!==0)
  return value
}
const browser = await chromium.launch({headless:true,args:['--disable-gpu','--renderer-process-limit=2']})
try {
  const page = await browser.newPage()
  const errors = []
  let views=0, samples=0
  page.on('pageerror', e => errors.push(String(e)))
  page.on('request', r => { if (!r.url().startsWith('file:')) errors.push(r.url()) })
  await page.goto(pathToFileURL(process.argv[2]).href+'#triple')
  const panel = page.locator('#triple')
  const status = await page.locator('#triple-status').innerText()
  assert.equal(await page.locator('#triple-results').isVisible(),score.usable)
  assert.ok(status.includes(Object.values(score.controls.checks).filter(Boolean).length+' of 5'))
  if (c) {
    assert.ok(status.includes(c.hits+' of 15'))
    assert.equal(status.includes('All three forecast tests passed'),c.passed)
  }
  for (const width of [320,390,1024]) {
    await page.setViewportSize({width,height:990})
    if(!c)continue
    for(const r of [2.70,4.55,3.32]){
      await page.selectOption('#triple-radius',r.toFixed(2))
      const rows=c.rows.filter(z=>z.r_A===r)
      const summary=await page.innerText('#triple-average')
      assert.equal(await page.locator('#triple-local').isVisible(),r===3.32)
      if (r===3.32){
        assert.ok(summary.includes(fmt(c.well_actual_K)))
        assert.ok(summary.includes(fmt(plan.well_forecast_K)))
        assert.equal(summary.includes('within'),c.tests.well)
      }else assert.ok(summary.includes('cannot supply an angular average'))
      const shown=await page.locator('#triple-rows tr').evaluateAll(trs => trs.map(tr=>[...tr.cells].map(cell=>cell.textContent)))
      assert.deepEqual(shown,rows.map(x=>[String(x.pose),fmt(x.forecast_K),fmt(x.actual_K),fmt(x.error_K)+(x.hit?'':' ×')]))
      for (const x of rows){
        const button=page.getByRole('button',{name:'Show pose '+x.pose,exact:true}).and(panel.locator('button'))
        await button.focus()
        await button.press('Enter')
        assert.equal(await button.getAttribute('aria-pressed'),'true')
        const detail=await page.innerText('#triple-detail')
        for(const n of [x.interaction_K[2],x.interaction_K[3],x.bound_K])assert.ok(detail.includes(fmt(n)))
        const lines=await page.locator('#triple-model g line').evaluateAll(lines=>lines.map(l=>['x1','x2','y1','y2'].map(k=>Number(l.getAttribute(k)))))
        const a=plan.orientations[x.pose-1]
        assert.equal(lines.length,2)
        for(const [i,[x1,x2,y1,y2]] of lines.entries()){
          assert.ok(Math.abs((x2+x1)/2-(150+(i?22:-22)*r))<1e-8)
          assert.ok(Math.abs(x2-x1-44*plan.bond_A*a[i])<1e-8)
          assert.ok(Math.abs(y1-y2-44*plan.bond_A*Math.sin(Math.acos(a[i]))*Math.cos(a[2]/2))<1e-8)
        }
        assert.ok(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1),'overflow '+width+' '+r+' '+x.pose)
        views++
      }
    }
    for(const s of score.classical_change_at_well_cm3_mol_A){
      await page.selectOption('#triple-temp',String(s.T_K))
      const text=await page.innerText('#triple-shell')
      for(const k of [s.T_K+' K',fmt(s.using_DZ),fmt(s.using_TZ)])assert.ok(text.includes(k))
      assert.ok(await panel.evaluate(el=>el.scrollWidth<=el.clientWidth+1))
      samples++
    }
    await page.selectOption('#triple-temp','100')
    if(process.argv[3])await panel.screenshot({path:resolve(process.argv[3],'triple-'+width+'.png')})
  }
  assert.equal(views,c?45:0)
  assert.equal(samples,c?18:0)
  assert.deepEqual(errors,[])
  console.log(views,'orbital comparisons and projected geometries,',samples,'classical shell comparisons, no external requests')
} finally {
  await browser.close()
}
