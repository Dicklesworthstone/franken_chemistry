"""Common units and closed-cycle screens for the remaining quiet-muscles proposals.

All inputs are exposed campaign assumptions, explicit sensitivities or physical constants.
Values are illustrative scales. No synthesis or measured admission.
"""
from math import asin, cos, exp, isfinite, log, pi, sin, sqrt

T = 298.15
KT = 1.380649e-23*T
D = 3.33564e-30
F = 96485.33212
EPS = 8.8541878128e-12
LOAD = 176.58


def ionic(name, sites, vol_mm3, electrons, step, length_um, diffusion):
    """sites is changing mol/m³. electrons is electrons per counted event."""
    if not all(isfinite(q) and q > 0 for q in (sites, vol_mm3, electrons, step, length_um, diffusion)):
        raise ValueError("positive participating event density, step, charge, volume and diffusion required")
    density = F*sites*electrons
    q = density*vol_mm3*1.e-9
    return dict(case=name, event_mol_m3=sites, volume_mm3=vol_mm3, e_per_event=electrons,
                step=step, charge_C=q, mean_A_50ms=q/.05, shift_mV_100kPa=1.e8*step/density,
                length_um=length_um, D_m2_s=diffusion, L2_over_2D_s=(length_um*1.e-6)**2/(2*diffusion),
                distance_um_50ms=sqrt(2*diffusion*.05)*1.e6)


def voltage_controls():
    """H003, H006. Local reversible linearizations at a single state."""
    perm, a, dp, y = 3*EPS, .1, .004, 15.e6
    area, spacing = 1.e-4, 5.e-6
    h = 125.e-27/(4*KT)
    free = perm + h*dp**2
    compliance = 1/y + h*a**2
    d = h*a*dp
    fixed = free - d**2/compliance
    chi = .00430
    c0 = area*perm/spacing
    stray, w = 1.e-10, 2*pi*10.
    tau = 1.e7*(c0+stray)
    ratio = (w*tau)**2/(1+(w*tau)**2)
    return dict(free_nF=free*area/spacing*1.e9, fixed_nF=fixed*area/spacing*1.e9,
                open_to_short=free/fixed, shift_axial_V=spacing*1.e5*a/dp,
                shift_biaxial_V=[spacing*1.e5*(a-b)/dp for b in (.10, .05)],
                adiabatic_pm_V=abs(30.e-6*(-5.e-5)*T/2.e6)*1.e12,
                derivative_pm_V=d*1.e12, capacitor_pF=c0*1.e12, delta_y_MPa=chi**2/perm/1.e6,
                separate_MPa=chi**2*c0/(perm*(c0+stray))/1.e6,
                crossed_MPa=chi**2*2*c0/(perm*(2*c0+stray))/1.e6, like_shared_MPa=0.,
                storage_fraction_10Hz=ratio, retention_Gohm=-120/(log(.9)*(c0+stray))*1.e-9,
                polar_charge_nC_at_1pct=chi*area*.01*1.e9,
                capacitance_drop_pF_at_1pct=c0*.5*120*.01**2*1.e12)


def caloric():
    """Finite lumped hot body starting 8 K above a 300 K sink. No regeneration credited."""
    work, heat, delta, cold = .009, .480, 8., 300.
    capacity = .022*50/delta
    hot, finish = cold+delta, cold+delta-heat/capacity
    # Reversible upper scale integrated over the falling source temperature.
    values = []
    for loss in (0., 1., 2., 3.):
        exergy = capacity*((hot-finish)-cold*log((hot-loss)/(finish-loss)))
        values.append(dict(interface_drop_K=loss, reversible_mJ=1000*exergy))
    return dict(goal_mJ=work*1.e3, latent_mJ=heat*1.e3, capacity_J_K=capacity,
                final_margin_K=finish-cold, constant_lift_approx_K=cold*work/heat,
                initial_carnot_mJ=heat*delta/hot*1.e3, finite_source=values)


