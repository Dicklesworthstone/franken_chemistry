// Inspect every held-out pose and both gas comparisons against the saved numerical records.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
function read(suffix) {
  const path = new URL('./diagnostics/H2.excitation-' + suffix + '.json', import.meta.url)
  try {
    return JSON.parse(readFileSync(path))
  } catch (cause) {
    throw new Error('Unreadable excitation archive ' + path.pathname, { cause })
  }
}
const lock = read('lock'), score = read('score'), gas = score.integrate ? read('gas') : null
function fmt(x) {
  const value = x && Math.abs(x) < 1e-4 ? x.toExponential(2) : x.toFixed(5)
  assert.ok(!x || Number(value) !== 0)
  return value
}
function uncertainty(x) {
  const value = x && x < 1e-5 ? x.toExponential(1) : x.toFixed(5)
  assert.ok(x === 0 || Number(value) > 0)
  return value
}

const browser = await chromium.launch({headless:true,args:['--disable-gpu','--renderer-process-limit=2']})
try {
  const page = await browser.newPage()
  const errors = []
  let poses=0, gases=0
  page.on('pageerror', e => errors.push(String(e)))
  page.on('request', r => {if (!r.url().startsWith('file:')) errors.push(r.url())})
  await page.goto(pathToFileURL(process.argv[2]).href + '#excitation')
  for (const width of [320,390,1024]) {
    await page.setViewportSize({width,height:1100})
    for(const value of [0,100,75]){
      await page.click('#presets [data-value="'+value+'"]')
      assert.equal(await page.locator('#excitation').isVisible(),value===75)
    }
    assert.equal(await page.locator('#ci-gas').isVisible(),score.integrate)
    assert.ok((await page.innerText('#ci-controls')).includes(
      Object.values(score.controls.checks).filter(Boolean).length + ' of 4'))
    if(gas)await page.selectOption('#ci-temp','0')
    for(const [key,forecast] of Object.entries(lock.forecasts)){
      await page.selectOption('#ci-method',key)
      const e=score.errors[key],verdict=await page.innerText('#ci-verdict')
      assert.equal(verdict.includes('passed all three'),e.passed)
      assert.ok(verdict.includes(e.hits+' of 234'))
      assert.ok(verdict.includes(fmt(e.MAE_K)))
      for(const [j,r] of lock.r_A.entries()){
        await page.selectOption('#ci-radius',String(j))
        const state=await page.locator('#excitation').evaluate(el=>({
          table:[...el.querySelectorAll('#ci-poses tr')].map(tr=>[...tr.cells].map(c=>c.textContent)),
          mean:el.querySelector('#ci-mean').textContent,
          title:el.querySelector('#ci-caption').textContent,
          chart:[...el.querySelectorAll('#ci-plot div')].map(tr=>[...tr.children].map(c=>parseFloat(c.style.left))),
          fits:el.scrollWidth<=el.clientWidth+1
        }))
        assert.ok(state.fits,'overflow at '+width+' px, '+key+' '+r)
        assert.ok(state.title.includes(r.toFixed(2)+' Å'))
        assert.ok(state.mean.includes(fmt(e.angular_K[j])+' K'))
        assert.ok(state.mean.includes(fmt(e.angular_error_K[j])+' K'))
        const pred=forecast.prediction_K.map(a=>a[j]),actual=e.actual_K.map(a=>a[j])
        const scale=1.08*Math.max(...actual.map(Math.abs),...pred.map(Math.abs),1e-12)
        assert.equal(state.chart.length,9)
        for(const [i,x] of pred.entries()){
          assert.deepEqual(state.table[i],[String(i+1),fmt(x),fmt(actual[i]),
            fmt(e.error_K[i][j])+(e.within[i][j]?'':' ×')])
          const [start,a,b]=state.chart[i]
          assert.ok(Math.abs(a-50-50*x/scale)<1e-4)
          assert.ok(Math.abs(b-50-50*actual[i]/scale)<1e-4)
          assert.ok(Math.abs(start-Math.min(a,b))<1e-4)
          poses++
        }
        if(process.argv[3]&&r===3.32)await page.locator('#excitation').screenshot({
          path:resolve(process.argv[3],'ci-'+key+'-'+width+'.png')})
      }
    }
    for(const [i,row] of (gas?.rows??[]).entries()){
      await page.selectOption('#ci-temp',String(i))
      assert.equal(await page.inputValue('#six-temp'),String(i))
      for(const model of ['native','transfer']){
        await page.selectOption('#ci-model',model)
        const table=await page.locator('#ci-changes tr').evaluateAll(rows=>rows.map(
          tr=>[...tr.cells].slice(1).map(c=>c.textContent)))
        assert.deepEqual(table,['fit','post','both'].map(term=>{
          const x=row.contrasts[model+'_'+term]
          return [fmt(x.classical),fmt(x.quantum.mean)+' ± '+uncertainty(x.quantum.SE)]
        }))
        const summary=await page.innerText('#ci-status'), tests=gas.checks.models[model][i]
        const endpoints=await page.innerText('#ci-endpoints')
        const values=model==='native'?[row.quantum.fitted,row.quantum.ci]:
          [row.matched.full.combined,row.matched.combined.combined]
        for(const v of values)assert.ok(endpoints.includes(fmt(v.mean)+' ± '+uncertainty(v.SE)))
        assert.equal(summary.includes('fitting shift met'),tests.fit)
        assert.equal(summary.includes('full CI shift met'),tests.post)
        assert.equal(summary.includes('matched tail'),model==='transfer')
        const q=row.matched_change.quantum
        if(model==='transfer')assert.ok(summary.includes(fmt(q.mean)+' ± '+uncertainty(q.SE)))
        assert.ok(await page.locator('#excitation').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
        gases++
      }
    }
  }
  assert.equal(poses,1404)
  assert.equal(gases,gas?36:0)
  assert.deepEqual(errors,[])
  console.log(poses,'excitation pose and chart comparisons,',gases,'gas views at 320/390/1024, no external requests')
} finally {
  await browser.close()
}
