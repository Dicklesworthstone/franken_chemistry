"""Create a private standalone reader from the scored run. Never check in the HTML."""
import json
from pathlib import Path
import sys

from rdkit import Chem
from rdkit.Chem.Draw import rdMolDraw2D

sys.path.insert(0, str(Path(__file__).resolve().parent))
from score import CAS, evaluate, packets
from tracer import SITES


def structure(graph, idx):
    mol = Chem.MolFromSmiles(graph["input"])
    assert mol.GetAtomWithIdx(idx).GetIsotope() == 13
    d = rdMolDraw2D.MolDraw2DSVG(360, 154)
    d.drawOptions().clearBackground = False
    d.drawOptions().useBWAtomPalette()
    d.DrawMolecule(mol, highlightAtoms=[idx], highlightAtomColors={idx: (.97, .74, .23)})
    d.FinishDrawing()
    svg = d.GetDrawingText()
    return svg[svg.index("<svg"):]


def molecules(graphs, report, strengths):
    for name, idx in SITES.items():
        title = name.removesuffix("13").capitalize()
        lead = "Larger accepted gap" if report["preferred"] == name else "Comparison"
        yield f'<article><small>{lead}</small><h3>{title} carbonyl</h3>' + structure(graphs[name], idx)
        for s, strength in zip(report["starts"], strengths, strict=True):
            a, b = s[name]["frequencies"]
            ratio = strength[name]["weaker_over_stronger"]
            passes = "passes" if s[name]["passes"] else "misses"
            yield (f'<p>Start {s["rank"]+1} · <b>{b-a:.1f} cm⁻¹</b> gap · {passes}<br>'
                   f'{a:.1f} and {b:.1f} cm⁻¹ · weaker band {100*ratio:.0f}%</p>')
        yield "</article>"


def rows(result):
    for row in result["rows"]:
        name = row["name"]
        url = f"https://webbook.nist.gov/cgi/cbook.cgi?ID=C{CAS[name]}&Mask=80#IR-Spec"
        flag = " *" if row["minimum"] < 0 else ""
        yield f'<tr><th><a href="{url}">{name.replace("_"," ")}{flag}</a></th>'
        yield f'<td>{row["observed"]:.1f}</td>'
        for m in ("harmonic", "corrected", "constant"):
            delta = row[m]-row["observed"]
            color = "#a13d24" if abs(delta) > 40 else "#13635a"
            yield f'<td style="color:{color}">{row[m]:.1f} <span>({delta:+.1f})</span></td>'
        yield "</tr>"


def page(digest):
    data = packets(digest)
    results = evaluate(data)
    report = json.loads(Path("blind/tracer.json").read_bytes())
    strengths = [json.loads(Path(f"blind/intensity{i}.json").read_bytes()) for i in (0, 1)]
    graphs = json.loads(data["blind/graphs.json"])["graphs"]
    metrics = "".join(f'<td>{results["scores"][k]["mae"]:.1f}</td>' for k in ("harmonic", "corrected", "constant"))
    return """<!doctype html><html lang="en"><meta charset=utf-8>
<meta name=viewport content="width=device-width,initial-scale=1"><title>Following one carbon</title>
<style>
*{box-sizing:border-box}body{margin:auto;padding:4vw;max-width:1024px;background:#f7f6ef;color:#143c39;
font:16px/1.5 system-ui}h1,h2,h3{font:500 42px/1.1 Georgia;margin:.35em 0}h2{font-size:30px}h3{font-size:24px}
small{font-size:11px;text-transform:uppercase;font-weight:700;letter-spacing:1.3px}
section{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(315px,100%),1fr));gap:20px;margin:24px 0}
article{background:white;border-top:4px solid #19766c;padding:20px}svg{display:block;margin:auto;max-width:100%}
table{border-collapse:collapse;width:100%;font-size:14px;font-variant-numeric:tabular-nums}
td,th{text-align:right;border-bottom:1px solid #b9d0c8;padding:9px 6px;white-space:nowrap}
th:first-child{text-align:left}a{color:inherit;text-underline-offset:4px}span{font-size:12px}
div{overflow:auto}p{max-width:74ch}footer{margin-top:28px;font-size:13px}
</style><body><small>FrankenChemistry · Estimated · private research copy</small>
<h1>Following one carbon</h1><p>Two versions of methyl acetoxyacetate have the same molecular mass.
The gold highlight shows where the heavy carbon sits. Each gap is the predicted separation of the two
carbonyl vibrations. The weaker band's strength is relative to its partner.</p>
<section>""" + "".join(molecules(graphs, report, strengths)) + """</section>
<p>These gas calculations do not establish solution spectra or stable minima. For the acetyl label,
early heavy acetate would support acetyl cleavage. Heavy acetoxyacetic acid would support methyl ester
cleavage. Residual donor and secondary hydrolysis can imitate the signal.</p>
<h2>Infrared test after one retry</h2><p>Ethyl acetate failed its first run and counts as a miss in
the original trial. This table includes its supplemental forecast. Values in cm⁻¹. Parentheses give prediction minus
experiment. Red marks errors over 40 cm⁻¹. A star indicates an imaginary mode. Follow each name to NIST.</p>
<div><table><thead><tr><th>Compound</th><th>Peak</th><th>Harmonic</th><th>One-mode</th><th>Fixed</th></tr></thead>
<tbody>""" + "".join(rows(results)) + '<tr><th colspan="2">Mean absolute error</th>' + metrics + """</tr>
</tbody></table></div><footer>Experimental reference · NIST Chemistry WebBook, SRD 69, gas IR index 0.
Local use only. No measured material, validation grant or claim of novelty.</footer></body></html>"""


if __name__ == "__main__":
    with Path("report.html").open("x", encoding="utf8") as stream:
        stream.write(page(sys.argv[1]))
