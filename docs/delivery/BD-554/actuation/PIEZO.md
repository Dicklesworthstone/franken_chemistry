# Direct crystal actuation misses the receiver target

**A strong blocked force would be misleading.** Four modeled polar CN
packings can produce a blocked stress *norm* of 0.207–0.490 MPa at 10 MV/m.
Yet even their best linear extension bound is only **8.23 µm over 75 mm**.
A 5 cm³ example has at most **0.086 mJ** of field-induced elastic energy on
this calculation. The reference receiver alone needs **1,500 µm and 0.933 mJ**.
A lossless lever could trade travel against force, with the energy shortfall
remaining. The required innovation would have to change the material's
electromechanical response or the energy source.

[Prior packing and entropy tests](COMPETITION.md) · [Pre-recorded tests](PIEZO_FORECAST.md) ·
[Linear and finite-field solver](piezoelectric.py) · [Scoring](piezo.py) · [Receipt](piezo.json)

This calculation takes the eight lowest sampled polar and compensating
structures separately. It asks what each **uncut, unsupported** crystal would
do if that packing were available. The [pivot and strip](PIVOT.md) hypothesis
assigns a new soft motion to a cut structure. No such motion is present here.
All figures are **Estimated** for static, rigid molecules at the fine cutoff.

## What the wires would measure

Let F map the reference material to the current lattice, μ be the sum of
the two molecular moments in the current frame, V₀ the undeformed cell volume,
and J the determinant of F. The laboratory polarization is μ/(JV₀).
The dipole contribution to electric displacement referred to the material
faces is F⁻¹μ/V₀. The latter includes the change of plate area and normal.
If every charge follows the lattice affinely, μ becomes Fμ₀, and the
material-face quantity stays constant. This is the
[proper piezoelectric distinction](https://arxiv.org/abs/cond-mat/9903137)
applied to explicitly neutral rigid groups with assigned charges. No
quantum polarization or electronic crystal susceptibility is calculated.

Use a Kelvin basis of six orthonormal symmetric strain components. A gauge
with the first molecule fixed leaves nine internal degrees of freedom,
three antisymmetric deformations that turn the lattice relative to that
molecule, three relative translations and three turns of the other molecule.
Write the mechanical Hessian in energy per reference volume as H and the
derivative of the material-face quantity as M. With s denoting strain and
i the internal variables, eliminate the latter by solving

    L = −Hᵢᵢ⁻¹ Hᵢₛ
    C = Hₛₛ + Hₛᵢ L
    e = Mₛ + Mᵢ L
    d = C⁻¹ eᵀ.

The fixed-strain dielectric increment MᵢHᵢᵢ⁻¹Mᵢᵀ agrees with the independent
[uniform rigid-mode calculation](vibration.json) to 2.39 × 10⁻¹⁰ in relative
permittivity. The smallest relaxed elastic eigenvalues span 1.46–3.92 GPa.
Every largest eigenvalue exceeds 14 GPa. The full response and the reduced
reciprocal solution agree. A high elastic stiffness suppresses d even when
e looks promising.

## Give the crystal every favorable field direction

The table uses maximum singular values. The maximizing stress, strain and
energy directions need not coincide. The current-density column uses a fixed
lab orientation with no macroscopic rotation. The proper column gives the
charge response at the moving electrodes.

| Polar packing | Current-density slope, C/m² | Proper e, C/m² | d, pm/V | Travel ceiling, µm | Elastic energy, mJ | k² |
|---|---:|---:|---:|---:|---:|---:|
| Buffered, MMFF94 | .05577 | .03458 | 10.97 | 8.22 | .0855 | .01265 |
| Buffered, Gasteiger | .02833 | .02065 | 3.86 | 2.89 | .0186 | .00278 |
| 12–6, MMFF94 | .07530 | .04895 | 7.71 | 5.78 | .0718 | .01066 |
| 12–6, Gasteiger | .03449 | .02250 | 8.84 | 6.63 | .0470 | .00701 |

Each longitudinal strain is bounded by the Frobenius norm of the full
strain, which is bounded by the largest singular value of d times the
reference field strength. At fixed field, the elastic energy difference
between blocked and free deformation is ½ Eᵀ e C⁻¹ eᵀ E per volume. Use its
largest possible value across field directions. Normalizing the matrix
e C⁻¹ eᵀ by the zero-stress permittivity, including the assumed 3ε₀
background, yields the maximum squared coupling k². It is a linear
coupling measure and supplies no cycle efficiency claim. This comparison
does not constrain a resonant system driven for many cycles.

The compensating structures give proper e below 6.46 × 10⁻¹⁰ C/m². With
inversion symmetry, a first-order electromechanical coupling would violate
the symmetry. Their positive dielectric response in Q195 does not change
this. The small numerical residue is consistent with the solver tolerances.

## Check polarity using the finite-deformation problem

For reference field E solve for all 15 coordinates with electrical enthalpy
density

    −E · F⁻¹μ/V₀ − (3ε₀/2) J |F⁻ᵀE|².

Track ±5 and ±10 MV/m, with the field along the leading linear free-strain
axis in the polar examples and along the original x direction otherwise.
Report the stretch tensor relative to its zero-field state. The odd part is
half the signed difference. The even part is half the sum after removing
the zero-field value. All 32 nonzero points retain positive local curvature.

- The odd polar strain vector at 10 MV/m agrees with the tangent prediction
  to within 1.46 × 10⁻⁵ in relative norm.
- The opposing examples have odd strain norms below 10⁻¹⁵ and even strain
  norms from 1.51 × 10⁻⁷ to 4.98 × 10⁻⁷ at that field.
- Doubling the reference field multiplies the even norm by 3.9999–4.0001.

The experimental discriminator is a polarity-reversing force or shear
signal after electrical and mechanical blanks, measured along with current
under imposed shear. A quadratic attraction can move a sample while
contributing no such first-order term. Use the [one-film protocol](COUPON.md)
to test reciprocity and loss. A positive odd response alone would not
establish this molecular origin.

Q196–199 met 17 of 20 conditions (3, 4, 5, 5). The model omits thermal
expansion, anharmonic response, bond deformation, charge redistribution,
defects and electrical failure. None of the fields are operating limits.
