# Replication packet: pressure (primary scored test)

You receive only this file and `PROTOCOL.md`, the frozen protocol (SHA-256
54143c75d2312d5544a66195f424fa8f37b0f0fce6c5d93c768fd35be6e5ac3b, matching its freeze record).

## Data

The six ThermoML documents the protocol uses, by DOI:

- 10.1016/j.tca.2015.12.010
- 10.1016/j.fluid.2014.09.007
- 10.1016/j.fluid.2013.10.024
- 10.1016/j.fluid.2016.01.044
- 10.1016/j.fluid.2015.09.038
- 10.1016/j.jct.2016.05.008

Each one is at `https://trc.nist.gov/ThermoML/<DOI>.json`, for example
`https://trc.nist.gov/ThermoML/10.1016/j.tca.2015.12.010.json`. These are the only data files. Pure-component
inputs (melting temperatures, fusion enthalpies, methods) come from these same documents, as the protocol
describes.

## The claim to replicate

The protocol's primary scored test. For each of the six papers it gives a predicted liquidus temperature,
from the protocol's primary physical calculation, for every interior solid-liquid equilibrium row the
protocol retains. Each prediction is scored against the measured temperature. The outputs are:

1. for each paper: the number of retained interior rows, the MAE of the primary model, the MAE of the
   mole-weighted linear interpolation control, and the protocol's success verdict for that paper;
2. the eutectic temperatures the protocol scores separately: their count and their errors, as the protocol
   defines them;
3. the pooled row count and anything else the protocol names as a primary endpoint.

The prospective engineering decision (the two-compartment ester screen) is out of scope. Do not
replicate it.

The original numbers are deliberately withheld. Report what you compute.
