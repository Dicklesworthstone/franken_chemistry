const fs=require("node:fs"), assert=require("node:assert/strict"),vm=require("node:vm");
const html=fs.readFileSync('research.html','utf8');
const js=html.split('<script>')[1].split('</script>')[0];
const nodes={};for (const m of html.matchAll(/ id="(.*?)"/g)) nodes[m[1]]={value:20,addEventListener:function(n,callback){this[n]=callback}};
const ctx=vm.createContext({document:{getElementById:id=>nodes[id]}});
vm.runInContext(js,ctx);
for (let k=0;k<=40;k++){
 nodes.ratio.value=k;nodes.ratio.input();
 assert.equal(nodes.fraction.textContent,(k*2.5).toFixed(1)+'%');
 assert.equal((nodes.curve.innerHTML.match(/polyline/g)||[]).length,3);
 const vals=[...nodes.ingredients.innerHTML.matchAll(/<b>([.0-9]+) g/g)].map(r=>Number(r[1]));
 assert.equal(vals.length,3);assert(Math.abs(vals.reduce((a,b)=>a+b)-100)<.02);
 assert(!/undefined|NaN|Infinity/.test(JSON.stringify(nodes)));
}
for(let k=0;k<4;k++){
 ctx.show(k);
 assert.equal((nodes.bars.innerHTML.match(/class="bench"/g)||[]).length,[5,4,4,4][k]);
 assert(!/undefined|NaN|Infinity/.test(JSON.stringify(nodes)));
}
console.log('41 slider positions and 4 comparison tabs passed JS checks');
