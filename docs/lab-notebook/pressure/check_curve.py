"""Read every interior liquidus marker of the published final phase diagram.
The stored PDF raster's vertical scan order starts at the bottom. No fitting.
Only aggregate scores leave quarantine.
"""
from pathlib import Path
from PIL import Image
from statistics import fmean
import json
im=Image.open("quarantine/phases-000.png").convert("RGB")
assert im.size==(1079,784)
pixels=im.load()
red={(x,y) for y in range(150,770) for x in range(110,1060) if pixels[x,y]==(192,0,0)}
centers=[]
while red:
    start=red.pop()
    blob={start}
    stack=[start]
    while stack:
        x,y=stack.pop()
        for p in ((x+1,y),(x-1,y),(x,y-1),(x,y+1)):
            if p in red:
                red.remove(p)
                stack.append(p)
                blob.add(p)
    assert 145<len(blob)<210
    centers.append(tuple(fmean(axis) for axis in zip(*blob)))
# Figure 8 marker positions, including 35% absent from Table 5. Y from the zero and 130 C ticks.
xs=[0,2,5,10,20,25,30,35,40,50,60,70,80,90,95,98,100]
assert len(centers)==len(xs)
case,=[r for r in json.loads(Path('isolated/extra.json').read_bytes())['rows'] if r['pair']==[1,4]]
rows=[]
for x,(px,py) in zip(xs,sorted(centers),strict=True):
    assert abs(px-(131+9.15*x))<1.5
    if x in [0,100]:continue
    obs=130*(py-158)/(762-158)
    v=case['liquidus_K'][10*x-1]-273.15
    rows.append(dict(x_pct=x,approx_C=obs,pred_C=v,error_K=v-obs))
errors=[r['error_K'] for r in rows]
out=dict(n=len(errors),mae=fmean(map(abs,errors)),bias=fmean(errors),within_3=sum(abs(e)<=3 for e in errors),
         max_abs=max(map(abs,errors)),above=sum(e>0 for e in errors),pix_K=130/604,
         eutectic_K=case['ideal_eutectic_K'],x=case['x'][0],error_K=case['ideal_eutectic_K']-273.15-77,
         baseline_K=case['low']-273.15-77)
print(json.dumps(out,indent=1,sort_keys=True))
with Path("quarantine/curve.json").open('x') as f:json.dump(rows,f,indent=1)
