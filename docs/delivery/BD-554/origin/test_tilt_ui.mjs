// Compare both decisions, each method, all angular predictions and the local integrands offline.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
const result = JSON.parse(readFileSync(new URL('./diagnostics/H2.tilt-score.json', import.meta.url)))
const support = JSON.parse(readFileSync(new URL('./diagnostics/H2.support.json', import.meta.url)))
function fmt(x) {
  const value = x && Math.abs(x) < 1e-4 ? x.toExponential(2) : x.toFixed(5)
  assert.ok(!x || Number(value) !== 0)
  return value
}
const browser = await chromium.launch({ headless:true, args:['--disable-gpu','--renderer-process-limit=2'] })
try {
  const page = await browser.newPage()
  const errors = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('request', r => { if (!r.url().startsWith('file:')) errors.push(r.url()) })
  await page.goto(pathToFileURL(process.argv[2]).href+'#tilt')
  const panel = page.locator('#tilt')
  assert.equal(await panel.locator('#tilt-results').isVisible(),result.usable)
  const status = await panel.locator('#tilt-status').innerText()
  const verdict = x => x ? 'passed' : 'missed'
  if (result.usable) {
    assert.ok(status.includes('matching tilts '+verdict(result.passed)))
    assert.ok(status.includes('older grid '+verdict(result.radial_passed)))
  } else assert.ok(status.includes('withheld'))
  let views=0, changes=0, ranges=0
  const scale=Math.max(...result.radii.flatMap(r=>Object.values(r.methods).map(m=>m.mae_K)))
  const radius=panel.locator('#tilt-radius')
  const method=panel.locator('#tilt-method')
  const temp=panel.locator('#tilt-temp')
  for (const width of [320,390,1024]) {
    if (!result.usable) break
    await page.setViewportSize({width,height:990})
    for (const [i, r] of result.radii.entries()) {
      // macOS can open the native menu on ArrowDown. Exercise type-ahead directly.
      if(width===320 && i===1) await radius.press('3')
      else await radius.selectOption({index:i})
      assert.equal(await radius.inputValue(),r.r_A.toFixed(2)+' Å')
      for (const [key, m] of Object.entries(r.methods)) {
        await method.selectOption(key)
        const shown=await panel.evaluate(el=>{
          const rows=selector=>Array.from(el.querySelectorAll(selector))
          return {
            table:rows('#tilt-rows tr').map(row=>[row.classList.contains('anchor'), ...[...row.cells].map(cell=>cell.textContent)]),
            tests:rows('#tilt-tests li').map(li=>li.textContent.startsWith('Pass')),
            mean:el.querySelector('#tilt-mean').innerText,
            bars:rows('#tilt-metrics div').map((div,j)=>[el.querySelector('#tilt-method').options[j].value,
              div.classList.contains('active'),div.querySelector('span').innerText,parseFloat(div.querySelector('b').style.width)]),
            overflow:el.scrollWidth>el.clientWidth+1 || el.getBoundingClientRect().right>innerWidth+1,
          }
        })
        assert.deepEqual(shown.table,r.rows.map(x=>[x.anchor,x.pose+(x.anchor?' *':''),fmt(x[key]),fmt(x.actual_K),fmt(x[key]-x.actual_K)]))
        const tests=key==='polar_K'?r.tests:key==='radial_K'?r.radial.tests:{}
        assert.deepEqual(shown.tests,Object.values(tests))
        assert.equal(shown.bars.length,4)
        for(const [name,active,value,bar] of shown.bars){
          assert.equal(active,key===name)
          assert.equal(value,fmt(r.methods[name].mae_K))
          assert.ok(Math.abs(bar-100*r.methods[name].mae_K/scale)<0.0001)
        }
        assert.equal(shown.overflow,false)
        for(const v of [m.mean_K,r.direct_mean_K,m.mean_error_K]) assert.ok(shown.mean.includes(fmt(v)))
        for(const x of m.shell) {
          await temp.selectOption(x.T_K+' K')
          const text=await panel.locator('#tilt-shell').innerText()
          for(const v of [x.T_K+' K',fmt(x.estimate),fmt(x.direct),fmt(x.relative_error*100)+'%'])assert.ok(text.includes(v))
          changes++
        }
        views++
      }
    }
    await method.selectOption('polar_K')
    await temp.selectOption('100 K')
    if(process.argv[3])await panel.screenshot({path:resolve(process.argv[3],'tilt-'+width+'.png')})
    const region = page.locator('#gas-range')
    await page.locator('a[href="#gas-range"]').click()
    await page.waitForURL('**#gas-range')
    assert.equal(await region.isVisible(),true)
    for(const key of ['native','transfer']){
      await region.locator('#support-model').selectOption(key)
      for (const row of support.rows){
        await region.locator('#support-temp').selectOption(row.T_K+' K')
        const shown=await region.evaluate(el=>({
          cells:[...el.querySelectorAll('tbody tr')].map(tr=>[...tr.cells].map(td=>td.innerText)),
          bars:[...el.querySelectorAll('#support-bar span')].map(b=>parseFloat(b.style.width)),
          text:el.innerText, overflow:el.scrollWidth>el.clientWidth+1
        }))
        assert.equal(shown.overflow,false)
        const m=row[key],w=m.additional.window
        for (const [i,k] of ['core','window','tail'].entries()){
          const x=m.bands[k].signed
          assert.equal(shown.cells[i][1],fmt(x))
          assert.equal(shown.cells[i][2],(100*x/m.total).toFixed(1)+'%')
          assert.ok(Math.abs(shown.bars[i]-100*x/m.total)<.0001)
        }
        assert.ok(shown.text.includes((100*(1-m.bands.window.signed/m.total)).toFixed(1)+'% of the net'))
        for(const x of [m.total,m.quantum.shift,m.quantum.SE,w.five,w.three,w.linear])
          assert.ok(shown.text.includes(fmt(x)))
        for(const test of Object.values(support.dz_test))
          assert.ok(shown.text.includes(test.outside[1]+' of '+test.count))
        ranges++
      }
    }
    if(process.argv[3])await region.screenshot({path:resolve(process.argv[3],'support-'+width+'.png')})
  }
  assert.equal(views,result.usable?24:0)
  assert.equal(changes,result.usable?144:0)
  assert.equal(ranges,result.usable?36:0)
  console.log(ranges,'gas range comparisons and conditional limits')
  assert.deepEqual(errors,[])
  console.log(views,'tilt method views,',changes,'local gas comparisons, no external requests')
} finally {
  await browser.close()
}
