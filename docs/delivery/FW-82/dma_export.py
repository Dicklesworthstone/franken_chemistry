"""Cycles/s and cycle periods as coordinates for the existing Maxwell calculations.

For peak frequency p=1/(2*pi*tau), omega*tau=f/p exactly. A spectrum on
positive rates is also a spectrum on positive peak frequencies. Keep the
frequency coordinate and its reciprocal paired throughout a calculation.
"""
from fractions import Fraction as F

HEADER = ("specimen,state,mode,temperature_C,strain_percent,linear_limit_percent,frequency_Hz,"
          "storage_min_MPa,storage_max_MPa,loss_min_MPa,loss_max_MPa,length_mm,width_mm,thickness_mm").split(",")


def profile(dimensions):
    return dict(geometry="rectangular", dimensions_mm=dict(zip(("length", "width", "thickness"),
                                                            map(str, dimensions), strict=True)),
                temperature_unit="degC", frequency_unit="Hz", strain_unit="percent", modulus_unit="MPa",
                convention="Peaks p in Hz. Each mode uses f/p. Relaxation time in seconds is 1/(2 pi p).",
                scope="Caller-supplied simultaneous bounds. Geometry recorded, no calibration or evidence admission.")


# The shared routines operate in a single common frequency coordinate. Translate
# their solver fields back together, including nested proofs and counterexamples.
# The native network runs in its own physical units and never goes through this step.
FIELDS = {
    "omega_rad_s": "frequency_Hz", "band_rad_s": "band_Hz", "pair_rad_s": "pair_Hz",
    "anchors_rad_s": "anchors_Hz", "pure_spring_rad_s": "pure_spring_Hz",
    "choices_rad_s": "choices_Hz", "frequencies_rad_s": "frequencies_Hz",
    "storage_sources_rad_s": "storage_sources_Hz", "loss_sources_rad_s": "loss_sources_Hz",
    "rate_polynomial": "peak_polynomial", "square_coefficients": "peak_square_coefficients",
    "replacement_rate_per_s": "replacement_peak_Hz",
    "reduced_omega_rad_s": "reduced_frequency_Hz", "reduced_bands_rad_s": "reduced_bands_Hz",
    "lower_omega_rad_s": "lower_frequency_Hz", "upper_omega_rad_s": "upper_frequency_Hz",
    "bound_frequencies_rad_s": "bound_frequencies_Hz", "supporting_omega_rad_s": "supporting_frequency_Hz",
}


def publish(answer, instrument, rad_lo, rad_hi):
    """Serialize bounds and every witness on the input frequency axis."""
    if instrument is None:
        return answer

    def times(period):
        x = F(period)
        return str(1/x), [str(x/rad_hi), str(x/rad_lo)]

    def convert(node):
        if isinstance(node, list):
            return [convert(entry) for entry in node]
        if not isinstance(node, dict):
            return node
        result = {}
        for key, value in node.items():
            if key in ("tau_s", "witness_tau_s"):
                if isinstance(value, list):
                    prefix = "witness_" if key == "witness_tau_s" else ""
                    modes = [times(t) for t in value]
                    result[prefix+"peak_Hz"] = [peak for peak, _ in modes]
                    result[prefix+"tau_bounds_s"] = [interval for _, interval in modes]
                else:
                    result["peak_Hz"], result["tau_bounds_s"] = times(value)
            elif key == "reference":
                result[key] = value
            elif key == "reason":
                result[key] = value.replace(" rad/s", " Hz")
            else:
                result[FIELDS.get(key, key)] = convert(value)
        return result

    return dict(convert(answer), instrument=instrument)
