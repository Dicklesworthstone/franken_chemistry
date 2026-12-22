// Compare the offline page against all five exterior energy groups and every classical band.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
const read = key => JSON.parse(readFileSync(new URL('./diagnostics/H2.exterior-'+key+'.json', import.meta.url)))
const score = read('score'), gas = read('gas'), stress = read('grid'), omit = read('omit')
const paired = read('paired'), ranks = read('rank'), inputs = read('inputs')
const precision = read('precision').leverage
const contrast = read('contrast'), angular = read('angles')
const fmt=x=>x!==0 && Math.abs(x)<1e-4 ? x.toExponential(2) : x.toFixed(5)
const browser=await chromium.launch({headless:true,args:['--disable-gpu','--renderer-process-limit=2']})
try {
  const page=await browser.newPage()
  const errors=[]
  page.on('pageerror',err=>errors.push(err.message))
  page.on('request',request=>{if(!request.url().startsWith('file:'))errors.push(request.url())})
  await page.goto(pathToFileURL(process.argv[2]).href+'#gas-range')
  const panel=page.locator('#exterior')
  const ids=await page.locator('[id]').evaluateAll(nodes=>nodes.map(x=>x.id))
  assert.equal(new Set(ids).size,ids.length)
  const radius=panel.locator('#edge-radius'),temp=panel.locator('#edge-temp')
  const model=panel.locator('#edge-model'),method=panel.locator('#edge-rule')
  const subset=panel.getByRole('combobox',{name:'Poses to repeat'})
  let energies=0,views=0,shifts=0,scenarios=0,mixes=0
  await page.locator('a[href="#exterior"]').click()
  await page.waitForURL('**#exterior')
  assert.ok(await panel.isVisible())
  for(const toggle of await panel.locator('summary').all()){
    await toggle.focus()
    await page.keyboard.press('Enter')
    assert.ok(await toggle.evaluate(node=>node.parentElement.open))
  }
  const ordered=[...score.radii].sort((a,b)=>a.r_A-b.r_A)
  const summary=await panel.locator('#edge-summary').innerText()
  assert.ok(summary.includes(score.passed?'passed the full test':'missed the full test'))
  assert.ok(summary.includes('13 of 15'))
  assert.ok((await panel.innerText()).includes('Both original phase forecasts still miss'))
  const direct=contrast.coefficients
  const message=await panel.locator('#edge-transfer').innerText()
  for(const n of [direct.signed,direct.low,direct.high])assert.ok(message.includes(n.toFixed(3)))
  assert.equal(message.includes('could still meet both'),direct.two_mean_bands_always_overlap)
  assert.ok((await panel.locator('#edge-flip').innerText()).includes('pose 7.'))
  const columns=await panel.locator('#edge-constants tr').evaluateAll(rows=>rows.map(tr=>[...tr.cells].map(c=>c.innerText)))
  assert.deepEqual(columns,direct.poses.map(p=>[String(p.pose),p.X.toFixed(2),p.Y.toFixed(2),
    p.difference.toFixed(2)+(p.sign==='unresolved'?' ?':'')]))
  const choice=panel.getByRole('combobox',{name:'Weights for this comparison'})
  const boundary=await panel.locator('#edge-bound').innerText()
  assert.ok(boundary.includes(angular.direct.joint[1].toFixed(3)))
  assert.ok(boundary.includes((angular.direct.first_contact_K*1e6).toFixed(3)))
  const nearest=String(angular.direct.witnesses[3])
  assert.equal(await choice.inputValue(),nearest)
  await choice.focus()
  await page.keyboard.press('e')
  assert.equal(await choice.inputValue(),String(angular.sparse_index))
  for(const width of [320,390,1024]){
    await page.setViewportSize({width,height:920})
    for(const [j,weights] of angular.weights.entries()){
      await choice.selectOption(String(j))
      const active=await panel.locator('#edge-angular').evaluate(node=>({
        message:node.querySelector('#edge-weighted').innerText,
        distribution:[...node.querySelectorAll('#edge-weights div')].map(div=>
          [div.textContent,parseFloat(div.querySelector('span').style.width),div.scrollWidth>div.clientWidth+1]),
        overflow:node.scrollWidth>node.clientWidth+1
      }))
      assert.equal(active.overflow,false,'weights overflow at '+width)
      assert.ok(active.message.includes('mean of r⁶D at 5.10 Å minus the mean at 6.70 Å'))
      assert.equal(active.distribution.length,9)
      for(const [k,v] of weights.entries()){
        const [label,shown,overflow]=active.distribution[k]
        assert.equal(label,(k+1)+' · '+(100*v).toFixed(1)+'%')
        assert.ok(Math.abs(shown-200*v)<.0001 && shown<=100)
        assert.equal(overflow,false,'weight overflow at '+[width,k])
      }
      for(const field of ['low','difference','high']){
        const estimate=direct.poses.reduce((s,p,k)=>s+p[field]*weights[k],0)
        assert.ok(active.message.includes(estimate.toFixed(3)))
      }
      mixes++
    }
    await choice.selectOption(nearest)
    for(const [i,r] of ordered.entries()){
      if(i===0 && width===320) {
        await radius.focus()
        await radius.press('2')
        if(await radius.inputValue()!=='2.40 Å')await radius.selectOption({index:0})
      } else await radius.selectOption({index:i})
      assert.equal(await radius.inputValue(),r.r_A.toFixed(2)+' Å')
      const shown=await panel.evaluate(el=>({
        poses:[...el.querySelectorAll('#edge-table tr')].map(row=>[row.classList.contains('anchor'),
          ...[...row.cells].filter(cell=>!cell.classList.contains('edge-angles')).map(cell=>cell.textContent)]),
        verdicts:[...el.querySelectorAll('#edge-criteria li')].map(node=>node.innerText.startsWith('Pass')),
        score:el.querySelector('#edge-score').innerText,
        sensitivity:el.querySelector('#edge-sensitivity').innerText,
        noise:el.querySelector('#edge-noise').innerText,
        fits:el.scrollWidth<=el.clientWidth+1 && el.getBoundingClientRect().right<=innerWidth+1,
      }))
      assert.deepEqual(shown.poses,r.rows.map(row=>[!row.new,row.pose+(row.new?'':' *'),
        row.new?fmt(row.forecast_K):'known',fmt(row.D_K),row.sign]))
      assert.deepEqual(shown.verdicts,['mae','maximum','mean','improvement','negative'].map(k=>r.tests[k]))
      assert.ok(shown.score.includes(r.passed?'passed':'missed'))
      for(const x of [r.mae_K,r.null_mae_K,r.mean_K])assert.ok(shown.score.includes(fmt(x)))
      assert.ok(shown.noise.includes(fmt(score.controls.noise_K)))
      const g=inputs.groups.find(x=>x.r_A===r.r_A)
      for(const value of [g.low,g.high])assert.ok(shown.sensitivity.includes(value.toFixed(2)))
      assert.equal(shown.noise.includes('three known'),r.count===6)
      assert.ok(shown.fits,'energy overflow at '+width)
      assert.equal(await panel.locator('#edge-precision').isVisible(),r.r_A===precision.target_A)
      if(r.r_A===precision.target_A){
        const [left,right]=angular.original.joint
        const span=right-left
        assert.ok((await panel.locator('#edge-precision').innerText()).includes('hypothetical repeats'))
        await subset.focus()
        // Native macOS select menus open on ArrowDown. Type a unique prefix instead.
        await subset.press('8')
        assert.equal(await subset.inputValue(),'8')
        const single=precision.scenarios.find(x=>x.repeat_poses.join()==='8')
        assert.ok((await panel.locator('#edge-effect').innerText()).includes(single.high.toFixed(3)))
        for(const [j,choice] of precision.scenarios.entries()){
          await subset.selectOption({index:j})
          assert.equal(await subset.inputValue(),choice.repeat_poses.join(' + ')||'None')
          const result=await panel.locator('#edge-precision').evaluate(node=>{
            const bar=node.querySelector('#edge-range span')
            return {
              left:parseFloat(bar.style.left),length:parseFloat(bar.style.width),
              cutoff:parseFloat(node.querySelector('#edge-range i').style.left),
              text:node.querySelector('#edge-effect').innerText,
              mixedLeft:parseFloat(node.querySelector('#edge-mixed span').style.left),
              mixedLength:parseFloat(node.querySelector('#edge-mixed span').style.width),
              mixedCutoff:parseFloat(node.querySelector('#edge-mixed i').style.left),
              mixed:node.querySelector('#edge-mixed-effect').innerText,
              contact:node.querySelector('#edge-contact').innerText,
              overflow:node.scrollWidth>node.clientWidth+1 || node.getBoundingClientRect().right>innerWidth+1
            }
          })
          assert.equal(result.overflow,false,'repeat overflow at '+width)
          assert.ok(Math.abs(result.left-100*(choice.low-left)/span)<.0001)
          assert.ok(Math.abs(result.length-100*(choice.high-choice.low)/span)<.0001)
          assert.ok(Math.abs(result.cutoff-100*(-30-left)/span)<.0001)
          assert.ok(result.text.includes(choice.low.toFixed(3)+' to '+choice.high.toFixed(3)))
          assert.equal(result.text.includes('whole range falls below'),choice.high < -30)
          assert.equal(result.text.includes('crosses the cutoff'),choice.high >= -30)
          const shift=g.high-choice.high
          const low=left+shift,high=right-shift
          assert.ok(Math.abs(result.mixedLeft-100*shift/span)<.0001)
          assert.ok(Math.abs(result.mixedLength-100*(high-low)/span)<.0001)
          assert.equal(result.cutoff,result.mixedCutoff)
          assert.ok(result.mixed.includes(low.toFixed(3)+' to '+high.toFixed(3)))
          assert.equal(result.mixed.includes('whole range falls below'),high < -30)
          assert.equal(result.mixed.includes('crosses the cutoff'),high >= -30)
          if(high < -30){
            const threshold=(-30-high)*980/shift
            assert.ok(result.contact.includes(threshold.toFixed(1)+' µK'))
          }else{
            assert.ok(result.contact.includes(choice.below_limit?'Changing the weights':'Even the original weights'))
          }
          assert.equal(await panel.locator('#edge-score').innerText(),shown.score)
          scenarios++
        }
        await subset.selectOption('2 + 5')
        assert.ok((await panel.locator('#edge-contact').innerText()).includes('241.4 µK'))
      }
      energies++
    }
    for(const key of ['native','transfer']) for(const rule of ['scaled','linear']){
      await model.selectOption(key)
      await method.selectOption(rule)
      for(const [i,row] of gas.rows.entries()){
        await temp.selectOption(row.T_K+' K')
        const bands=row[key][rule].bands, dz=stress.rows[i][key], trial=omit.rows[i][key]
        const displayed=await panel.evaluate(el=>{
          const rows=id=>[...el.querySelectorAll('#'+id+' tr')].map(tr=>[...tr.cells].map(cell=>cell.innerText))
          const blocks=[...el.querySelectorAll('#edge-intervals div')]
          const text=id=>el.querySelector('#'+id).innerText
          return {
            heading:text('edge-title'),summary:text('edge-balance'),window:text('edge-window'),carry:text('edge-carry'),
            envelope:text('edge-envelope'),
            worst:text('edge-worst'),remaining:text('edge-remaining'),risk:text('edge-caution'),
            cells:rows('edge-orientations'),removals:rows('edge-removals'),errors:rows('edge-errors'),
            paired:rows('edge-pairs'),rank:text('edge-rank'),steps:text('edge-example'),
            blocks:blocks.map(div=>[div.querySelector('b').innerText,div.querySelector('small').innerText,
              ...['em','span'].flatMap(tag=>['left','width'].map(prop=>parseFloat(div.querySelector(tag).style[prop])))]),
            overflow:el.scrollWidth>el.clientWidth+1 ||
              [...el.querySelectorAll('table,select,figure')].some(n=>n.getBoundingClientRect().right>innerWidth+1)
          }
        })
        assert.equal(displayed.overflow,false,'overflow at '+[width,key,rule,row.T_K])
        const comparison=contrast.rows[i][key]
        const [lo,hi]=angular.rows[i][key][rule].joint
        assert.ok(displayed.envelope.includes(fmt(lo)+' to '+fmt(hi)))
        assert.ok(displayed.envelope.includes(row.T_K+' K'))
        assert.ok(displayed.envelope.includes(key==='native'?'36-orbital reference':'larger composite reference'))
        assert.ok(displayed.envelope.includes(rule==='scaled'?'scaling by r⁶':'straight lines'))
        assert.ok(displayed.envelope.includes(hi < -angular.guard?'tail contributes more':
          lo > angular.guard?'inner flank contributes more':'order remains uncertain'))
        assert.equal(await choice.inputValue(),nearest)
        assert.ok(displayed.carry.includes(row.T_K+' K'))
        for(const k of ['carried','interpolated','difference','low','high'])assert.ok(displayed.carry.includes(fmt(comparison[k])))
        for(const k of ['signed','low','high'])assert.ok(displayed.heading.includes(fmt(bands.covered[k])))
        assert.ok(displayed.heading.includes(row.T_K+' K'))
        assert.ok(displayed.summary.includes(fmt(bands.outer.signed)))
        assert.ok(displayed.summary.includes(gas.ordering_passed?'passed':'missed'))
        for(const k of ['sparse','completed'])assert.ok(displayed.window.includes(fmt(stress.rows[i].windows[key][rule][k])))
        const keys=['inner','window','near','far']
        const extent=Math.max(...keys.flatMap(k=>[Math.abs(bands[k].low),Math.abs(bands[k].high)]))
        for(const [j,k] of keys.entries()){
          const b=bands[k], [value,note,left,length,low,span]=displayed.blocks[j]
          assert.equal(value,fmt(b.signed))
          const range=fmt(b.low)===fmt(b.high)?v=>v.toFixed(8):fmt
          assert.equal(note,b.sign+' · '+range(b.low)+' to '+range(b.high))
          assert.ok(Math.abs(length-50*Math.abs(b.signed)/extent)<.0001)
          assert.ok(Math.abs(left-(50+Math.min(0,50*b.signed/extent)))<.0001)
          assert.ok(Math.abs(low-(50+50*b.low/extent))<.0001)
          assert.ok(Math.abs(span-50*(b.high-b.low)/extent)<.0001)
        }
        assert.deepEqual(displayed.cells,bands.inner.poses.map((_,j)=>[String(j+1),
          ...['inner','window','outer'].map(k=>fmt(bands[k].poses[j])+(bands[k].pose_signs[j]==='unresolved'?' ?':''))]))
        shifts+=27
        assert.deepEqual(displayed.errors,['scaled','linear'].map(k=>[k==='scaled'?'Scaled':'Linear',
          ...['estimate','signed_error','absolute_error'].map(v=>fmt(dz[k].covered[v]))]))
        assert.deepEqual(displayed.removals,trial[rule].omitted.map(x=>[x.omit_A.toFixed(2),fmt(x.signed),fmt(x.absolute),x.sign]))
        const same=paired.rows[i][key][rule],rank=ranks.rows[i][key][rule]
        assert.deepEqual(displayed.paired,same.omitted.map(x=>[x.omit_A.toFixed(2),fmt(x.low),fmt(x.high),x.sign]))
        assert.ok(displayed.rank.includes(rank.leader_A.toFixed(2)+' Å'))
        if(rank.verdict==='reversed'){
          const example=rank.trials.find(x=>x.target_A===rank.largest_gap_at_A)
          for(const r of [rank.leader_A,example.rival_A]){
            assert.ok(displayed.rank.includes(r.toFixed(2)+' Å'))
            assert.ok(displayed.rank.includes(fmt(example.changes[ranks.omitted_A.indexOf(r)])))
          }
          for(const [j,v] of example.offset_thresholds.entries()){
            const gap=ranks.radii_A[j].toFixed(2)+' Å'
            assert.equal(displayed.steps.includes(gap),v!==0)
            if(v)assert.ok(displayed.steps.includes((v>0?'raise':'lower')+' D at '+gap))
          }
        }else{
          assert.equal(displayed.steps,'')
          assert.equal(displayed.rank.includes('largest change'),rank.verdict==='separated')
        }
        assert.ok(displayed.worst.includes(trial[rule].largest_signed_at_A.toFixed(2)+' Å'))
        assert.ok(displayed.remaining.includes((100*trial.DZ_only.missing_net_fraction).toFixed(2)+'%'))
        assert.ok(displayed.risk.includes('27 new points'))
        views++
      }
    }
    await model.selectOption('native')
    await method.selectOption('scaled')
    await temp.selectOption('100 K')
    await radius.selectOption('6.70 Å')
    if(process.argv[3])await panel.screenshot({path:resolve(process.argv[3],'exterior-'+width+'.png')})
  }
  assert.deepEqual([energies,views,shifts,scenarios,mixes],[15,72,1944,24,48])
  assert.deepEqual(errors,[])
  console.log(mixes,'angular choices including the original weights and all fifteen extreme mixes')
  console.log(energies,'distance selections,',views,'band comparisons,',shifts,'weighted values,',scenarios,'repeat choices, no page errors or external requests')
} finally {
  await browser.close()
}
