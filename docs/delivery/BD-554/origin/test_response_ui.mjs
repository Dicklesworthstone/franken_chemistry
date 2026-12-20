// Resolve every held-out prediction against disk. The explorer must work from a file URL.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
function read(key) {
  const src = new URL('./diagnostics/H2.'+key+'.json',import.meta.url)
  try {
    return JSON.parse(readFileSync(src))
  } catch (cause) {
    throw new Error('Unreadable response evidence '+src.pathname,{cause})
  }
}
const score = read('stretch-basis-score')
const forecast = read('stretch-basis-prediction')
const lock = read('stretch-basis-lock')
const gas = score.integrate ? read('stretch-basis-paths') : null
const split = score.rotation ? read('stretch-basis-split') : null
const exchange = read('exchange')
const mesh = read('stretch-mesh')
const witness = read('stretch-witness')
const proof = read('stretch-angles')
const offgrid = read('offgrid-score')
const locked = read('offgrid-lock')
const polar = read('polar')
const radius = read('polar-radius-score')
const prediction = read('polar-radius-lock')
const sparse = read('sparse-mean')
const trial = read('sparse-trial-score')
const trialLock = read('sparse-trial-lock')
const sealed = read('sparse-trial.prediction')
const radial = read('radial-mean')
const radialLock = read('radial-mean-lock')
const envelope = read('radial-envelope')
const poses = read('radial-points')
const basisLimit = read('basis-limit')
const basisLock = read('basis-limit-lock')
const sixLock = read('six-lock')
const six = read('six-score')
const sixGas = six.integrate ? read('six-gas') : null

async function inspectSix(page,width) {
  const fmt=x=>x!==0&&Math.abs(x)<0.0001?x.toExponential(2):x.toFixed(4)
  function uncertainty(se) {
    const shown=se<1e-5?se.toExponential(1):se.toFixed(5)
    assert.ok(+shown>0&&Math.abs(+shown-se)<=Math.min(0.000005,se/2))
    return shown
  }
  let count=0
  assert.equal(await page.locator('#six-gas').isVisible(),six.integrate)
  assert.equal((await page.innerText('#six-verdict')).includes('forecast passed'),six.checks.passed)
  for(const [key,values] of Object.entries(sixLock.predictions_K)){
    await page.selectOption('#six-model',key)
    const result=six.errors[key],summary=await page.innerText('#six-summary')
    assert.ok(summary.includes(result.hits+' of 234'))
    assert.ok(summary.includes(result.MAE_K.toFixed(5)))
    assert.equal(summary.includes('all met'),result.well)
    const matrix=await page.locator('#six-matrix div').evaluateAll(cols=>cols.map(
      c=>[...c.children].map(x=>!x.classList.contains('missed'))))
    assert.deepEqual(matrix,six.r_A.map((_,j)=>result.within.map(a=>a[j])))
    await page.locator('#six-matrix div').nth(7).click()
    assert.equal(await page.inputValue('#six-radius'),'7')
    if(sixGas)await page.selectOption('#six-temp','0')
    for(const [j,r] of six.r_A.entries()){
      await page.selectOption('#six-radius',String(j))
      const shown=await page.locator('#six').evaluate(el=>({
        index:[...el.querySelectorAll('#six-matrix div')].findIndex(c=>c.classList.contains('selected')),
        title:el.querySelector('#six-caption').textContent,
        mean:el.querySelector('#six-mean').textContent,
        table:[...el.querySelectorAll('#six-poses tr')].map(tr=>[...tr.cells].map(c=>c.textContent)),
        fits:el.scrollWidth<=el.clientWidth+1
      }))
      assert.ok(shown.fits,'sixth-basis overflow at '+width+' px, '+key+' '+r)
      assert.equal(shown.index,j)
      assert.ok(shown.title.includes(r.toFixed(2)+' Å'))
      assert.ok(shown.mean.includes(fmt(result.mean_K[j])+' K'))
      assert.deepEqual(shown.table,values.map((a,i)=>[String(i+1),fmt(a[j]),fmt(six.step_K[i][j]),
        fmt(result.error_K[i][j])+(result.within[i][j]?'':' ×')]))
      if(process.argv[3]&&key==='primary'&&r===3.32)
        await page.locator('#six').screenshot({path:resolve(process.argv[3],'six-'+width+'.png')})
      count++
    }
    for(const [i,row] of (sixGas?.rows??[]).entries()){
      await page.selectOption('#six-temp',String(i))
      assert.equal(await page.inputValue('#basis-temp'),String(i))
      const error=await page.innerText('#six-error'),q=row.errors[key].quantum
      assert.ok(error.includes(row.errors[key].classical.toFixed(5)+' classical'))
      assert.ok(error.includes(q.mean.toFixed(5)+' ± '+uncertainty(q.SE)))
      assert.equal(error.includes('Both fit'),sixGas.checks.limits[key][i])
      const table=await page.locator('#six-values tr').evaluateAll(rows=>rows.map(
        tr=>[...tr.cells].slice(1).map(c=>c.textContent)))
      assert.deepEqual(table,sixGas.matched.map(k=>{
        const x=row.matched[k]
        return [x.classical.toFixed(5),x.combined.mean.toFixed(5)+' ± '+x.combined.SE.toFixed(5)]
      }))
      assert.equal((await page.innerText('#six-sign')).includes('supports'),sixGas.checks.sign[i])
      const pair=await page.locator('#six-pair tr').evaluateAll(rows=>rows.map(
        tr=>[...tr.cells].slice(1).map(c=>c.textContent)))
      assert.deepEqual(pair,['update','reference_limit','net'].map(k=>{
        const x=row.pair[k]
        return [x.classical.toFixed(5),x.quantum.mean.toFixed(5)+' ± '+uncertainty(x.quantum.SE)]
      }))
      const flags=(await page.innerText('#six-pair-note')).match(/within|outside/g)
      assert.deepEqual(flags,['update','reference_limit','reference'].map(
        k=>sixGas.pair_checks.within[k][i]?'within':'outside'))
    }
  }
  return count
}

