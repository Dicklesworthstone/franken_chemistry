// Check the offline H₂ design against the archived reports, including every slider setting.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
const read = key => JSON.parse(readFileSync(new URL('./diagnostics/H2.tail-'+key+'.json', import.meta.url)))
const design=read('design'), data=read('resolution'), minimum=read('minimum')
const angles=JSON.parse(readFileSync(new URL('./diagnostics/H2.exterior-lock.json',import.meta.url))).orientations
const micro=x=>(x*1e6).toFixed(2).replace('-','−')
const contacts=[
  [data.single.column_contact_K,data.single.angular_contact_K],
  [minimum.planned.column.contact_K,minimum.planned.angular.contact_K],
  ...data.triplets.map(r=>[r.column.contact_K,r.angular.contact_K]),
  [data.poses[data.pose-1].fixed.contact_K,data.least_favorable.fixed.contact_K]
]
const browser=await chromium.launch({headless:true,args:['--disable-gpu','--renderer-process-limit=2']})
try {
  const page=await browser.newPage()
  const errors=[]
  page.on('pageerror',err=>errors.push(err.message))
  await page.route('**/*',route=>{
    const url=route.request().url()
    if (url.startsWith('file:')) return route.continue()
    errors.push(url)
    return route.abort()
  })
  await page.goto(pathToFileURL(process.argv[2]).href+'#qr-blend')
  assert.deepEqual(errors,[])
  await page.locator('#qr-blend a[href="#tail-design"]').click()
  await page.waitForURL('**#tail-design')
  const panel=page.locator('#tail-design')
  const pose=panel.getByRole('combobox',{name:'Molecular pose'})
  const zoom=panel.getByRole('checkbox',{name:'Zoom in on S and P'})
  const slider=panel.getByRole('slider',{name:'New error allowance'})
  assert.equal(await panel.count(),1)
  assert.equal(await pose.inputValue(),'1')
  assert.equal(await slider.inputValue(),'5')
  assert.equal(await zoom.isChecked(),false)
  const ids=await page.locator('[id]').evaluateAll(items=>items.map(el=>el.id))
  assert.equal(ids.length,new Set(ids).size)
  assert.match(await panel.locator('#td-miss').innerText(),/One of nine predictions failed/)
  const equal=await panel.locator('#td-equal').innerText()
  for (const item of [data.least_favorable,data.poses[3]]) assert.ok(equal.includes(micro(item.equal.contact_K)))
  assert.match(equal,/pose 8/)
  await slider.focus()
  await page.keyboard.press('ArrowRight')
  assert.equal(await slider.getAttribute('aria-valuetext'),'5.1 microkelvin')
  await page.keyboard.press('End')
  assert.match(await panel.locator('#td-verdict').innerText(),/everywhere/)
  await page.keyboard.press('Home')
  assert.match(await panel.locator('#td-verdict').innerText(),/the pair at 5.74 and 6.69 Å suffices/)
  await panel.getByRole('button',{name:'Set error to 5 µK'}).focus()
  await page.keyboard.press('Space')
  assert.equal(await slider.inputValue(),'5')
  assert.equal(await panel.locator('#td-counts').innerText(),
    '2 at pose 4. Use 5.74 and 6.69 Å. 3 for every mean. Use 5.11, 5.52 and 6.69 Å.')
  await panel.locator('summary').last().focus()
  await page.keyboard.press('Enter')
  const summary=await panel.locator('#td-grid').innerText()
  for (const expected of [minimum.sufficient_poses.join(', '),minimum.pairs_tested.toLocaleString('en-US'),
         minimum.grid.column.above.toLocaleString('en-US'),minimum.grid.column.best.r_A.join(' and '),
         micro(minimum.grid.column.best.contact_K)]) assert.ok(summary.includes(expected))
  await panel.locator('summary').first().focus()
  await page.keyboard.press('Enter')
  const history=await panel.locator('#td-history').evaluate(t=>[...t.rows].map(r=>[...r.cells].map(c=>c.innerText)))
  assert.deepEqual(history,design.history.map(r=>[r.r_A.toFixed(2),...['L','S','P'].map(k=>String(r.models[k].rejected_poses.length))]))
  let views=0,settings=0
  for (const width of [320,390,1024]){
    await page.setViewportSize({width,height:980})
    for (const close of [false,true]){
      await zoom.setChecked(close)
      for (let i=0;i<9;i++){
        await pose.selectOption(String(i+1))
        const [u,v,twist]=angles[i],degrees=x=>(x*180/Math.PI).toFixed(1)+'°'
        assert.equal(await panel.locator('#td-angle').innerText(),
          'Tilts '+degrees(Math.acos(u))+' and '+degrees(Math.acos(v))+' · Twist '+degrees(twist))
        const view=await panel.evaluate(section=>({
          ranges:[...section.querySelectorAll('#td-ranges>div')].map(row=>{
            const bar=row.querySelector('.track span')
            return [row.firstChild.textContent[0],row.children[1].innerText,parseFloat(bar.style.left),parseFloat(bar.style.width)]
          }),
          text:section.querySelector('#td-result').innerText,
          overflow:section.scrollWidth-section.clientWidth
        }))
        assert.ok(view.overflow<=1)
        const keys=close?['S','P']:['L','S','P']
        const expected=keys.map(key=>design.chosen.models[key].reported_range_K[i])
        const low=Math.min(...expected.flat()),high=Math.max(...expected.flat())
        assert.equal(view.ranges.length,keys.length)
        for (const [j,[a,b]] of expected.entries()){
          const [label,range,left,size]=view.ranges[j]
          assert.equal(label,keys[j])
          assert.equal(range,micro(a)+' to '+micro(b))
          assert.ok(Math.abs(left-100*(a-low)/(high-low))<0.001)
          assert.ok(Math.abs(size-100*(b-a)/(high-low))<0.001)
        }
        assert.ok(view.text.includes('Pose '+(i+1)+' · S and P overlap.'))
        assert.equal(view.text.includes('L is clear'),i<7)
        views++
      }
    }
    await zoom.focus()
    await page.keyboard.press('Space')
    assert.equal(await zoom.isChecked(),false)
    await pose.selectOption('1')
    assert.equal(await panel.locator('#td-value').evaluate(el=>getComputedStyle(el).whiteSpace),'nowrap')
    const rows=await panel.locator('#td-probes article').evaluateAll(items=>items.map(node=>({
      title:node.firstChild.textContent,
      bars:[...node.querySelectorAll('.track span')].map(e=>parseFloat(e.style.width)),
      captions:[...node.querySelectorAll('.reading>span')].map(e=>e.textContent)
    })))
    assert.deepEqual(rows.map(x=>x.title),['5.52 Å','5.74 · 6.69 Å','5.11 · 5.52 · 6.69 Å','5.20 · 5.52 · 6.60 Å','Every interior distance'])
    for (const [i,r] of rows.entries()){
      for(const j of [0,1]){
        const threshold=contacts[i][1-j]
        assert.equal(r.captions[j],(j?'Pose 4':'Mean')+' · '+micro(threshold)+' µK')
        assert.ok(Math.abs(r.bars[j]-threshold*5e6)<0.001)
      }
    }
    const results=await slider.evaluate(input=>{
      const root=input.closest('section'),box=root.querySelector('#td-probes')
      const states=[]
      for(let step=0;step<=200;step++){
        input.value=String(step/10)
        input.dispatchEvent(new Event('input',{bubbles:true}))
        states.push({
          value:root.querySelector('#td-value').value,
          text:[...box.querySelectorAll('b')].map(item=>item.textContent),
          left:[...box.querySelectorAll('i')].map(item=>parseFloat(item.style.left)),
          overflow:root.scrollWidth-root.clientWidth
        })
      }
      input.value='5'
      input.dispatchEvent(new Event('input',{bubbles:true}))
      return states
    })
    for(const [i,state] of results.entries()){
      assert.equal(state.value,(i/10).toFixed(1)+' µK')
      assert.deepEqual(state.text,contacts.flatMap(pair=>pair.slice().reverse().map(h=>h-i/1e7>data.pad_K/2?'Separate':'Overlap')))
      assert.equal(state.left.length,10)
      assert.ok(state.left.every(x=>Math.abs(x-i/2)<1e-5))
      assert.ok(state.overflow<=1)
      settings++
    }
    assert.match(await panel.locator('#td-verdict').innerText(),/only the set starting at 5.11 Å.*pose 4, the pair at 5.74 and 6.69 Å suffices/)
    if(process.argv[3])await panel.screenshot({path:resolve(process.argv[3],'tail-'+width+'.png')})
  }
  assert.deepEqual([views,settings],[54,603])
  assert.deepEqual(errors,[])
  console.log(views+' pose and zoom views, '+settings+' precision settings, '+settings*10+' decisions, 18 historical counts, offline')
} finally {
  await browser.close()
}
