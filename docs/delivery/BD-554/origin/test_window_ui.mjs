// Compare the offline finite-range view to the archived numerical studies.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const { chromium } = createRequire(resolve('web/package.json'))('playwright-core')
const read = key => JSON.parse(readFileSync(new URL('./diagnostics/H2.window-'+key+'.json', import.meta.url)))
const score = read('score'), noise = read('noise'), anchor = read('anchor')
const orientation=read('orient')
const drivers=read('drivers')
const blend=read('blend')
const nl=x=>(x*1e6).toFixed(2).replace('-','−')
const signed=x=>(x>0?'+':'')+nl(x)
const fmt = x => (x!==0 && Math.abs(x)<1e-6?x.toExponential(2):x.toFixed(6)).replaceAll('-', '−')
const browser = await chromium.launch({ headless:true, args:['--disable-gpu','--renderer-process-limit=2'] })
try {
  const page = await browser.newPage()
  const errors = []
  page.on('pageerror', err => errors.push(err.message))
  page.on('request', r => { if (!r.url().startsWith('file:')) errors.push(r.url()) })
  await page.goto(pathToFileURL(process.argv[2]).href+'#exterior')
  await page.locator('#exterior a[href="#quantum-range"]').click()
  await page.waitForURL('**#quantum-range')
  const panel = page.locator('#quantum-range')
  const buttons = panel.getByRole('button')
  assert.equal(await buttons.count(),6)
  assert.equal(await buttons.nth(4).getAttribute('aria-pressed'),'true')
  const toggles=panel.locator('#qr-drivers').getByRole('checkbox')
  assert.equal(await toggles.count(),5)
  const intervals=panel.locator('#qr-blend')
  const gaps=intervals.getByRole('checkbox')
  assert.equal(await gaps.count(),7)
  assert.ok((await intervals.innerText()).includes('prediction failed'))
  for(let j=0;j<7;j++){
    const label=blend.knots_A.slice(j,j+2).map(x=>x.toFixed(2)).join('–')
    assert.equal(await intervals.getByRole('checkbox',{name:label,exact:true}).isChecked(),j===6)
  }
  const before=await intervals.locator('#qr-local').innerText()
  assert.ok(before.includes('Unresolved'))
  await gaps.last().focus()
  await page.keyboard.press('Space')
  assert.ok(!await gaps.last().isChecked())
  assert.ok(!(await intervals.locator('#qr-local').innerText()).includes('Unresolved'))
  await page.keyboard.press('Space')
  assert.equal(await intervals.locator('#qr-local').innerText(),before)
  const temp=intervals.getByRole('combobox',{name:'Gas temperature'})
  assert.equal(await temp.inputValue(),'300')
  await temp.selectOption('250')
  assert.equal(await buttons.nth(3).getAttribute('aria-pressed'),'true')
  const composite=intervals.locator('#qr-local div').last()
  assert.equal(await composite.getAttribute('class'),'tail')
  await gaps.last().uncheck()
  await gaps.first().check()
  assert.equal(await composite.getAttribute('class'),'inner')
  await gaps.first().uncheck()
  await gaps.last().check()
  await temp.selectOption('300')
  assert.equal(await intervals.locator('#qr-local').innerText(),before)
  const initial=await panel.locator('#qr-compare').innerText()
  assert.ok(initial.includes('Inner flank dominates')&&initial.includes('Tail dominates'))
  const mp2=panel.getByRole('checkbox',{name:'MP2 correlation'})
  await mp2.focus()
  await page.keyboard.press('Space')
  assert.ok(!(await mp2.isChecked()))
  assert.ok(!(await panel.locator('#qr-compare').innerText()).includes('Inner flank dominates'))
  await page.keyboard.press('Space')
  assert.equal(await panel.locator('#qr-compare').innerText(),initial)
  await panel.locator('summary').focus()
  await page.keyboard.press('Enter')
  assert.ok(await panel.locator('#qr-methods').isVisible())
  const rule=panel.getByRole('combobox',{name:'Interpolation',exact:true})
  const model=panel.getByRole('combobox',{name:'Reference surface'})
  let views=0, unresolved=0, witnesses=0, mixtures=0, settings=0
  for (const width of [320,390,1024]) {
    await page.setViewportSize({width,height:960})
    for (const m of ['native','transfer']) {
      await model.selectOption(m)
      for (const k of ['scaled','linear']) {
        await rule.selectOption(k)
        const results=score.rows.map(r=>r[m][k].scenarios.signed)
        const scale=Math.max(...results.map(r=>Math.abs(r.quantum.outer_minus_inner.mean)))
        for (const [i,row] of results.entries()) {
          const button=buttons.nth(i)
          await button.focus()
          await page.keyboard.press(i%2?'Space':'Enter')
          const state=await panel.evaluate(root=>{
            const node=id=>root.querySelector('#qr-'+id)
            const rows=id=>[...node(id).rows].map(r=>[...r.cells].slice(1).map(c=>c.innerText))
            const pressed=node('plot').querySelectorAll('[aria-pressed=true]')
            const current=pressed[0],bar=current.querySelector('b')
            function luminance(rgb) {
              const [r,g,b]=rgb.match(/\d+/g).slice(0,3).map(Number).map(v=>v/255)
                .map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4)
              return .2126*r+.7152*g+.0722*b
            }
            const contrast=[...node('plot').querySelectorAll('button')].map(button=>{
              const style=getComputedStyle(button)
              const bg=luminance(style.backgroundColor),fg=luminance(style.color)
              return (Math.max(bg,fg)+.05)/(Math.min(bg,fg)+.05)
            })
            return {
              contrast, buttonHeight:current.clientHeight,
              selected:pressed.length,title:current.getAttribute('aria-label'),label:current.innerText,
              width:parseFloat(bar.style.width),left:parseFloat(bar.style.left),
              status:node('order').innerText,alternate:node('other').innerText,
              table:rows('rows'),raw:rows('methods'),caption:node('caption-bands').textContent,
              change:node('change').innerText,explanation:node('explanation').innerText,
              angleCaption:node('angle-caption').innerText,smooth:node('smooth').innerText,
              reduced:node('reduced').innerText,angleNote:node('orient').innerText,
              shifts:[...node('angles').children].map(item=>{
                const line=item.querySelector('b')
                return {left:parseFloat(line.style.left),width:parseFloat(line.style.width),
                  number:item.lastChild.innerText, track:line.parentNode.clientWidth}
              }),
              flows:[...node('flows').querySelectorAll('span')].map(x=>x.textContent),
              overflow:[root,...root.querySelectorAll('table,button,select,figure,p,details,div')]
                .filter(el=>el.scrollWidth>el.clientWidth+1).map(el=>[el.id,el.scrollWidth,el.clientWidth])
            }
          })
          assert.deepEqual(state.overflow,[],JSON.stringify({width,m,k,i,overflow:state.overflow}))
          assert.ok(Math.min(...state.contrast)>=4.5)
          assert.ok(state.buttonHeight>=42)
          const q=row.quantum, diff=q.outer_minus_inner, t=score.rows[i].T_K+' K'
          assert.equal(await temp.inputValue(),String(score.rows[i].T_K))
          const stats=noise.rows[i][m][k].controlled, audit=anchor.rows[i][m][k]
          const angular=orientation.rows[i][m][k]
          assert.ok(state.angleCaption.includes(t))
          assert.ok(state.angleNote.includes('19 of 120'))
          if(m==='native' && k==='scaled'){
            const choices=await intervals.evaluate(root=>{
              const boxes=[...root.querySelectorAll('input')]
              const select=mask=>boxes.forEach((box,j)=>{if(box.checked!==!!(mask&(1<<j)))box.click()})
              const points=[]
              for(let mask=0;mask<128;mask++){
                select(mask)
                points.push({
                  title:root.querySelector('#qr-gap-caption').textContent,
                  fits:[root,...root.querySelectorAll('fieldset,label,div,p')].every(e=>e.scrollWidth<=e.clientWidth+1),
                  cases:[...root.querySelectorAll('#qr-local div')].map(node=>[
                    node.className,...[...node.childNodes].map(n=>n.textContent)]),
                })
              }
              select(64)
              return points
            })
            for(const [mask,a] of choices.entries()){
              assert.ok(a.fits,JSON.stringify({width,i,mask}))
              assert.ok(a.title.includes(t))
              for(const [j,key] of ['native','transfer'].entries()){
                const e=blend.rows[i][key].envelope,c=e.joint
                const [mean,se,cost]=[e.mean[mask],e.SE[mask],e.node_cost[mask]]
                const step=e.step[mask]+e.node_step_cost[mask]+1e-12
                const unknown=Math.abs(mean)-3*se-cost<=1e-12 || step>.001
                assert.deepEqual(a.cases[j],[
                  unknown?'uncertain':mean>0?'inner':'tail',j===0?'36 orbitals':'Larger composite',
                  signed(mean)+' ± '+nl(se),unknown?'Unresolved':mean>0?'Inner flank dominates':'Tail dominates',
                  'Energy allowance '+nl(cost)+' · Step check '+nl(step)+' of 1000.00',
                  c.tail+' tail · '+c.inner+' inner · '+c.unresolved+' unresolved',
                ])
              }
              settings++
            }
            if(process.argv[3] && i===4)
              await intervals.screenshot({path:resolve(process.argv[3],'blend-'+width+'.png')})
          }
          if(m==='native'){
            const choices=await panel.locator('#qr-drivers').evaluate(root=>{
              const boxes=[...root.querySelectorAll('input')]
              const select=mask=>boxes.forEach((box,j)=>{if(box.checked!==!!(mask&(1<<j)))box.click()})
              const title=root.querySelector('#qr-swap-title').innerText
              const points=[]
              for(let mask=0;mask<32;mask++){
                select(mask)
                const rows=[...root.querySelectorAll('tbody tr')]
                points.push({
                  title, caption:root.querySelector('#qr-pick').textContent,
                  enabled:rows.map(r=>r.classList.contains('picked')),
                  effects:rows.map(r=>[r.cells[1].innerText,r.cells[2].innerText]),
                  total:root.querySelector('tfoot td').innerText,
                  cases:[...root.querySelectorAll('#qr-compare div')].map(node=>[
                    node.querySelector('span').textContent,node.className,node.lastChild.textContent]),
                  fits:[root,...root.querySelectorAll('table,div,td,th,label')].every(e=>e.scrollWidth<=e.clientWidth+1),
                })
              }
              select(26)
              return points
            })
            const ref=drivers.rows[i][k]
            for(const [mask,a] of choices.entries()){
              assert.ok(a.fits, JSON.stringify({width,k,i,mask}))
              assert.ok(a.title.includes(t)&&a.title.includes(k==='scaled'?'Scale by r⁶':'Straight lines'))
              assert.ok(a.caption.includes(mask===31?'Larger composite':mask===0?'36 orbitals':
                mask.toString(2).split('1').length-1+' of 5'))
              assert.equal(a.total,signed(ref.change.outer_minus_inner.mean))
              for(const [j,name] of Object.keys(drivers.terms).entries()){
                const v=ref.terms[name],bit=drivers.terms[name]
                assert.equal(a.enabled[j],!!(mask&bit))
                assert.deepEqual(a.effects[j],[signed(v.contribution.outer_minus_inner.mean),
                  signed(v.marginals[String(mask&~bit)].mean)])
              }
              for(const [j,key] of ['scaled','linear'].entries()){
                const v=drivers.rows[i][key].orderings[mask]
                const unknown=Math.abs(v.mean)<=3*v.SE||!v.last.within
                assert.deepEqual(a.cases[j],[signed(v.mean)+' ± '+nl(v.SE),
                  unknown?'uncertain':v.mean>0?'inner':'tail',
                  unknown?'Unresolved':v.mean>0?'Inner flank dominates':'Tail dominates'])
              }
              mixtures++
            }
          }
          assert.equal(state.shifts.length,3)
          for(const [j,key] of ['CI','IC','II'].entries()){
            const s=state.shifts[j],v=angular.variants[key].shift.outer_minus_inner
            assert.ok(s.track>70)
            assert.equal(s.number,nl(v.mean)+' ± '+nl(v.SE))
            assert.ok(s.left>=0 && s.width>0 && s.left+s.width<=100)
            assert.ok(Math.abs(s.left+s.width/2-100*(5+v.mean*1e6)/75)<0.001)
            assert.ok(Math.abs(s.width-100*v.SE*6e6/75)<0.001)
          }
          for(const [key,prose] of [['II',state.smooth],['PP',state.reduced]]){
            const v=angular.variants[key].estimate.outer_minus_inner
            assert.ok(prose.includes(fmt(v.mean)+' ± '+fmt(v.SE)))
            if(key==='II')assert.equal(prose.includes('unresolved'),Math.abs(v.mean)<=3*v.SE)
          }
          assert.ok(state.smooth.includes(nl(angular.interaction.outer_minus_inner.mean)))
          const other=score.rows[i][m==='native'?'transfer':'native'][k].scenarios.signed.quantum
          const unknown=stats.status!=='retained'
          const label=unknown?'unresolved':diff.mean<0?'tail matters more':'inner flank matters more'
          assert.equal(state.selected,1)
          assert.ok(state.title.startsWith(t) && state.title.includes(label))
          assert.ok(state.label.includes(fmt(diff.mean)))
          assert.equal(state.label.includes('?'),unknown)
          assert.ok(Math.abs(state.width-50*Math.abs(diff.mean)/scale)<0.001)
          assert.ok(Math.abs(state.left-50-Math.min(0,50*diff.mean/scale))<0.001)
          assert.ok(state.status.includes(label))
          assert.ok(state.status.includes(fmt(diff.mean)+' ± '+fmt(diff.SE)))
          if (unknown) {
            unresolved++
            assert.ok(state.status.includes('even before varying'))
          } else assert.ok(state.status.includes(fmt(Math.floor(stats.lower_margin*1e6)/1e6)))
          for (const name of ['outer_minus_inner','inner','outer'])
            assert.ok(state.alternate.includes(fmt(other[name].mean)))
          assert.ok(state.caption.includes(t))
          assert.deepEqual(state.table,['inner','window','near','far','total'].map(name=>
            [row.classical[name],q[name].mean,q[name].SE].map(fmt)))
          for (const [j,band] of ['inner','window','near','far','total'].entries())
            if (q[band].SE>0) assert.ok(Number(state.table[j][2].replaceAll('−','-'))>0)
          assert.ok(state.change.includes(fmt(q.quantum_minus_classical.mean)))
          assert.deepEqual(state.raw,['direct','first','cyclic'].map(name=>[audit[name].mean,audit[name].SE].map(fmt)))
          assert.deepEqual(state.flows,Object.values(audit.flows).map(x=>fmt(x.mean)))
          assert.equal(state.explanation.includes('opposite'),audit.direct.mean*audit.cyclic.mean<0)
          assert.equal(state.explanation.includes('input errors'),Boolean(audit.substitution))
          if (audit.substitution) witnesses++
          views++
          if (process.argv[3] && m==='transfer' && k==='scaled' && i===4)
            await panel.screenshot({path:resolve(process.argv[3],'window-'+width+'.png')})
          if (process.argv[3] && m==='native' && k==='scaled' && i===4)
            await panel.locator('#qr-drivers').screenshot({path:resolve(process.argv[3],'swap-'+width+'.png')})
        }
      }
    }
  }
  assert.deepEqual([views,unresolved,witnesses],[72,3,6])
  assert.equal(mixtures,1152)
  assert.equal(settings,2304)
  console.log(settings+' local interval settings on both references, including energy and step allowances')
  console.log(mixtures+' mixed references, both interpolation results and all five local shifts')
  assert.deepEqual(errors,[])
  console.log(views+' quantum views, '+unresolved+' unresolved, '+witnesses+' direct substitutions, '+views*3+' angular shifts, offline')
} finally {
  await browser.close()
}