async function inspectContinuation(page,i,width) {
  const r=basisLimit.rows[i]
  await page.selectOption('#basis-temp',String(i))
  assert.equal(await page.inputValue('#mesh-temp'),String(i))
  const labels={finite:'Finite',mp2:'MP2 only',increment:'Increment',total_mp2:'Total MP2'}
  for(const mode of [0,1]){
    await page.selectOption('#basis-range',String(mode))
    const keys=mode?basisLock.matched:basisLock.methods
    const values=keys.map(k=>mode?r.matched[k].combined:r.quantum[k])
    const shown=await page.locator('#basis-values tr').evaluateAll(rows=>rows.map(
      tr=>[tr.classList.contains('primary'),...[...tr.cells].map(c=>c.textContent)]))
    assert.deepEqual(shown,keys.map((k,j)=>[k==='primary',labels[k]||'p = '+basisLock.powers[k],
      (mode?r.matched[k].classical:r.classical[k]).toFixed(5),
      values[j].mean.toFixed(5)+' ± '+values[j].SE.toFixed(5)]))
    const summary=await page.innerText('#basis-summary')
    const change=mode?r.matched.primary.paired:r.changes.primary
    assert.ok(summary.includes(change.mean.toFixed(5)+' ± '+change.SE.toFixed(5)+' cm³/mol'))
    assert.equal(summary.includes('interval includes zero'),Math.abs(values[0].mean)<=3*values[0].SE)
    assert.equal(await page.locator('#basis-plot').isVisible(),i===0)
    assert.ok(await page.locator('#basis-limit').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
    if(i===0){
      const bars=await page.locator('#basis-chart .interval').evaluateAll(items=>items.map(b=>[
        parseFloat(b.style.left),parseFloat(b.style.width)]))
      assert.equal(bars.length,keys.length)
      for(const [j,[left,span]] of bars.entries()){
        assert.ok(left>=0&&span>0&&left+span<=100)
        assert.ok(Math.abs((left+span/2)*.014-1-values[j].mean)<1e-5)
        assert.ok(Math.abs(span*.014/6-values[j].SE)<1e-5)
      }
      if(process.argv[3])await page.locator('#basis-limit').screenshot({
        path:resolve(process.argv[3],'basis-limit-'+width+'-'+mode+'.png')})
    }
  }
}

async function inspectRadial(page,i,width) {
  const row=radial.rows[i], mean=envelope.rows[i], point=poses.rows[i]
  const metrics=['B2','rotation']
  const verdict=await page.innerText('#radial-verdict')
  assert.ok(verdict.startsWith(radial.checks.hits+' of 96'))
  assert.equal(verdict.includes('All sign and slice checks passed.'),radial.checks.passed)
  await page.click('#radial-range summary')
  assert.ok((await page.innerText('#radial-caption')).startsWith(row.T_K+' K'))
  const note=await page.innerText('#radial-limit')
  for(const s of [poses.violations[0]+' of 18 ground',poses.violations[i+1]+' of 18 thermal',
    point.ground_cap_K.toExponential(3),point.thermal_cap_K.toExponential(3)])assert.ok(note.includes(s))
  const limits=await page.locator('#radial-bounds tr').evaluateAll(rows=>rows.map(
    r=>[...r.cells].slice(1).map(c=>[c.textContent,c.classList.contains('missed')])))
  assert.deepEqual(limits,[mean.bounds.estimator,point.bounds.estimator,mean.margins].map(
    (v,j)=>metrics.map(k=>[v[k].toExponential(4),j<2&&v[k]>=mean.margins[k]])))
  const signs=await page.innerText('#radial-signs')
  assert.equal(signs.includes('B₂ stays positive'),point.bounds.estimator.B2<mean.margins.B2)
  assert.equal(signs.includes('stays negative'),point.bounds.estimator.rotation<mean.margins.rotation)
  const keys=Object.keys(radialLock.variants)
  for(const key of keys){
    await page.selectOption('#radial-mode',key)
    const before=row.quantum.rotating.mean, after=row.quantum[key+'_rotating'].mean
    assert.equal(await page.innerText('#radial-compare'),row.T_K+' K · B₂ moves from '+before.toFixed(6)
      +' to '+after.toFixed(6)+' cm³/mol')
    const values=await page.locator('#radial-body tr').evaluateAll(rows=>rows.map(
      r=>[...r.cells].slice(1).map(c=>c.textContent)))
    assert.deepEqual(values,metrics.map(k=>{
      const entry=row.changes[key][k]
      return [row.classical_changes[key][k].toExponential(3),
        entry.mean.toExponential(3)+' ± '+entry.SE.toExponential(2)]
    }))
    assert.ok(await page.locator('#radial').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
    if(process.argv[3]&&key==='full'&&i===0)
      await page.locator('#radial').screenshot({path:resolve(process.argv[3],'radial-'+width+'.png')})
  }
  await page.click('#radial-range summary')
  return keys.length
}

async function inspectSparse(page,j,term) {
  const verdict=await page.innerText('#trial-verdict')
  const result=trial.errors
  assert.ok(verdict.startsWith(trial.passed?'Passed.':'Missed.'))
  assert.ok(verdict.includes(trial.controls.filter(z=>z.within).length+' of 6'))
  assert.ok(verdict.includes(result.absolute_hits+' of 21 absolute'))
  assert.ok(verdict.includes(result.hits[2]+' of 7 combined'))
  assert.ok(verdict.includes(result.hits.reduce((a,b)=>a+b,0)+' of 21 overall'))
  const details=await page.innerText('#trial-values')
  for(const grid of [trialLock.original_mean_K,sealed.mean_K,result.direct_mean_K,
    sealed.reserve_mean_K,result.reserve_mean_K])assert.ok(details.includes(grid[j][term].toFixed(8)+' K'))
  assert.ok(details.includes(result.point_regressions[j][term]+' of 4 individual'))
  const cost=await page.innerText('#radius-cost')
  const local=sparse.local_cm3_per_mol_A
  assert.ok(cost.includes(sparse.rule.displacements+' of '+sparse.rule.full_displacements))
  assert.ok(cost.includes(sparse.hits[2]+' of 35'))
  assert.ok(cost.includes(local.sparse_hits+' of 12'))
  const shown=await page.locator('#sparse-body tr').evaluateAll(items=>items.map(
    r=>[...r.cells].map(c=>[c.textContent,c.classList.contains('missed')])))
  const expected=sparse.rows.map(row=>[
    [row.r_A.toFixed(2),false],
    [row.original_error_K[j][term].toExponential(3),false],
    [row.sparse_error_K[j][term].toExponential(3),!row.halved[j][term]]
  ])
  assert.deepEqual(shown,expected)
  const hits=sparse.rows.filter(row=>row.halved[j][term]).length
  assert.ok((await page.innerText('#sparse-count')).includes(hits+' of 5 rows shown and '+sparse.hits[term]+' of 35'))
  const i=Number(await page.inputValue('#mesh-temp'))
  const values=await page.locator('#sparse-local tr').evaluateAll(items=>items.map(
    r=>[...r.cells].map(c=>c.textContent)))
  assert.deepEqual(values,['original','sparse','full'].map((m,k)=>[
    ['0','5','9'][k],local[m].ground[i].toExponential(3),local[m].rotation[i].toExponential(3)
  ]))
  assert.ok(await page.locator('#sparse-study').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
}

async function inspectRadius(page,j,term) {
  const verdict=await page.innerText('#radius-verdict')
  assert.ok(verdict.startsWith(radius.passed?'Passed.':'Missed.'))
  assert.ok(verdict.includes(radius.controls.filter(row=>row.within).length+' of 13'))
  assert.ok(verdict.includes(radius.forecast.mean.hits+' of 21'))
  assert.deepEqual(verdict.match(/\d of 7/g),['pole','interior','worst'].map(
    key=>radius.forecast.gates[key].filter(Boolean).length+' of 7'))
  const axial=await page.innerText('#radius-axial')
  for(const grid of [prediction.original_K,prediction.corrected_K,radius.direct_K])
    assert.ok(axial.includes(grid[11][j][term].toFixed(6)+' K'))
  for(const mode of ['matched_diagnostic','forecast']){
    await page.selectOption('#radius-mode',mode)
    const result=radius[mode], note=await page.innerText('#radius-errors')
    assert.equal(await page.innerText('#radius-verdict'),verdict)
    assert.ok(note.startsWith(mode==='forecast'?'Frozen prediction.':'Diagnostic only.'))
    assert.ok(note.includes(result.regressions[j][term]+' of 12'))
    assert.ok(note.includes(Math.abs(result.mean.error_K[j][term]).toExponential(3)+' K'))
    const rows=await page.locator('#radius-body tr').evaluateAll(
      items=>items.map(row=>[...row.cells].slice(1).map(cell=>cell.textContent)))
    assert.deepEqual(rows,['pole','interior','worst'].map(
      key=>['original','corrected'].map(m=>result[m][key][j][term].toFixed(7))))
    assert.ok(await page.locator('#radius').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
  }
}

async function inspectOffgrid(page, j) {
  await page.selectOption('#offgrid-law',j?'thermal':'ground')
  const caption=await page.innerText('#offgrid-caption')
  assert.ok(caption.startsWith(j?locked.T_K[j-1]+' K':'J = 0'))
  const pole=await page.innerText('#offgrid-pole')
  for(const value of [offgrid.probe.direct_K[j],locked.pole_K[j]])
    assert.ok(pole.includes(value.toFixed(6)+' K'))
  assert.ok(pole.includes(offgrid.probe.equivalent_K[j].toFixed(4)+' K'))
  await page.click('#offgrid-hidden summary')
  const mode=await page.innerText('#offgrid-mode')
  for(const row of offgrid.hidden_mean)
    for(const values of Object.values(row))assert.ok(mode.includes(values[j].toExponential(3)))
  await page.click('#offgrid-hidden summary')
  let count=0
  await page.click('#sparse-study summary')
  for(const term of [0,1,2]){
    await page.selectOption('#offgrid-term',String(term))
    await inspectRadius(page,j,term)
    await inspectSparse(page,j,term)
    const detail=await page.innerText('#offgrid-errors')
    const rms=await page.locator('#polar-body tr').allTextContents()
    const worse=polar.rows.map((r,k)=>{
      for(const key of ['original_rms_K','corrected_rms_K'])
        assert.ok(rms[k].includes(r[key][j][term].toFixed(7)))
      return r.original_errors_K.filter((v,i)=>Math.abs(v[j][term])<Math.abs(r.corrected_errors_K[i][j][term])).length
    })
    const outcome=await page.innerText('#polar-outcome')
    assert.ok(outcome.includes(worse[0]+' of 3 orientations at the wall and '+worse[1]+' of 3 in the well'))
    const lines=await page.locator('#offgrid-body tr').evaluateAll(rows=>rows.map(
      r=>[...r.cells].map(c=>[c.textContent,c.classList.contains('missed')])))
    for(const [k,entry] of offgrid.rows.entries()){
      const direct=entry.transfer.mean_K[j][term], pred=locked.mean_K[k][j][term]
      const limit=entry.transfer.limit_K[j][term]
      assert.deepEqual(lines[k],[[entry.r_A.toFixed(2)+' Å',false],[pred.toFixed(6),false],
        [direct.toFixed(6),Math.abs(pred-direct)>limit]])
      assert.ok(detail.includes(entry.transfer.max_K[j][term].toFixed(6)+' K'))
      assert.ok(detail.includes(limit.toFixed(5)+' K'))
      assert.ok(detail.includes(Math.abs(pred-direct).toFixed(7)+' K'))
      ++count
    }
    assert.ok(await page.locator('#offgrid').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
  }
  await page.click('#sparse-study summary')
  return count
}
const browser = await chromium.launch({headless:true,args:['--disable-gpu','--renderer-process-limit=2']})
try {
  const page = await browser.newPage()
  const errors = []
  page.on('pageerror', e => errors.push(String(e)))
  page.on('request', req => { if(!req.url().startsWith('file:')) errors.push(req.url()) })
  await page.goto(pathToFileURL(process.argv[2]).href+'#response')
  let views=0, cells=0, newMeans=0, radialViews=0, sixViews=0
  for (const width of [320,390,1024]) {
    await page.setViewportSize({width,height:1100})
    for (const fraction of [0,100,75]) {
      await page.click('#presets [data-value="'+fraction+'"]')
      assert.equal(await page.locator('#response').isVisible(),fraction===75)
      assert.equal(await page.locator('#mesh').isVisible(),fraction===75)
      assert.equal(await page.locator('#basis-limit').isVisible(),fraction===75)
      assert.equal(await page.locator('#six').isVisible(),fraction===75)
    }
    sixViews+=await inspectSix(page,width)
    const support=await page.innerText('#mesh-support')
    for (const method of ['copy','transfer'])
      assert.ok(support.includes(String(proof.held.reduce((n,z)=>n+z[method].hits,0))))
    const verdict=await page.innerText('#offgrid-verdict')
    assert.ok(verdict.includes(offgrid.controls.filter(c=>c.within).length+' of 4'))
    assert.ok(verdict.includes(offgrid.rows.reduce((n,r)=>n+r.transfer.hits,0)+' of 42'))
    assert.equal(verdict.includes('qualified for replay'),offgrid.replay)
    for (const [idx,row] of mesh.rows.entries()) {
      await inspectContinuation(page,idx,width)
      await page.selectOption('#mesh-temp',String(idx))
      radialViews+=await inspectRadial(page,idx,width)
      if(idx===0)newMeans+=await inspectOffgrid(page,0)
      newMeans+=await inspectOffgrid(page,idx+1)
      await page.click('#radius-trace summary')
      const local=radius.local_cm3_per_mol_A
      assert.ok((await page.innerText('#radius-summary')).includes(local.below_20_percent_gain+' of 12'))
      assert.ok((await page.innerText('#radius-temperature')).startsWith(row.T_K+' K'))
      const actual=await page.locator('#radius-local tr').evaluateAll(items=>items.flatMap(
        r=>[...r.cells].slice(1).map(cell=>cell.textContent)))
      const expected=[]
      for(const suffix of ['','_centered'])
        for(const key of ['ground','rotation'])
          for(const method of ['original','corrected'])
            expected.push(local[method+suffix][key][idx].toExponential(3))
      assert.deepEqual(actual,expected)
      assert.ok(await page.locator('#radius').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
      if(process.argv[3] && idx===5){
        await page.click('#sparse-study summary')
        await page.locator('#radius').screenshot({path:resolve(process.argv[3],'radius-'+width+'.png')})
        await page.click('#sparse-study summary')
      }
      await page.click('#radius-trace summary')
      assert.equal(await page.inputValue('#response-temp'),String(idx))
      assert.ok((await page.innerText('#mesh-caption')).startsWith(row.T_K+' K'))
      const shown=await page.locator('#mesh-body tr').allTextContents()
      for(const [j,key] of mesh.methods.entries()) {
        for(const z of [row.quantum[key+'_rotating'],row.terms[key].rotation])
          assert.ok(shown[j].includes(z.mean.toFixed(6)+' ± '+z.SE.toFixed(6)))
      }
    }
    for(const {amplitude_K:a,rotation:r} of witness.rows) {
      await page.selectOption('#witness-mode',String(a))
      const line=await page.innerText('#witness-output')
      assert.ok(line.includes('400 K · '+(r.mean>0?'+':'')+r.mean.toFixed(6)+' ± '+r.SE.toFixed(6)))
      const where=await page.innerText('#witness-geometry')
      assert.ok(where.includes(witness.peak_A.toFixed(2)+' Å')&&where.endsWith('is '+a+' K.'))
      const [left,size]=await page.locator('#witness-bar').evaluate(b=>[parseFloat(b.style.left),parseFloat(b.style.width)])
      assert.ok(Math.abs(size-50*Math.abs(r.mean)/.008)<.001)
      assert.ok(Math.abs(left+(r.mean<0?size:0)-50)<.001)
      assert.ok(await page.locator('#mesh').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
    }
    if(process.argv[3])await page.locator('#mesh').screenshot({path:resolve(process.argv[3],'mesh-'+width+'.png')})
    for (let law=0; law<=6; ++law) {
      const temp=Math.max(0,law-1)
      await page.selectOption('#response-law',law?'1':'0')
      await page.selectOption(law%2?'#spin-temp':'#response-temp',String(temp))
      for (const id of ['#response-temp','#spin-temp','#stretch-temp']) assert.equal(await page.inputValue(id),String(temp))
      const text=await page.innerText('#response-gas')
      if (gas) {
        const row=gas.rows[temp]
        assert.ok(text.includes(row.T_K+' K'))
        for (const stats of [row.quantum.corrected,row.changes.total,...(score.rotation?[row.changes.centrifugal]:[])]) {
          const se=stats.SE<.00001?stats.SE.toExponential(2):stats.SE.toFixed(6)
          assert.ok(text.includes(stats.mean.toFixed(6)+' ± '+se))
          assert.ok(+se>0)
        }
      } else assert.match(text,/No .*gas estimate/)
      assert.equal(await page.locator('#response-rotation').isVisible(),score.rotation)
      if (split) {
        const {average,mp2,increment}=split.rows[temp].terms
        const {centrifugal_transfer,centrifugal}=gas.rows[temp].changes
        const rows=await page.locator('#response-split tr td:last-child').allTextContents()
        const stats=[centrifugal_transfer,average,mp2,increment,centrifugal]
        assert.equal(rows.length,stats.length)
        for (const [i,v] of stats.entries()) {
          const se=v.SE<.00001?v.SE.toExponential(2):v.SE.toFixed(6)
          assert.equal(rows[i],(v.mean>0?'+':'')+v.mean.toFixed(6)+' ± '+se)
          assert.ok(+se>0)
        }
      }
      const exchangeText=await page.innerText('#exchange-limit')
      const b=exchange.rows[temp]
      assert.ok(exchangeText.includes(b.free.toFixed(5)))
      const upper=exchangeText.match(/\d\.\d{2}e-\d+/g).map(Number)
      assert.equal(upper.length,2)
      for(const [j,x] of [b.hard,b.finite].entries()) assert.ok(upper[j]>=x && upper[j]<=1.01*x)
      for (const model of ['sparse','alternate','transfer']) {
        await page.selectOption('#response-model',model)
        for (const term of [0,1,2]) {
          await page.selectOption('#response-term',String(term))
          const results=await page.evaluate(()=>{
            const map=document.getElementById('response-map')
            return Array.from(map.querySelectorAll('button'),button=>{
              button.click()
              return [+button.dataset.pose,button.classList.contains('missed'),button.getAttribute('aria-pressed'),
                      document.getElementById('response-detail').textContent]
            })
          })
          assert.equal(new Set(results.map(z=>z[0])).size,18)
          let hits=0, worst=0, largest=-1
          for (const [j,missed,pressed,details] of results) {
            const actual=score.actual_K[j][law][term]
            const limit=Math.max(law ? 0.005 : 0.05, 0.1*Math.abs(actual))
            const power=model==='sparse'?'6':'5'
            const error=model==='transfer'?score.prior.errors_K[j][law][term]:forecast.predictions_K[power][j][law][term]-actual
            if (Math.abs(error)/limit>largest) {
              largest=Math.abs(error)/limit
              worst=j
            }
            assert.equal(missed,Math.abs(error)>limit)
            assert.equal(pressed,'true')
            const [i,r]=forecast.reserved[j]
            assert.ok(details.includes('Pose '+(i+1)+' at '+r+' Å'))
            const [x,y,az]=lock.orientations[i]
            for(const a of [Math.acos(x), Math.acos(y), az]) assert.ok(details.includes((a*180/Math.PI).toFixed(1)+'°'))
            for (const [label,x] of [['calculated',actual],['predicted',actual+error],['error',error],['limit',limit]])
              assert.ok(details.includes(label+' '+x.toFixed(6)+' K'))
            if(!missed)++hits
            ++cells
          }
          assert.ok((await page.innerText('#response-count')).startsWith(hits+' of 18'))
          await page.locator('#response-worst').click()
          assert.equal(await page.locator('#response-map [aria-pressed=true]').getAttribute('data-pose'),String(worst))
          assert.ok(await page.locator('#response').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
          if (process.argv[3] && term===2 && ((law===0&&model==='sparse')||(law===6&&model==='transfer')))
            await page.locator('#response').screenshot({path:resolve(process.argv[3],'response-'+width+'-'+model+'.png')})
          ++views
        }
      }
    }
  }
  assert.deepEqual(errors,[])
  assert.equal(sixViews,312)
  console.log(sixViews,'sixth-basis views,',sixViews*9,'pose errors and',sixGas?72:0,'paired gas comparisons')
  assert.equal(views,189)
  assert.equal(cells,3402)
  assert.equal(newMeans,126)
  assert.equal(radialViews,108)
  console.log(radialViews,'paired radial views and 18 conditional sensitivity tables')
  console.log('36 basis comparisons with 198 gas estimates and 33 three-SE intervals')
  console.log(newMeans,'angular means,',newMeans,'polar comparisons and 21 collinear probe views')
  console.log('126 radius views across both baselines, all terms and bond laws, plus 18 integrand tables')
  console.log('63 sparse-mean views with 315 signed error comparisons and 63 prospective views')
  console.log('18 angular mesh views and 21 fixed-temperature counterfactuals')
  console.log(views,'response views and',cells,'pose comparisons at 320/390/1024 with zero external requests')
} finally {
  await browser.close()
}
