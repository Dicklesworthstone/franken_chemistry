"""Second masked challenge. No target paper is opened to compute these eight fusion forecasts."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cold_start import digest, library, model, save


def predict():
    cards, identities = library()
    rows = []
    for doi, suffix, lengths in [("10.1016/j.tca.2017.12.024", "(=O)O", (10, 12, 14, 16, 18)),
                                 ("10.1021/je100725a", "O", (8, 10, 12))]:
        for n in lengths:
            key = "C"*n + suffix
            target = identities.get(key, "KBPLFHHGFOOTCA-UHFFFAOYSA-N")  # 1-octanol
            training = {k: v for k, v in cards.items() if k != key}
            fit = model.chain_card(key, training)
            ref = "C"*fit["nearest_n"] + suffix
            anchor = dict(smiles=ref, card=vars(training[ref]))
            estimates = dict(one_anchor=model.fragments(key, anchor)["card"]["fusion_J_mol"],
                             joback=model.fragments(key)["card"]["fusion_J_mol"],
                             copy=fit["nearest"]["fusion_J_mol"], affine=fit["card"]["fusion_J_mol"])
            rows.append(dict(doi=doi, key=target, structure=key, reference=ref, J_mol=estimates))
    return model.report(rows=rows)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep the source checks enabled")
    path = Path("heat-forecast.json")
    save(path, predict())
    print(digest(path))
