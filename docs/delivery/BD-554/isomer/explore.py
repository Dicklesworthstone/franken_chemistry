"""Write a self-contained explorer using the same BD-554 roots as the candidate search."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import candidate
import chain


def build(source, destination):
    result = candidate.screen(source)
    library = chain.references(source)
    cards = [chain.components((k, k+6), library)[1] for k in (8, 12)]
    a, b = result["x8_in_A"], result["x12_in_B"]
    series = {name: [candidate.prediction(cards[0][name]+cards[1][name], a, b, j/100)
                     for j in range(101)] for name in ("neighbor", "affine")}
    template = Path(__file__).with_name("explorer.html.in").read_text()
    with destination.open("x", encoding="utf-8") as out:
        out.write(template.replace("__DATA__", json.dumps(series, allow_nan=False)))


if __name__ == "__main__":
    build(*map(Path, sys.argv[1:]))
