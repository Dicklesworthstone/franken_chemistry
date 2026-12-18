# Competing phases at the three cooling baths

Run `python3 -IB -Werror route_phases.py` here. The JSON register identifies the
M, T and C components by the same identities as the [clearing calculation](CLEARING.md).
The order is L-menthol, thymol and 1-decanol. Atom counts are in carbon, hydrogen,
oxygen order. The carrier and both dry solutes are candidates for separate crystals.

The [binary diffraction study](https://pubs.acs.org/doi/abs/10.1021/acs.cgd.1c00306)
motivates two M:T compounds and separate solid-solution candidates for M in the T
host and in the 1:3 host. No ternary composition range, Gibbs energy or phase
assignment follows from the binary paper. Retain unassigned solids and liquid splits
as competitors. The register lists the missing observations and excludes none.

For fixed dry occupancy, normalize g_s and p μ_M + q μ_T on the same 101 kPa,
pure-liquid reference and temperature. Divide their formula difference by p+q
once for a per-constituent margin. Check the component counts and a separate
formula total. In the [synthetic test](ROUTE_COCRYSTAL.md), 3 M and 2 T molecules
per formula give C50H88O5. Both pure margins are positive while the 3:2 margin
is −16 to −4 J/mol of formula, or −3.2 to −0.8 J/mol of constituents. Vacancies,
occluded liquid and substitution require separate site and mass balances.

The [two-history assay](ROUTE_HISTORY.md) accepts the register's solid labels.
A persistent additional solid rejects the single-liquid target. For an unresolved
composition, repeat the phase assay and mass balance before comparing enthalpies.
