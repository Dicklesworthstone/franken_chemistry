"""Local temperature response of a binary liquid at fixed overall composition."""
from math import fsum, isfinite, log1p

from thermal_activity import pair_check
from thermal_entropy import _band
from thermal_estimates import DomainError, R, bounded, check, report
from thermal_surface import AREA, Surface, _surface_phases, surface_equilibrium

FIX = ("Measure phase compositions and liquid heat capacity on both sides of this temperature. "
       "Resolve phase boundaries before differentiating.")


def tie_drift(pair, T_K, y_first, pure_pressure_Pa, log_correction_span, *, profiles=None):
    """Minimum peak heat chord magnitude needed to explain a varying vapor on one tie."""
    pair_check(pair)
    fix = ("Supply a temperature interval, at least two vapor fraction bands on the same persisting "
           "tie, pure pressure ranges over that interval and a bound on the variation of the log "
           "vapor ratio correction. Check phase identity and pressure dependence.")
    cold, hot = _band(T_K, 1, 1e4, fix)
    check(cold < hot and bounded(log_correction_span, 0, 1e3)
          and isinstance(y_first, list) and 2 <= len(y_first) <= 256
          and isinstance(pure_pressure_Pa, dict) and pure_pressure_Pa.keys() == set(pair),
          "invalid thermal drift inputs", fix)
    vapor = [_band(row, 1e-9, 1-1e-9, fix) for row in y_first]
    lo = min(high for _, high in vapor)
    hi = max(low for low, _ in vapor)
    span = 0. if hi <= lo else log1p((hi-lo)/lo)+log1p((hi-lo)/(1-hi))
    pressures = [_band(pure_pressure_Pa[k], 1e-9, 1e12, fix) for k in pair]
    pure = fsum(log1p((b-a)/a) for a, b in pressures)
    # At fixed pressure d(g_mix/RT)/d(1/T) = H^E/R. Differentiating
    # the common tangent slope cancels endpoint motions. Its slope is
    # ln(a1/a2), so the energy chord divided by R is its derivative.
    required = max(0., span-pure-log_correction_span)*R*cold*hot/(hot-cold)
    surface = None
    if profiles is not None:
        check(150 <= cold < hot <= 600, "outside surface temperature range", fix)
        m = Surface(pair, profiles)
        k1, k2 = (m.areas @ (m.site_ceiling-m.site_floor)/(2*AREA)).tolist()
        # Subtract the affine contact floor before pure subtraction.
        # The remaining energy is in [0, x*k1 + (1-x)*k2]. Thus for
        # a < b the absolute excess heat difference is at most
        # b*k1 + (1-a)*k2 <= max(k1,k2) + (b-a)*min(k1,k2).
        width = 1.
        if required > k1+k2:
            width = max(k1, k2)/(required-min(k1, k2))
        surface = dict(contact_span_J_mol=dict(zip(pair, [k1, k2], strict=True)),
                       upper_bound_on_minimum_width=width)
    return report(pair=pair, T_K=T_K, minimum_log_odds_span=span, pure_log_ratio_allowance=pure,
                  log_correction_span=log_correction_span, minimum_peak_abs_heat_slope_J_mol=required,
                  surface=surface,
                  basis="One differentiable equilibrium tie across the temperature band. Negligible liquid "
                        "pressure dependence. Bound on the peak absolute excess enthalpy chord slope. "
                        "Optional fixed contact profiles limit the narrowest tie along that path. "
                        "No proof of phase identity or of a temperature excursion.")


def _state(m, x, t):
    """Absolute contact terms, before subtraction of the pure liquid references."""
    np = m.np
    z = np.array([x, 1-x])
    area = z @ m.size
    p = (z @ m.areas)/area
    ln, weighted, w = m._contacts(z[None, :], t)
    g = ln[0]
    # q is the partner distribution conditional on a site. This form also
    # handles absent sites in either pure liquid without dividing by p.
    kernel = np.exp(g[:, None]+g)*w
    q = kernel*p
    c = p[:, None]*q
    check(np.max(abs(q.sum(axis=1)-1)) < 1e-10, "unbalanced contact marginal", FIX)

    # Differentiate g_i + log sum_j p_j exp(g_j - beta W_ij) = 0.
    # The same linear system gives dg/dbeta and dg/dx at fixed beta.
    da = m.areas[0]-m.areas[1]
    dp = (da-p*(m.size[0]-m.size[1]))/area
    matrix = np.eye(len(g))+q
    rhs = np.column_stack((np.sum(q*m.energy, axis=1), -kernel @ dp))
    try:
        derivatives = np.linalg.solve(matrix, rhs)
    except np.linalg.LinAlgError as exc:
        raise DomainError("singular contact response", FIX) from exc
    check(np.max(abs(matrix @ derivatives-rhs)/(1+abs(rhs))) < 1e-8,
          "unresolved contact derivatives", FIX)
    u, dx = derivatives.T
    # dC/dbeta has zero marginals. In sum W dC we can therefore subtract
    # u_i+u_j from W. The resulting square measures contact fluctuations.
    residual = m.energy-u[:, None]-u
    n = area/(2*AREA)
    thermo = n*np.array([np.sum(c*m.misfit), np.sum(c*(m.energy-m.misfit)),
                         np.sum(c*(R*t*(g[:, None]+g)-m.energy)),
                         np.sum(c*residual**2)/(R*t*t)])
    if x == 0 or x == 1:
        return thermo, None
    volume = z @ m.volume
    curvature = R*t*(1/(x*(1-x))+((m.volume[0]-m.volume[1])/volume)**2+da @ dx/AREA)
    config = R*t*(z @ np.log(z*m.volume/volume))
    return thermo, (float(curvature), float(da @ u/AREA), float(config))


