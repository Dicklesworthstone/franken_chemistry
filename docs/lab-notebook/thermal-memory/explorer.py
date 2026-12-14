"""Render a self-contained, offline reader using only model predictions and aggregate diagnostics."""
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from routes import sensitivity, verified, FIRST

PAGE = """<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Can a blend remember mixing? · FrankenChemistry</title>
<style>
*{box-sizing:border-box} body{margin:0;background:#f6f5ef;color:#18343a;font:16px/1.5 system-ui,sans-serif}
main{max-width:1050px;margin:auto;padding:32px 4%}b,output,h1,h2{line-height:1.15}
header{letter-spacing:.16em;font-size:12px;text-transform:uppercase;font-weight:750;color:#22635f}
h1{font:normal clamp(34px,5.6vw,58px)/1.08 Georgia,serif;letter-spacing:-.03em;margin:18px 0}
p{max-width:76ch;margin:12px 0}section{display:grid;grid-template-columns:1fr 2.2fr;
background:white;border:1px solid #d4dfd9;border-radius:14px;overflow:hidden;margin:26px 0}
aside{padding:22px;background:#e3eeea}label{font-size:14px;display:block}output{display:block;
font-weight:650;font-variant-numeric:tabular-nums;font-size:28px;margin-top:4px}
input{width:100%;accent-color:#16655c;margin:14px 0 22px;cursor:pointer}
button{font:inherit;font-size:14px;cursor:pointer;background:#fff;color:inherit;border:1px solid #9eb7ae;
padding:6px 10px;border-radius:8px;margin:2px 2px 6px 0}button:hover{border-color:#163839}
figure{margin:0;padding:20px 18px 12px;display:flex;flex-direction:column;justify-content:center}
svg{width:100%;height:auto;overflow:visible}svg text{fill:#47626b;font:15px system-ui,sans-serif}
path{stroke-linejoin:round;fill:none}figcaption,small{font-size:14px;color:#42605b}
.stats{display:flex;gap:12px;margin-bottom:18px;flex-wrap:wrap;justify-content:space-between}
.stats b{display:block;font-size:24px;font-variant-numeric:tabular-nums}
.stats div{font-size:14px;border-left:4px solid currentColor;padding-left:10px}
.stats div:first-child{color:#087065}.stats div:nth-child(2){color:#62539b}.stats div:last-child{color:#91421b}
h2{font-size:21px;margin:24px 0 8px}a{color:#156761}footer{border-top:1px solid #b7c9c4;margin-top:24px;padding-top:14px}
@media(max-width:740px){section{grid-template-columns:1fr}figure{padding:15px 9px}.stats b{font-size:19px}
.stats div{font-size:12px;padding-left:5px}aside{padding:15px}main{padding-top:20px}svg text{font-size:19px}}
</style>
<main>
<header>FrankenChemistry &nbsp; / &nbsp; Phase change &nbsp; / &nbsp; Estimated</header>
<h1>Can a blend remember mixing?</h1>
<p>Two cells hold 100 g of lauric acid and 1-tetradecanol in different proportions.
A barrier keeps the cells separate. If an event opens it and the liquids mix, the same ingredients
can melt at a lower temperature on the next read.</p>
<section>
<aside>
<label for="temp">Readout temperature</label><output id="tc" for="temp"></output>
<input id="temp" type="range" min="240" max="430" step="1" value="320">
<label for="mix">Progress toward uniformity</label><output id="percent" for="mix"></output>
<input id="mix" type="range" min="0" max="100" step="1" value="0">
<button id="reset">Original</button><button id="half">Halfway</button><button id="full">Mixed</button>
<p><small>Each cell keeps its mass as its composition moves toward the pooled blend. This is an assumed state.
It predicts neither mixing speed nor how much a barrier leaks.</small></p>
</aside>
<figure>
<div class="stats" aria-live="polite">
<div>Selected state<b id="chosen"></b></div><div>Separate<b id="before"></b></div><div>Fully mixed<b id="after"></b></div></div>
<svg viewBox="0 0 600 306" role="img" aria-label="Estimated residual crystal mass from 24 to 43 degrees Celsius">
<g id="axes"></g>
<path id="initial" stroke="#62539b" stroke-width="4" stroke-dasharray="8 5"/>
<path id="final" stroke="#91421b" stroke-width="4" stroke-dasharray="3 4"/>
<path id="active" stroke="#087065" stroke-width="3"/>
<line id="cursor" y1="31" y2="257" stroke="#163839" stroke-dasharray="4 4"/>
<circle id="marker" r="6" fill="#087065" stroke="white" stroke-width="2"/>
</svg>
<figcaption id="caption"></figcaption>
</figure>
</section>
<h2>What could the experiment actually show?</h2>
<p>At 32 °C the published equilibrium curve suggests crystals should remain in each untouched cell
and disappear in the fully mixed sample. Interpolated last-crystal temperatures are 36.27, 39.70 and 28.69 °C.
The exact recipes and crystal masses have yet to be measured. The signal could come from any mixing event.
A temperature-specific trigger requires a separate test.</p>
<p>When the chart shows zero grams in both cells, the readout cannot distinguish those histories.
The sharp jump near 27 °C comes from the ideal eutectic assumption. A real sample may exhibit
multiple transitions, slow crystallization and residual haze.</p>
<footer><a href="RESULTS.md">Experiment and limitations</a> ·
<a href="https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.01.004.html">Published measurements</a>
· Equilibrium model with pure crystals. No measured mass data or validation grant.</footer>
</main>
<script>
const curves = __GRID__;
const el=id=>document.getElementById(id), x=i=>56+525*i/190, y=g=>257-2.26*g;
function path(values){return values.map((g,i)=>(i?'L':'M')+x(i).toFixed(2)+' '+y(g).toFixed(2)).join(' ')}
let ticks='<text x="56" y="19">Crystals remaining (g)</text>';
for(let g=0;g<=100;g+=25)ticks+='<line x1="56" x2="581" y1="'+y(g)+'" y2="'+y(g)+'" stroke="#d6e1db"/>'+
 '<text x="45" y="'+(y(g)+5)+'" text-anchor="end">'+g+'</text>';
for(let t=24;t<=42;t+=3)ticks+='<text x="'+x((t-24)*10)+'" y="285" text-anchor="middle">'+t+'°</text>';
el('axes').innerHTML=ticks;
el('initial').setAttribute('d',path(curves[0]));
el('final').setAttribute('d',path(curves[100]));
function render(){
 const i=Number(el('temp').value)-240,m=Number(el('mix').value),g=curves[m][i];
 el('tc').textContent=(24+i/10).toFixed(1)+' °C';
 el('temp').setAttribute('aria-valuetext',el('tc').textContent);
 el('percent').textContent=m+'%';
 el('active').setAttribute('d',path(curves[m]));
 el('cursor').setAttribute('x1',x(i));el('cursor').setAttribute('x2',x(i));
 el('marker').setAttribute('cx',x(i));el('marker').setAttribute('cy',y(g));
 for(const [id,n] of [['chosen',m],['before',0],['after',100]])el(id).textContent=curves[n][i].toFixed(2)+' g';
 const delta=g-curves[100][i];
 el('caption').textContent=(delta<0.005?'No resolvable mass difference at this setting.':
 'The selected state retains '+delta.toFixed(2)+' g more crystals than the fully mixed control.')+
 ' The green line overlaps the matching reference when you select an endpoint.';
}
el('temp').oninput=el('mix').oninput=render;
for(const [id,n] of [['reset',0],['half',50],['full',100]])el(id).onclick=()=>{el('mix').value=n;render()};
render();
</script>
</html>
"""


def page():
    data, _ = verified(FIRST)
    _, grid = sensitivity(data)
    return PAGE.replace("__GRID__", json.dumps(grid, separators=(",", ":")))


if __name__ == "__main__":
    with Path("explorer.html").open("x") as f:
        f.write(page())
