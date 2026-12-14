const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm');
const read=path=>fs.readFileSync(path,'utf8');
const data=path=>JSON.parse(read(path+'.json'));
const html=read('research.html');
for(const href of html.matchAll(/href="([^"]+)"/g)) {
  const link=href[1];
  if(!link.startsWith("https://")) assert(fs.existsSync(link),link);
}
const raw=html.split('<script>')[1].split('</script>')[0];
const nodes={};
for(const id of ['curve','metric','bars','caption','pair','model','groups','stats']){
  assert(html.includes('id='+id+'>') || html.includes('id='+id+' '),id);
  nodes[id]={value:({curve:'Tsurko',metric:'0',pair:'water'})[id] || ''};
}
const ctx={document:{getElementById:id=>nodes[id]}};
vm.runInNewContext(raw,ctx);
const heat=data('transport').summary,stress=data('stress');
let charts=0,columns=0,displays=0,groups=0;
for(const key of ['Tsurko','ideal','unifac']){
  for(let m=0;m<5;m++){
    nodes.curve.value=key; nodes.metric.value=String(m);ctx.draw();
    const lines=nodes.bars.innerHTML.split('<div class=line>').slice(1);
    assert.equal(lines.length,key==='Tsurko'||m===0?5:3);
    for(const [i,line] of lines.entries()){
      let values=[...line.matchAll(/<\/div>(\d+\.\d{2})<\/div>/g)].map(v=>Number(v[1]));
      assert.equal(values.length,2);
      const name=['locked','same','locked_single','revised','free_single'][i];
      const code=['selected','same_inventory','best_single','post_observed'][i];
      const expected=m===0?(i===4?null:stress[code][key]):heat[key][name].fine.map(b=>b[m-1]);
      for(let j=0;j<2;j++){
        if(expected)assert(Math.abs(values[j]-expected[j])<.005001);
        else assert(values[j]>0);
        columns++;
      }
    }
    charts++;
  }
}
const scores={...data('boil-metrics'),...data('ester-metrics')};
for(const [label,metrics] of Object.entries(scores)){
  nodes.pair.value=label;ctx.choose();
  for(const [key,row] of Object.entries(metrics)){
    nodes.model.value=key;ctx.score();
    const text=nodes.stats.textContent;
    assert(text.includes(row.mae.toFixed(3)) && text.includes(row.max_abs.toFixed(2)) && text.includes(row.in_expanded_U+' of '+row.n));
    for(const [x,r] of Object.entries(row.by_x)){
      const t=nodes.groups.innerHTML;
      assert(t.includes([x,r.n,r.mae.toFixed(3),r.bias.toFixed(3)].join('</td><td>')));
      groups++;
    }
    displays++;
  }
}
assert(!html.includes('NaN')&&!html.includes('undefined'));
console.log(charts,'thermal displays,',columns,'bars,',displays,'boiling displays,',groups,'composition rows and local links OK')