def surface_response(pair, x_first, pressure_Pa, T_K, profiles):
    """Differentiate the selected phases with temperature-independent volumes and pair energies."""
    eq = surface_equilibrium(pair, x_first, pressure_Pa, T_K, profiles)
    m = Surface(pair, profiles)
    # At a binodal the two one-sided derivatives need not agree. The
    # flanking solves screen for crossings, they do not supply the derivative.
    for t in (T_K-.002, T_K+.002):
        check(150 <= t <= 600 and len(_surface_phases(m, x_first, t, 512)[0]) == len(eq["liquids"]),
              "unresolved phase count around response temperature", FIX)
    pure_a, pure_b = (_state(m, x, T_K)[0] for x in (1., 0.))

    def branch(x):
        terms, (curvature, slope, config) = _state(m, x, T_K)
        misfit, hb, ordering, cp = (terms-x*pure_a-(1-x)*pure_b).tolist()
        h_prime = slope-float(sum(pure_a[:2]-pure_b[:2]))
        return dict(x_first=x, excess_H_J_mol=misfit+hb, excess_Cp_J_mol_K=cp,
                    dH_dx_J_mol=h_prime, d2G_dx2_J_mol=curvature,
                    mixing_terms_J_mol=dict(misfit=misfit, hydrogen_bond=hb,
                                            contact_ordering=ordering, configuration=config))

    feed = branch(x_first)
    phases = eq["liquids"]
    rows = [feed.copy()] if len(phases) == 1 else [branch(p["x_first"]) for p in phases]
    slope = None
    if len(rows) == 2:
        a, b = rows
        slope = (b["excess_H_J_mol"]-a["excess_H_J_mol"])/(b["x_first"]-a["x_first"])
    for row, phase in zip(rows, phases, strict=True):
        curvature = row["d2G_dx2_J_mol"]
        check(curvature > 0, "nonpositive curvature in selected phase", FIX)
        # Differentiate the common tangent to G/T, then the lever rule.
        diff = 0. if slope is None else row["dH_dx_J_mol"]-slope
        speed = diff/(T_K*curvature)
        row.update(mole_share=phase["mole_share"], dx_first_dT_per_K=speed,
                   relaxation_J_mol_K=diff*speed)

    def average(key):
        return fsum(r["mole_share"]*r[key] for r in rows)

    delta = {k: fsum(r["mole_share"]*r["mixing_terms_J_mol"][k] for r in rows)-v
             for k, v in feed["mixing_terms_J_mol"].items()}
    g = R*T_K*fsum(z*eq["ln_activity"][k] for k, z in zip(pair, [x_first, 1-x_first], strict=True))
    cp = average("excess_Cp_J_mol_K")+average("relaxation_J_mol_K")
    check(isfinite(cp) and abs(average("excess_H_J_mol")-eq["excess_H_J_mol"]) < 1e-4
          and abs(fsum(feed["mixing_terms_J_mol"].values())+fsum(delta.values())-g) < 1e-4,
          "inconsistent liquid response", FIX)
    return report(pair=pair, x_first=x_first, pressure_Pa=pressure_Pa, T_K=T_K,
                  homogeneous=feed, liquids=rows, excess_Cp_J_mol_K=cp,
                  relaxation_J_mol_K=average("relaxation_J_mol_K"), split_minus_uniform_J_mol=delta,
                  basis=eq["basis"]+" Local excess Cp at fixed inventory, conditional on unchanged phase "
                        "count and fixed cavities. Phase count checked at T +/- 0.002 K only. "
                        "Mixing terms sum to G relative to pure liquids. No absolute Cp.")
