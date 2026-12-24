# Where the quiet-muscles assumptions came from

[Study](README.md) · [Material slate](PORTFOLIO.md) · [Reproduction guide](REPLAY.md)

The earlier research session was **RS-20261224-quiet-muscles**. Its H numbers
name hypotheses, T numbers name tests, R numbers refer to results and D numbers
identify decisions. These were private working notes. The names below identify
the originals for collaborators who have them. Each section also points to the
inputs and calculations included here. Replaying them needs no session archive.
All device examples below are conditional model estimates.

## Material slate

The idea comparison (`DUELING_WIZARDS_REPORT.md`), the later first-finger
analysis (`analyses/first_finger.md`) and the research index (`EE_CAMPAIGN.md`)
supply the starting proposals. The [portfolio](PORTFOLIO.md) maps the 13
material ideas, ten mechanical ideas and ten later controls to concrete tests.

## Mechanism

The next-experiment review **D-002** questioned whether a change in length
and charge identifies sliding. A hinge can imitate those signals. The proposed
one-strip test (`analyses/new_hypotheses.md`) calls for independent changes
to wiring and mechanical direction. See the [molecular controls](MOLECULES.md)
and [same-specimen protocol](COUPON.md).

## Load paths

The load-path review **D-003** separates electrical reversal, motion under load,
release and transfer to a support. T-013 and T-014 motivate the
[reciprocal measurement](COUPON.md). T-015 uses an ordinary electrically
compressed pad as a control for the [polar mechanism](POLAR.md). The two
reviews each used a document named `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`
in their respective sessions.

## Release

The T-015 supplement (`load-paths/release.md`) changed the charge waveform
without changing the mounting. The shoulder reduces charge before the final
ramp. The [command comparison](shoulder.py) and [Q29 results](shoulder.json)
test whether it still works with an attractive interface. [Contact](CONTACT.md)
explains the different criteria for zero force, separation and full escape.

## Handoff

The T-016 transfer model (`load-paths/handoff.md`) begins with a weight already
supported. It asks how much of the reaction is missing as a second support
takes over. See the [nominal transfer](handoff.py), [tapered schedules](taper.py)
and [independent mechanical check](arm_bridge.py). None tests a powered lift.

## Stack sizing

The T-020 comparison in *A fingertip for touch, a support for carrying*
(`load-paths/virtual.md`) estimated stack size using a charge prescribed per
original electrode area. The [frame calculation](FRAME.md) explains the exposed
inputs and links to the published film data. The [loaded test](COMPRESSION.md)
defines the charge convention, model family and target resistance. The
[annulus inputs](annulus.py) keep the tensile and free-expansion conditions separate.

## Two-mass model

The earlier `load-paths/network_stroke.py` used two masses and a unilateral
contact. The [pulse comparison](PULSE.md) specifies its two-level command,
initial gap, cutoff and reference peaks. [The local implementation](compression_pulse.py)
and [Q219 reference](pulse_study.json) let a reader check that transfer before
adding relaxation or carrying the state into a [longer train](TRAIN.md).
