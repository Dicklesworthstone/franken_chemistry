"""Counted joint balance observations, conditional on a single declared feed support (§31.8)."""
from fractions import Fraction
from math import fsum, isfinite


def require(test, message):
    if not test:
        raise ValueError(message)


def identifier(value):
    return (isinstance(value, str) and value and value.strip() == value
            and value.isprintable() and len(value.encode("utf8")) <= 4096)


class Empirical:
    """Validate complete observations before assigning any mass to the finite sample."""

    def __init__(self, receipt, record, amounts, coexist):
        require(isinstance(receipt, dict) and receipt.keys() == {"source", "sample", "counts"}
                and identifier(receipt["source"]), "give a count source, a joint sample and occurrence counts")
        sample = receipt["sample"]
        require(isinstance(sample, dict) and sample.keys() == {
            "source", "origin", "weighing_record_blake3", "reports"},
            "supply exactly the sample source, origin, weighing digest and complete reports")
        melt = coexist["melt"]
        # Reuse the full recipe, calibration, slot, support and selected mass checks.
        draws = coexist["samples"](sample, record, amounts)
        counts = receipt["counts"]
        require(isinstance(counts, dict) and counts.keys() == draws.keys()
                and all(identifier(k) and type(n) is int and 1 <= n <= 2**32 - 1 for k, n in counts.items()),
                "need one positive 32-bit count for each and only each joint observation")
        self.counts = dict(counts)
        self.total = sum(counts.values())
        shares = {k: Fraction() for k in amounts}
        rows = sample["reports"]
        support = {k: v for k, v in rows[0].items() if k != "balance_point"}
        require(identifier(sample["source"]) and identifier(support["source"])
                and identifier(support["calibration"]["source"]),
                "identify the sample, weighing and calibration")
        for row in rows:
            require({k: v for k, v in row.items() if k != "balance_point"} == support,
                    "the entire weighing support must be common to all observations")
            point = row["balance_point"]
            label = point["source"]
            grams = {s["slot"]: melt["rational"](s["corrected_g"]) for s in point["slots"]}
            total = sum(grams.values())
            for name in grams:
                shares[name] += counts[label] * grams[name] / total
        self.sample = sample
        self.draws = draws  # Corrected grams in the caller's amounts order, after all support checks.
        self.summary = dict(source=receipt["source"], origin=sample["origin"], sample_source=sample["source"],
                            formulation_id=record["formulation_id"], recipe_blake3=record["input"]["document_blake3"],
                            weighing_record_blake3=sample["weighing_record_blake3"],
                            counts=self.counts, count=self.total, scope="declared finite sample only",
                            mean_feed_fraction={k: str(v / self.total) for k, v in shares.items()})
        if "article" in support:
            self.summary["article"] = self._article(support["article"], rows)

    def _article(self, article, rows):
        # selected_feed has checked the full support and each point with exact arithmetic.
        points = {r["balance_point"]["source"]: r["balance_point"]["article"] for r in rows}
        fractions = {k: {s["slot"]: Fraction(s["fraction"]) for s in p["retained"]}
                     for k, p in points.items()}

        def mean(value):
            return str(sum(n*value(k) for k, n in self.counts.items()) / self.total)

        sources = {s["slot"]: s["retention_source"] for s in article["retained"]}
        unassigned = mean(lambda k: Fraction(points[k]["unassigned_net_loss_g"]))
        result = dict(source=article["source"], retention_sources=sources,
                      mean_finished_g=mean(lambda k: Fraction(points[k]["corrected_g"])),
                      mean_net_loss_g=unassigned,
                      mean_remainder_fraction=mean(lambda k: Fraction(points[k]["remainder_fraction"])),
                      mean_retained_fraction={s: mean(lambda k: fractions[k][s]) for s in sources})
        if "net_loss" in article:
            net = mean(lambda k: Fraction(points[k]["net_loss_g"]))
            result.update(mean_net_loss_g=net, mean_unassigned_net_loss_g=unassigned,
                          mean_assigned_outgoing_g=str(Fraction(net) - Fraction(unassigned)),
                          conditional_retention={r["slot"]: r["retained_input_fraction"]
                                                 for r in article["retained"] if "retained_input_fraction" in r})
        return result

    def mean(self, values):
        require(values.keys() == self.counts.keys() and all(isfinite(v) for v in values.values()),
                "need a finite result for every joint observation")
        return fsum(values[k] * (n / self.total) for k, n in self.counts.items())

    def frequency(self, events):
        require(events.keys() == self.counts.keys() and all(type(v) is bool for v in events.values()),
                "need a yes/no outcome for every joint observation")
        return str(Fraction(sum(n for k, n in self.counts.items() if events[k]), self.total))


def match_pool(record, law, pooled, control, groups, pooled_groups):
    """Both recipes and both finite samples must already have passed their own binding checks."""
    def excluding(row, *keys):
        return {k: v for k, v in row.items() if k not in keys}

    def command(recipe):
        return (excluding(recipe, "candidate_design_id", "input", "route"),
                excluding(recipe["input"], "document_blake3"))

    def observations(bound):
        return {row["balance_point"]["source"]: excluding(row, "recipe_blake3")
                for row in bound.sample["reports"]}

    require(len(groups) > 1 and len(pooled_groups) == 1 and command(record) == command(pooled)
            and record["input"]["document_blake3"] != pooled["input"]["document_blake3"]
            and pooled["route"]["operations"][:-1] == record["route"]["operations"],
            "use the same recipe with one additional final mix of all isolated packages")
    require(excluding(law.summary, "recipe_blake3") == excluding(control.summary, "recipe_blake3")
            and observations(law) == observations(control),
            "pair the same complete balance selections, labels, sources and counts for both routes")