def electroactive():
    # Signed length convention. Under voltage control pulling toward smaller length
    # requires a negative dC/dL. The field-energy density alone is not the force.
    u = .5*EPS*1.3*(60e6)**2
    block, modulus = 6.6*u, 20.e6
    fe = 4*.06*50.e6
    # Change in tensile strain owing to the load difference consumes working stroke.
    relaxor = []
    for y in (300., 333.3333333333333, 360., 391.304347826087, 450.):
        e = .03-9/y
        relaxor.append(dict(modulus_MPa=y, remaining=e, usable_kJ_m3=9.e3*e,
                            elbow_L=7.0632*pi/2/(9.e3*e) if e > 0 else None))
    return dict(helix=[dict(field_MVm=e, kBT_per_site=4*D*e*1.e6/KT, kBT_30=120*D*e*1.e6/KT,
                            aligned_J_cm3=5.e27*4*D*e) for e in (10., 20., 100.)],
                nematic=dict(polar_torque_kPa=.05*10.e6*sin(pi/4)/1000,
                             dielectric_kJ_m3=.5*EPS*5*(20.e6)**2/1000,
                             dielectric_uJ_2mm3=.5*EPS*5*(20.e6)**2*.002,
                             flip_change=cos(pi/4+pi)**2-cos(pi/4)**2,
                             tilt_5deg_change=cos(pi/4+pi/36)**2-cos(pi/4)**2),
                spin=dict(rectangle_FE_J_cm3=fe/1.e6, half_volume_loss_J_cm3=.5*fe/1.e6,
                          loss_to_work=[.5*fe/w for w in (250000., 50000.)],
                          fraction_at_1nm_two_faces=2/20, mixed_loss_W_cm3_10Hz=.5*fe*10/1.e6),
                auxetic=dict(field_kPa=u/1000, block_kPa=block/1000, free=block/modulus,
                             product_J_m3=block**2/(4*modulus), goal9mJ_cm3=.009*4*modulus/block**2*1.e6),
                titanate=dict(polarization_field_kJ_m3=.26*1.e6/1000, loaded_kJ_m3=5.e6*.008/1000,
                              reset_at_zero_load_N=0.),
                relaxor=relaxor, caloric=caloric(),
                antipolar=dict(single_branch_kJ_m3=.05*.5e6/1000,
                               two_branch_kJ_m3=2*.05*.5e6/1000,
                               field_inventory_kJ_m3=.05*6e6/1000))


def fixture_limits():
    pressure = .5*EPS*(100.e6)**2
    silk = 1./(.001*.3)
    torque = .30*9.81*(2+.8/2)
    spring = 2.e5
    return dict(silk=dict(normal_kPa=silk/1.e3, field_MVm=sqrt(2*silk/EPS)/1.e6,
                          charge_mC_m2=sqrt(2*silk*EPS)*1000),
                remanent=dict(ideal_pressure_kPa=pressure/1000, shear_kPa=.3*pressure/1.e3,
                              area_cm2=LOAD/(.3*pressure)*1e4),
                split=dict(phase_error_for_1um_pitch=asin(1/8)/pi,
                           registration_pressure_N=6*LOAD*.0005/.020),
                elbow=dict(torque_Nm=torque, gravity_J=torque, constant_torque_J=torque*pi/2,
                           travel_mm_at40mm=40*pi/2, force_N=LOAD, required_series_N_mm=LOAD/(40*pi/90),
                           post_transfer_delta_N_for_0p2deg=100000*.04*pi/900,
                           reflected_tension_change_N_1deg=spring*.04*pi/180,
                           at30mm_N=torque/.03, alone_at30mm_mm=torque/.03/spring*1000,
                           allowed_at30mm_mm=30*pi/90),
                piezo_linear_mJ=15./4, wire_50um_N=200.e6*pi*(25.e-6)**2,
                original_stacks_layers=3*.21/(20.e-6), column_work_J=350*1.1e-3*19.8,
                capstan_tail_N=[LOAD*exp(-6*pi*f) for f in (.15, .20)], spring_recharge_W=20/(.01*15))


def study():
    currents = [
        ionic("CODM1-sites", 10., 10., 1, .005, 1., 1.e-12),
        ionic("CODM1-pairs", 10., 10., 2, .005, 1., 1.e-12),
        ionic("AGYM4-pairs", 250., 100., 2, .05, 2., 1.e-11),
        ionic("AGYM5-sites", 1000., 100., 1, .03, .1, 1.e-11),
        ionic("AGYM5-1pct", 10., 100., 1, .03, .1, 1.e-10),
    ]
    return dict(ionic=currents, reversible=voltage_controls(), materials=electroactive(), fixture=fixture_limits(),
                redox=dict(pair_scale_J_cm3=250*30.e3/1.e6, terminal_scale_J_cm3=.8*F*500/1.e6,
                           proton_scale_J_cm3=2*KT*6.02214076e23*log(10)*1000/1.e6))
