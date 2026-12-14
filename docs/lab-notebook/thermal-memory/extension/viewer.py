"""Offline, conditional design explorer. Emit BD-554 results at discrete slider settings."""
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from witness import estimate, recipe, scenarios
from challenge import route


def display():
    s = scenarios()
    a = s["assumptions"]
    cards, keys, grams = recipe()
    lib = {k: vars(p) for k, p in zip(keys, cards)}
    def response(seconds, read, k):
        inputs = dict(a, library=lib, exchange_g_s=k, cold_s=seconds, read_s=read)
        r = estimate(dict(operation="history", inputs=inputs))["readout"]
        return [round(v*100, 2) for key in ("both_clear", "both_visible_then_clear") for v in r[key]]
    table = {}
    options = []
    for k in (0, .25, .4, .9, .95, .96, 1):
        mix = estimate(dict(operation="exchange", inputs=dict(grams=grams, exchange_g_s=k,
                       hold_s=a["hot_s"], acid_window=s["acid_mass_window"])))
        table[k] = dict(fractions=[g/(g+b) for g, b in mix["mixed_g"]], contact=mix["contact"],
                        rows=[response(t, r, k) for t in range(0, 361, 15) for r in range(0, 91, 5)])
        if k:
            selected = " selected" if k == 1 else ""
            options.append(f'<option value="{k}"{selected}>{k:.2f} g/s</option>')
    splits = route()
    for split in splits.values():
        for trial in split["cases"].values():
            def stress(loss):
                assay = dict(fraction=trial["fractions"][1], error=.003, unrecovered_g=loss)
                args = dict(grams=split["grams"], acid_window=s["acid_mass_window"],
                            inventory_error_g=.45, source="simulated B only", assays=[None, assay])
                return estimate(dict(operation="assay_window", inputs=args))["status"]
            trial["uncertain"] = {str(loss): stress(loss) for loss in (0, .1)}
    return (PAGE.replace("__GRID__", json.dumps(table, separators=(",", ":"), allow_nan=False))
            .replace("__SPLITS__", json.dumps(splits, separators=(",", ":"), allow_nan=False))
            .replace("__OPTIONS__", "".join(options))
            .replace("__REF__", str(s["bilayer_um"]["100"]["sufficient_s"])))


