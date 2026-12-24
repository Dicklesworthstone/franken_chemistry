# What would erase the apparent power advantage?

**At equal peaks on the same weakly adhesive pad, an elastic ordinary
dielectric has a lower net energy cost than the ideal 4.2 cm³ CN strip.**
The ordinary example also has much more electrical energy to recover.
The strip costs less below 99.92–99.93% common recovery. This is conditional
on the compensating stress, phase and loss assumptions. None has been
demonstrated in a material. High conductivity, a slow return or even a
different load can change the decision.

[Matched peaks](TAPS.md) · [Where the stress comes from](CENTER.md) ·
[Ordinary and polar comparison](POWER.md) · [Forecast](DEBIT_FORECAST.md) ·
[Solver](debit_scan.py) · [Traces](debit_scan.jsonl) · [Scoring](debit.py) · [Results](debit.json)

## Q204 · an experimental loss budget

Give the ideal stack an extra source debit without changing its trajectory.
How large can the debit be before it erases the saving against Q59 at 95%
recovery? For the ideal compensating potential −VT(0)q use its **total
absolute variation** over the four scored slots, divided by .4 s. A fraction
of that power is the first debit. For the second take the [A side](PIVOT.md)
with sliding distance aγ/√(1+γ²), area Vt/a² and constant drag opposing slip.
Charge no extra work to B. Count each rise and each return.

| Match | Available mW | Absolute counterterm W | Loss fraction for tie | Drag for tie kPa |
|---|---:|---:|---:|---:|
| 4.2 A43 M | 47.08 | .530 | 8.89% | 48.58 |
| 4.2 A42 M | 46.93 | 1.630 | 2.88% | 48.49 |
| 5 A43 M | 47.11 | .515 | 9.15% | 45.00 |
| 5 A43 G | 45.57 | .717 | 6.36% | 43.57 |
| 5 A42 M | 46.95 | 1.591 | 2.95% | 44.95 |

The columns give **alternative** single losses. A mixed case shares one
allowance. I underestimated both thresholds. Even the 4.2 cm³ case has
33.42 m² of internal A-side area, with about 1.815 nm total range of
slip in a firm pulse. Tens of kPa are relevant here. The [surface force
calculation](SURFACE.md) finds forces on this scale under small offsets.
A conservative periodic force need not dissipate any net work. A force
peak cannot be used as a friction measurement. The table only prices
extra demand, with no mechanical feedback.

## Q205 · remove internal relaxation on both sides

Adjust both voltages of an elastic ordinary dielectric with εᵣ = 3.
The 4.20 cm³ control reaches the same receiver peaks with 181.90 and
242.63 V. The largest peak mismatch to Q59 is below .001 µm. Peak active
field is 45.46 MV/m, residual bound 6.02 µm. The strip's 50 V screen
has never been imposed on this higher-voltage control.

| Ideal mechanical comparison | Gross mW | Returned mW | Net mW | At 95% mW | To load mW |
|---|---:|---:|---:|---:|---:|
| Ordinary | 923.69 | 918.90 | 4.786 | 50.73 | .188 |
| 4.2 A43 M | 40.87 | 35.44 | 5.436 | 7.21 | .225 |
| 4.2 A42 M | 41.96 | 36.43 | 5.527 | 7.35 | .232 |

This narrows the above additional-loss allowance to 43.52 and 43.38 mW.
The crossings at common recovery are 99.9264% and 99.9159%. The ordinary
control benefits from less dissipative motion in this fixture. Giving it
10⁻¹⁰ S/m active conduction and the [Q60](POWER.md) passive scaling increases
its 95% bill to 243.44 mW. That is a specific leakage assumption.

## Q206 · the electrical state at zero terminal voltage

Keep each A43 M selection's insulating command. Start at the mounted shorted
state with zero free interfacial charge s. Let active displacement be
D = P + cE and displacement on the two identical passive faces D + s.
In SI units let u = voltage per active thickness, Z the passive contribution
per displacement, εᵢ the passive permittivity and σ the active conductivity.

    E = [u − Z(P + s)] / (1 + Zc)           Eᵢ = (D + s)/εᵢ
    ds/dt = σE − 10σEᵢ
    J = dD/dt + σE = d(D + s)/dt + 10σEᵢ

Use both forms of J. Integrate uJ over active volume and time. Charge
the heat σE² in that volume and 10σEᵢ² in the extra 2% passive volume
to the balance. The signed terminal work already includes those losses.
The implemented σ is a longitudinal effective constant. Lateral dielectric
fields enter the field limit but the conduction law has no transverse
transport or electrode injection.

| Active σ S/m | 95% cost mW¹ | Worst error µm¹ | Final s mC/m²¹ |
|---:|---:|---:|---:|
| 0 | 7.21 / 7.17 | .173 / .037 | 0 / 0 |
| 10⁻¹¹ | 7.35 / 7.34 | .545 / .445 | .036 / .032 |
| 10⁻¹⁰ | 8.67 / 8.88 | 2.952 / 2.414 | .160 / .141 |
| 10⁻⁹ | 21.91 / 24.22 | 3.624 / 2.902 | .215 / .190 |
| 10⁻⁸ | 154.13 / 178.13 | 4.374 / 4.254 | .215 / .190 |

¹ 4.2 / 5 cm³. The 10⁻⁹ cases consumed less than forecast. Every example
passes the wider task and idle criteria. The 2 µm match fails from the
10⁻¹⁰ point on. At 10⁻¹⁰ the 4.2 cm³ stack dissipates 1.62 µJ electrically
in the final 200 ms at **zero terminal voltage**. A short at shutdown
does not immediately reset the internal fields. Even an idle state with
little heating can have interfacial charge screening the polarization.

## Q207 · give the balancing support a time constant

Keep the conservative counterterm and add a 5 ms relaxing mode as in Q203.
Its additional fast modulus is a fraction of |T(0)| = 33.92 MPa. This is
a separate loss hypothesis from the absolute variation debit above. Include
10⁻¹⁰ S/m conduction and adjust the two voltages again.

| Fraction | Firm V¹ | Internal mechanical heat mW¹ | At 95% mW¹ | Peak error µm¹ | Both qualify |
|---:|---:|---:|---:|---:|---|
| 1% | 25.42 / 25.10 | 3.08 / 2.91 | 11.49 / 11.61 | .799 / .660 | Yes |
| 3% | 26.11 / 25.80 | 8.62 / 8.24 | 16.63 / 16.63 | .762 / .665 | Yes |
| 10% | 29.59 / 28.93 | 24.11 / 23.43 | 31.53 / 31.35 | .635 / .590 | Yes |
| 30% | 40.40 / 38.67 | 49.11 / 49.13 | 57.03 / 57.69 | 1.313 / .687 | **No** |

¹ 4.2 / 5 cm³. At 30% even the second design's 9.12 µm residual
bound and apparently excellent peak match conceal a bad release. At the
end of slot 4, the gaps are **−4.36 and +5.22 µm**. Both are still inside
the 20 µm attraction range. Both also fail the idle test. Measure the
entire gap, force and terminal current through the next pulse and cutoff.

All outputs are **Estimated**. Q204–207 met 16 of 20 coded conditions
(2, 5, 4, 5). The CN slot balance residuals were below 8.8 × 10⁻¹³ J,
the separate charge integrals agreed within 1.85 × 10⁻⁹ J and the independent
heating integrals within 3.4 × 10⁻¹¹ J. These are model checks. Actual
losses require measurements on the same mounted sample.
