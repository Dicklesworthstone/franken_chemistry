const fs = require('node:fs'),assert=require('node:assert/strict'),vm=require('node:vm');
const read=f=>fs.readFileSync(f,'utf8');
const html=read('coating-study.html');
for(const match of html.matchAll(/href="([^"]+)"/g)){
 const link=match[1];
 if(!link.startsWith('https://'))assert(fs.existsSync(link),link);
}
const dataset=JSON.parse(read('dwell.json')).cases;
const script=html.split('<script>')[1].split('</script>')[0];
let el={};
for(let key of ['scenario','loss','status','plot','message']){
 assert(html.includes('id="'+key+'"'));
 el[key]={value:key==='scenario'?'candidate':'0'};
}
const ctx={document:{getElementById:k=>el[k]}};
vm.runInNewContext(script,ctx);
let count=0,points=0;
for(const [k,obj] of Object.entries(dataset)){
 assert(html.includes('value="'+k+'"'));
 el.scenario.value=k;
 for(const [j,row] of obj.rows.entries()){
  el.loss.value=String(j);el.loss.onchange();
  const plot=el.plot.innerHTML,status=el.status.innerHTML;
  assert(plot.startsWith('<svg')&&plot.endsWith('</svg>')&&!/NaN|undefined|Infinity/.test(plot+status));
  assert(status.includes((100*row.hold_mass).toFixed(1)+'%')&&status.includes(row.outer_min>1?'Yes':'No'));
  assert.equal((plot.match(/<circle/g)||[]).length,row.events.length);
  for(const t of row.events)assert(status.includes(((t-252)/60).toFixed(1)));
  const lines=[...plot.matchAll(/points="([^"]+)"/g)];
  assert.equal(lines.length,3);
  const ii=[...new Set([...obj.ts.map((v,i)=>i).filter(i=>i%2===0),obj.ts.length-1,...obj.knots.map(t=>obj.ts.indexOf(t))])].sort((a,b)=>a-b);
  for(const [idx,line] of lines.entries()){
   const coords=line[1].split(' ');
   assert.equal(coords.length,ii.length);
   for(let i=0;i<ii.length;i++){
    const [x,y]=coords[i].split(',').map(Number),j=ii[i];
    const actual=idx===0?obj.body[j]:idx===1?obj.inner[j]:obj.plate[j];
    const target=idx===2?376-(actual-25)*.79:38+230*(1.6-actual*(1-row.loss))/.8;
    assert(Math.abs(y-target)<.006 && Math.abs(x-(60+((obj.ts[j]-252)/60+5)*7.62))<.006);
    assert(y>=33&&y<=377&&x>=60&&x<=795);points++;
   }
  }
  count++;
 }
}
console.log(count+' control combinations, '+points+' plotted points, all event times and local HTML links OK');