PAGE = """<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Thermal memory · Trial planner</title>
<style>
*{box-sizing:border-box}body{background:#f5f3ec;color:#173b3b;font:16px/1.5 system-ui,sans-serif;margin:0}
main{max-width:980px;margin:auto;padding:34px 4%}header{letter-spacing:.13em;font-size:12px;font-weight:700}
h1{font:normal clamp(36px,5vw,52px)/1.1 Georgia,serif;letter-spacing:-.03em;margin:16px 0}
p{max-width:80ch;margin:10px 0}section{margin:23px 0;padding:22px;background:white;border:1px solid #d5dedb;border-radius:14px}
h2{font-size:22px;line-height:1.25;margin:0 0 10px}label{display:block;margin:14px 0}
output,b{font-variant-numeric:tabular-nums}output{display:block;font-size:24px;font-weight:600}
.grid{display:grid;grid-template-columns:1fr 1.3fr;gap:25px;align-items:center}
input{width:100%;accent-color:#106a5c;cursor:pointer}select,button{font:inherit;color:inherit;padding:7px 10px;background:#fff;
border:1px solid #abc0ba;border-radius:8px;max-width:100%}button{cursor:pointer}select{margin-top:7px}
.block{background:#e2efea;padding:16px;border-radius:10px}small{color:#436866;display:block}
a{color:#146857}.rate{margin:14px 0}.rate b{display:block}.strip{height:8px;background:#e7eeeb;position:relative;margin-top:4px}
.band{position:absolute;height:8px;min-width:2px;background:#166958;border-radius:5px}
.risk{background:#a84c25}.big{font-size:32px;font-weight:700;display:block}
@media(max-width:700px){.grid{grid-template-columns:1fr;gap:8px}section{padding:16px}main{padding-top:22px}}
</style>
<main>
<header>FRANKENCHEMISTRY &nbsp; / &nbsp; ESTIMATED &nbsp; / &nbsp; ILLUSTRATIVE INPUTS</header>
<h1>Could this blend remember a heat event?</h1>
<p>Two compositions of the same acid and alcohol share one inventory. A heat event is assumed to open a barrier.
Explore three questions about the proposed readout. These calculations are uncalibrated.</p>
<section>
<h2>1 &nbsp; How thin would a passive mixing layer need to be?</h2>
<p>Assume a sealed planar bilayer with no flow. Every point must enter the selected composition range.
Doubling total thickness quadruples the sufficient diffusion time.</p>
<div class="grid"><div>
<label for="depth">Combined thickness<output id="size"></output>
<input id="depth" type="range" min="20" max="1000" step="10" value="100"></label>
<label for="speed">Assumed mutual diffusivity<br><select id="speed">
<option value=".1">0.1 × reference</option><option value="1" selected>1 × reference</option>
<option value="10">10 × reference</option></select></label></div>
<div class="block" aria-live="polite">Sufficient dwell under the model<b class="big" id="time"></b>
<p id="dwell"></p><small id="max"></small></div></div>
<small>Reference D ≈ 5.77 × 10⁻¹¹ m²/s is a molecular scale estimate. The 29.29–47.58% acid mass window
uses interpolated measurements with a temperature allowance. Diffusivity, interfacial resistance and
curvature between measured points remain unmeasured here.</small>
</section>
<section>
<h2>2 &nbsp; Did crystals form before the warm reading?</h2>
<p>These controls use only the original 43.997% acid split. Compare an intact pair with two
well-mixed cells exchanging material for 60 s at 42 °C.
This geometry is separate from the bilayer. Try 0.40 g/s and compare the optical signal with 1.00 g/s.</p>
<div class="grid"><div>
<label for="contact">Exchange rate<br><select id="contact">__OPTIONS__</select></label>
<small id="composition" aria-live="polite"></small>
<label for="cold">Cold hold at 20 °C<output id="seconds"></output>
<input id="cold" type="range" min="0" max="360" value="120" step="15"></label>
<small>20 °C may leave crystals incompletely formed. Two related cooling scans ended below 20 °C.
The assumed nucleation rate has no calibration for these cells.</small>
<label for="read">Warm read at 32 °C<output id="delay"></output>
<input id="read" type="range" min="0" max="90" value="60" step="5"></label>
<button id="quick">Skip cold hold</button> <button id="reset">Reset</button></div>
<div aria-live="polite">
<div class="rate">Intact · clear on warm read alone<b id="raw"></b><div class="strip"><div class="band risk" id="rawbar"></div></div></div>
<div class="rate">Intact · crystals seen cold, clear warm<b id="false"></b><div class="strip"><div class="band risk" id="falsebar"></div></div></div>
<div class="rate">Selected rate · crystals seen cold, clear warm<b id="hit"></b><div class="strip"><div class="band" id="hitbar"></div></div></div>
<div class="rate">1.00 g/s reference · same paired test<b id="ref"></b><div class="strip"><div class="band" id="refbar"></div></div></div>
<small>Ranges run from 0 to 100%, rounded to two decimals. Both cells must show the stated pattern. Ranges allow unknown dependence
and optical error. They exclude uncertainty in the assumed rates.</small></div></div>
<p id="result" class="block"></p>
<small>Assumptions include a 0.02/s first-event hazard per cell, 30 s growth and 10 s melting time constants,
and no growth on rewarming. Transmission falls to 15% in the
fully solid state. The threshold is 70% with ±3 percentage points of measurement error.</small>
</section>
<section>
<h2>3 &nbsp; Can the split tolerate a late opening?</h2>
<p>Keep the two starting concentrations and total mass near 100 g. Change how much goes into each cell.
These separate 60 s scenarios use a 120 s cold hold and a 60 s warm read. All responses are estimates.</p>
<div class="grid"><div>
<label for="event">Exchange rate and opening delay<br><select id="event">
<option value="0@0">Intact</option><option value="0.4@0">0.40 g/s · immediate</option>
<option value="0.6@0" selected>0.60 g/s · immediate</option><option value="1@0">1.00 g/s · immediate</option>
<option value="1@20">1.00 g/s · 20 s delay</option></select></label>
<label for="loss">Missing from the cell B sample<br><select id="loss">
<option value="0">No loss</option><option value="0.1" selected>Up to 0.10 g</option></select></label>
<label for="inventory">Total free acid uncertainty<br><select id="inventory">
<option value="B_screen">Exact inventory</option><option value="uncertain" selected>±0.45 g</option></select></label>
<small>Simulated acid assay of B, centered on the model with ±0.3 percentage points of error.
Assume exact isolated masses. Missing material may be entirely acid or alcohol. Change the
inventory uncertainty at 0.60 g/s. At simultaneous entry both cells have zero margin.</small>
</div><div class="block" aria-live="polite">
<b>Original split</b><p id="original"></p>
<b>Centered after full mixing</b><p id="centered"></p>
<b>Both enter together</b><p id="simultaneous"></p></div></div>
<small>Assay both cells in trials. Biased readings or losses before isolation can defeat a one-cell screen.
One delay applies to both cells. Unequal melting times need a separate model.
Each estimate compares both bulk compositions with the window. An unresolved assay needs more evidence.
Bulk composition cannot establish spatial uniformity or whether heating caused contact.</small>
</section>
<p><a href="CHALLENGE.md">Design and test results</a> · <a href="RESULTS.md">Assumptions</a> · <a href="../explorer.html">Original equilibrium explorer</a></p>
</main>
<script>
const grid=__GRID__,el=id=>document.getElementById(id);
function band(id,a,b){
 el(id).textContent=(a===b?a.toFixed(2):a.toFixed(2)+'–'+b.toFixed(2))+'%';
 el(id+'bar').style.left='calc('+a+'% - '+(a/50)+'px)';
 el(id+'bar').style.width=(b-a)+'%';
}
function show(){
 const d=+el('depth').value,rate=+el('speed').value,t=__REF__*(d/100)**2/rate;
 el('size').textContent=d+' µm';
 el('time').textContent=t<120?t.toFixed(1)+' s':(t/60).toFixed(1)+' min';
 el('dwell').textContent=t<60?'A 60 s event clears the modeled bound.':'The bound cannot establish uniform mixing in 60 s.';
 el('max').textContent='Thickness limit for 60 s ≈ '+(100*Math.sqrt(60*rate/__REF__)).toFixed(1)+' µm.';
 const c=+el('cold').value,r=+el('read').value,i=c/15*19+r/5,chosen=grid[el('contact').value];
 const untouched=grid[0].rows[i],mixed=chosen.rows[i],ref=grid[1].rows[i];
 const fractions=chosen.fractions.map(w=>(100*w).toFixed(2)+'%').join(' and ');
 el('composition').textContent='Acid by mass in A and B: '+fractions+'. Both enter the window above approximately '+
   chosen.contact.entry_g_s.toFixed(4)+' g/s.';
 el('seconds').textContent=c+' s';el('delay').textContent=r+' s';
 band('raw',untouched[0],untouched[1]);band('false',untouched[2],untouched[3]);band('hit',mixed[2],mixed[3]);
 band('ref',ref[2],ref[3]);
 const outcome={inside:'Both cells are inside the composition window. ',
   outside:'At least one cell is outside the composition window. ',
   unresolved:'The two-cell composition test is unresolved. '}[chosen.contact.status];
 const overlap=mixed[2]<=ref[3] && ref[2]<=mixed[3];
 const signal=c===0?'With no cold hold, even untouched cells look clear. The paired rule withholds a call.':
   chosen.contact.status==='outside' && overlap?'The displayed paired range overlaps the 1.00 g/s reference despite incomplete exchange.':
   mixed[2]>untouched[3]?'The displayed ranges separate from the intact control.':
   'The displayed ranges overlap the intact control.';
 el('result').textContent=outcome+signal+' A clear signal alone cannot establish composition.';
}
const splits=__SPLITS__;
function compare(){
 for(const [key,split] of Object.entries(splits)){
  const trial=split.cases[el('event').value];
  const values=trial.fractions.map(w=>(100*w).toFixed(2)+'%').join(' / ');
  el(key).textContent='A / B acid by mass '+values+'. Model '+trial.contact+
   '. Assay '+trial[el('inventory').value][el('loss').value]+'. Paired optical probability '+
   trial.paired.map(v=>(100*v).toFixed(2)).join('–')+'%.';
 }
}
el('event').oninput=el('loss').oninput=el('inventory').oninput=compare;
compare();
for(const k of ['cold','read','depth','speed','contact'])el(k).oninput=show;
el('quick').onclick=()=>{el('cold').value=0;show()};
el('reset').onclick=()=>{el('cold').value=120;el('read').value=60;el('depth').value=100;el('speed').value=1;el('contact').value=1;show()};
show();
</script></html>
"""


if __name__ == "__main__":
    with Path("design.html").open("x") as f:
        f.write(display())
