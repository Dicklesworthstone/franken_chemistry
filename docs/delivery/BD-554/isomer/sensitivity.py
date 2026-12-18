"""Post-reveal stress test of the four-acid indicator. Leave all original rankings intact."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import candidate
import chain
import chain_score
from trial import dump, liquidus, require


def variants(q):
    pure = chain.references(q/"acids.json")
    tables = chain_score.original(q/"source.pdf")
    binary = [chain.components((k, k+6), pure)[1] for k in (8, 12)]
    arms = {key: binary[0][key]+binary[1][key] for key in ("neighbor", "affine")}
    ns = (8, 14, 12, 18)
    base = arms["neighbor"]
    # The 2017 donor lacks C8, which by itself melts well below the comparison temperature.
    direct = [pure.get(chain.smiles(n), c) for n, c in zip(ns, base, strict=True)]
    arms["donor"] = direct
    ends = [tables[n][i] for n in (8, 12) for i in (-1, 0)]
    require([int(x) for x, _, _ in ends] == [1, 0, 1, 0], "endpoint orientation")
    for name, source in (("paper_T", base), ("paper_T_donor_H", direct)):
        arms[name] = [chain.estimates.Solid(c.g_mol, float(t), c.fusion_J_mol)
                      for c, (_, t, _) in zip(source, ends, strict=True)]
    return arms


def compare(q):
    arms = variants(q)
    counts = {"all_targets": 0, "gap_and_order": 0, "split_35": 0, "joint": 0}
    best = None
    selected = {}
    for i in range(30, 91):
        a, b = i/300, (200+i)/300
        equal = {k: candidate.prediction(v, a, b, .50)[0] for k, v in arms.items()}
        for j in range(1, 100):
            predictions = {k: candidate.prediction(v, a, b, j/100) for k, v in arms.items()}
            err = max(abs(t-g) for row in predictions.values()
                      for t, g in zip(row, candidate.TARGETS, strict=True))
            gap = min(equal[k]-row[0] for k, row in predictions.items())
            spacing = min(min(y-x, z-y) for x, y, z in predictions.values())
            split = all(x < 35 < min(equal[k], y, z) for k, (x, y, z) in predictions.items())
            order = gap >= 3 and spacing >= 5
            counts["all_targets"] += err <= 3
            counts["gap_and_order"] += order
            counts["split_35"] += split
            counts["joint"] += err <= 3 and order and split
            rank = (err, i, j)
            if best is None or rank < best:
                best = rank
            if (i, j) == (64, 35):
                for k, cards in arms.items():
                    pool, stock_b, stock_a = predictions[k]
                    mirror = candidate.prediction(cards, a, b, .65)[0]
                    selected[k] = {"pool": pool, "B": stock_b, "A": stock_a, "equal": equal[k],
                                   "mirror": mirror, "equal_gap": equal[k]-pool, "mirror_gap": mirror-pool}
                    for f, expected in ((.35, pool), (.50, equal[k]), (.65, mirror)):
                        x = candidate.commands(a, b, f)[0]
                        root = liquidus.forecast(x, [c.tm_K for c in cards],
                                                 [c.fusion_J_mol for c in cards], [200, 500])
                        require(not root["admitted"] and abs(root["ideal_K"]-273.15-expected) < 1e-8,
                                "independent liquidus disagreement")
    return {"colour": "Estimated", "admitted": False, "grants": [], "post_reveal": True,
            "n": 61*99, "counts": counts, "minimax_error_i_j": best, "selected_C": selected}


if __name__ == "__main__":
    dump(sys.argv[2], compare(Path(sys.argv[1])))
