# Q50 · when the interface can store actual free charge

24 December 2026 UTC, fc-bd-001-w55pw. Q46–48 exposed, Q49 in progress. Q48's
lossless estimate at 10⁻⁹ S/m would add about 31 mW in the 5 nm layers alone. The
26.6 ms dielectric relaxation scale is shorter than the pulse. A frozen-field
calculation can therefore misprice the interlayer. Use Q46, 70 ms, 0.60 cm³, B
at 10%, base pad, no retuning or support reset. Work with levels 0, 10⁻¹⁰, 10⁻⁹
and 10⁻⁸ S/m. No conductivity is a measurement.

Solve both layers with common total current. Let q = Dᵢ−Dₐ be the stored free charge
per area in this sign convention, initially zero. The drive fixes Eₐ + 2d Eᵢ/h.
Then dq/dt = σₐ Eₐ − σᵢ Eᵢ. Keep the same precharged low-field initial state as Q46.
Allow it to drift through the whole six-slot sequence without imposing a periodic
state or projecting the charge back. Integrate actual source current including
transport and actual heat from both materials. Report the central four slots and
final state. Compare 5 nm/3 with the same-capacitance 50 nm/30, keeping **mechanical**
parameters unchanged to isolate the electrical effect.

1. Predict that with passive leakage alone at 10⁻⁹ S/m the actual mean passive
   heat in the four central slots is <90% of the frozen-field estimate.
2. Predict the same passive-only case is within 5% of the lossless firm peak.
3. Predict 10⁻⁹ S/m in both layers adds over 30 mW source power at 95% recovery.
4. Predict passive leakage alone at 10⁻⁸ S/m loses a strict reset at 5 nm/3.
5. Predict at equal 10⁻⁹ S/m conductivity the thicker high-permittivity layer
   dissipates less than half the thin layer's heat with both layers conducting.
6. Predict 10⁻⁹ S/m active with a blocking insulator induces >0.5 mC/m² absolute
   interfacial charge by the end of the sixth slot.

Six checks. Recover Q46 in the insulating limit. Reconcile current at the terminals
and in both media, the charge integral and energy closure with the extra stored state.
Compare two time resolutions. These short histories do not bound long-run drift,
charge injection, nonlinear conductivity, chemical reaction or electrical breakdown.
