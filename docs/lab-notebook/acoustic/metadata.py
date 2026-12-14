"""Read bibliographic identifiers, substances and property names ONLY, before outcome release."""
import json,sys,subprocess
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
def props(row):
    return [v['ePropName'] for p in row['Property'] for v in p['Property-MethodID']['PropertyGroup'].values() if isinstance(v,dict)]
def get(doi):
    path=Path("quarantine",doi.split('/')[-1]+'.json')
    if not path.exists():
        out=subprocess.run(['curl','--max-time','22','-sfL','https://trc.nist.gov/ThermoML/'+doi+'.json'],stdout=subprocess.PIPE)
        if out.returncode:return doi+" unavailable"
        try:d=json.loads(out.stdout)
        except ValueError:return doi+" no JSON"
        if d['Citation']['sDOI'].lower()!=doi.lower():return doi+" mismatch"
        with path.open('xb') as f:f.write(out.stdout)
    d=json.loads(path.read_bytes())
    labels={'sound':'c','density':'d','refractive':'n','viscosity':'v','surface tension':'s','thermal conductivity':'k'}
    kinds={n:sorted(set(l for row in d['PureOrMixtureData'] if len(row['Component'])==n for p in props(row) for k,l in labels.items() if k in p.lower())) for n in range(1,4)}
    names=[c['sCommonName'][0] for c in d['Compound']]
    return doi+' '+str([''.join(v) for v in kinds.values()])+' '+', '.join(names)[:180]
if __name__=='__main__':
    with ThreadPoolExecutor(max_workers=3) as pool:
        for s in pool.map(get,sys.argv[1:]):print(s,flush=True)
