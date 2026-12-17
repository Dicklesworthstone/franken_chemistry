# Replication packet: acoustic (primary scored test)

You receive only this file and `PROTOCOL.md`, the frozen protocol (SHA-256
ddf0c485b9864c9e0836d27f931ed19bbfdb4822cfc97c396b20c3a2f0ba4cf5, matching its freeze record).

## Data

The protocol's six papers ("listed in split.py"; you get the list here, not that program), by DOI:

- 10.1021/je060052p
- 10.1021/je900481e
- 10.1021/je0502142
- 10.1021/je030218b
- 10.1021/je0500330
- 10.1016/j.jct.2018.08.029

Each one is at `https://trc.nist.gov/ThermoML/<DOI>.json`, for example
`https://trc.nist.gov/ThermoML/10.1021/je060052p.json`. These are the only data files. Pure-liquid
controls come from the one-component data in these same documents, as the protocol describes.

## The claim to replicate

The protocol's "Estimates and scoring" section. Over every interior binary state the protocol retains, it
predicts three things from pure-liquid data only: density from additive volumes, refractive index from
volume-weighted Lorentz–Lorenz, and sound speed from a Wood-type volume average of pure isentropic
compressibilities combined with the predicted density. The outputs are:

1. the number of interior states scored, for each property and each paper;
2. for each primary method and each arithmetic control the protocol names, by paper, pooled over rows,
   and as the equal-paper mean: MAE, signed mean (prediction minus observation), worst absolute error,
   and the count within 5 kg/m³, 0.001 index units or 15 m/s;
3. Nomoto's additive molar sound velocity, scored the same way;
4. for each property, the protocol's verdict on whether the primary method beats each corresponding
   control on both pooled and equal-paper MAE.

The "Design trial" section (choosing a pair of binaries) is out of scope. Do not replicate it.

The original numbers are deliberately withheld. Report what you compute.
