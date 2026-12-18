import json
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from blends import mass_table
from score import load
from forecast import state
from compare import heos
m=mass_table(load()[0])
r=json.loads(Path('blends.json').read_bytes())["recipes"]
def measurement(x):
 s=state(x,300,m,p=100000)
 return [s["pr"],s["rho"],*heos(x)]
ref=measurement(r["center"]["x"])
series={}
for axis in ["speed","density"]:
 pts=[]
 for j in range(101):
  t=j/100
  x={k: r[axis+'-1']['x'][k]*(1-t)+t*r[axis+'1']['x'][k] for k in ("He","Ar","CO2")}
  vals=measurement(x)
  pts.append([*x.values(),*[100*(a/b-1) for a,b in zip(vals,ref)]])
 series[axis]=pts
data=json.dumps(series)
body="""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Gas controls · FrankenChemistry</title>
<style>*{box-sizing:border-box}body{background:#f5f4ef;color:#122e34;font:16px/1.48 system-ui;margin:0 auto;padding:4vw;max-width:1140px}h1,h2{font-family:Georgia,serif;font-weight:400;line-height:1.1}h1{font-size:clamp(34px,5vw,58px);margin:20px 0}h2{font-size:27px}small{font:600 12px monospace;letter-spacing:.1em}p{max-width:76ch}section{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(340px,100%),1fr));gap:20px}article{background:#fffefa;padding:21px;border:1px solid #ced8d3;border-radius:10px}svg{width:100%;font:13px system-ui;fill:#243b46}button{font:inherit;border:1px solid #077165;color:#065d54;background:#fffefa;padding:.45em .8em;cursor:pointer;border-radius:6px;margin:.25em}button[aria-pressed=true]{background:#09665f;color:white}input{width:100%;accent-color:#09665f}table{border-collapse:collapse;width:100%;font-variant-numeric:tabular-nums}td,th{text-align:right;padding:7px 0;border-bottom:1px solid #ced8d3}td:first-child,th:first-child{text-align:left}#formula{color:#095b50;font-weight:650}footer{padding:16px 0;border-top:2px solid #095b50;margin-top:24px}a{color:#095b50}.note{font-size:14px;color:#4b6062}label{display:block;padding:18px 0 4px;font-weight:650}</style>
<small>FRANKENCHEMISTRY &nbsp; / &nbsp; GAS MIXTURES &nbsp; / &nbsp; MODEL ESTIMATES</small>
<h1>Changing one signal at a time</h1><p>Could a density meter mistake a change in sound speed for a change in density? Two pairs of gas blends let us test those responses separately. Both pairs meet at the same center composition.</p>
<section><article><small>300 K &nbsp;·&nbsp; 100 kPa &nbsp;·&nbsp; MOLE BASIS</small><h2>Choose a pair of blends</h2>
<button id="speed" aria-pressed="true">Hold sound speed</button><button id="density" aria-pressed="false">Hold density</button>
<label for="share">Share of the CO₂-rich endpoint <span id="value"></span></label><input id="share" type="range" min="0" max="100" value="100"><div id="formula"></div>
<h2>Change from the center</h2><table><thead><tr><th>Model</th><th>Sound speed</th><th>Density</th></tr></thead><tbody id="changes"></tbody></table>
<p class="note">PR uses molecular vibrations and Peng–Robinson pressure corrections. HEOS is a separate Helmholtz model. These are predictions at equilibrium. No sample of these blends was measured.</p></article>
<article><small>RELATIVE CHANGE &nbsp; / &nbsp; PERCENT</small>
<svg viewBox="0 0 460 370" id="chart" role="img" aria-label="Predicted density versus sound speed changes across both families of blends"></svg>
<div><b style="color:#04685e">● PR</b> &nbsp; <b style="color:#b24526">● HEOS</b> &nbsp; <span class="note">Dots mark your selected mixture.</span></div>
<p class="note">The grey cross shows the ±0.10% tolerances. The goal is to move far along one direction and very little along the other.</p></article></section>
<footer><h2>What the hidden experiments established</h2><p>The original model predicted 146 of 149 <a href="https://trc.nist.gov/ThermoML/10.1016/j.jct.2016.03.036.html">argon–CO₂ sound speeds</a> within 2%. It missed that tolerance for all 211 <a href="https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00720.html">compressed nitrogen and air observations</a>. The ternary controls shown here were designed afterward. Their 0.10% requirement still needs an independent experiment.</p></footer>
<script>
const d=DATASET, el=id=>document.getElementById(id), X=x=>245+x*87,Y=y=>165-y*130
let which='speed'
function render(){
 const k=Number(el('share').value),r=d[which][k],fmt=v=>v.toFixed(4)+'%'
 el('value').textContent=k+'%'
 el('formula').textContent=['He','Ar','CO₂'].map((name,i)=>name+' '+fmt(100*r[i])).join('   ·   ')
 el('changes').innerHTML=['PR','HEOS'].map((name,i)=>'<tr><td>'+name+'</td><td>'+fmt(r[3+2*i])+'</td><td>'+fmt(r[4+2*i])+'</td></tr>').join('')
 let a='<rect x="236.3" y="20" width="17.4" height="290" fill="#e4e6e2"/><rect x="55" y="152" width="380" height="26" fill="#e4e6e2"/>'
 for(let i=-2;i<=2;i++){
  let x=X(i),y=Y(i/2)
  a+='<path stroke="#b4bfba" d="M'+x+' 22 V310 M55 '+y+' H435"/><text x="'+x+'" y="328" text-anchor="middle">'+i+'</text><text x="48" y="'+(y+4)+'" text-anchor="end">'+i/2+'</text>'
 }
 for(let i of [3,5]) {
  let c=i===3?'#04685e':'#b24526'
  for(let axis of ['speed','density']) a+='<polyline fill="none" stroke="'+c+'" stroke-width="2" opacity="'+(which===axis?1:.34)+'" points="'+d[axis].map(v=>X(v[i+1])+','+Y(v[i])).join(' ')+'"/>'
  a+='<circle cx="'+X(r[i+1])+'" cy="'+Y(r[i])+'" r="'+(i===3?7:4)+'" fill="'+c+'" stroke="white"/>'
 }
 el('chart').innerHTML=a+'<text x="245" y="356" text-anchor="middle">Density change (%)</text><text transform="translate(13 165)rotate(-90)" text-anchor="middle">Sound speed change (%)</text>'
}
for(let key of ['speed','density']) el(key).onclick=()=>{which=key;for(let id of ['speed','density'])el(id).setAttribute('aria-pressed',String(which===id));render()}
el('share').oninput=render;render()
</script></html>"""
with open('explorer.html','x') as out:out.write(body.replace('DATASET',data))
