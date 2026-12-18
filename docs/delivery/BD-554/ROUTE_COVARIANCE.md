# What can three concentration contrasts determine?

Run `python3 -IB -Werror route_covariance.py --example` for the synthetic 1:2:1
mixture. Without flags the script accepts one JSON input following `example()`.
Results concern a single homogeneous state at 281.15 K and 101 kPa.

Use (x_M,x_T) with x_C = 1−x_M−x_T. First remove density modes and establish that
changing isotopic contrast does not change the state. Use dimensionless intensities
normalized to bᵀ S b with S = N Cov(x) in the exchange ensemble limit, or the
corresponding small-wavevector concentration spectrum. At fixed counts the strictly
zero mode is unavailable. Extrapolate linearly in q² from two distinct positive q
values in inverse nm. Supply individual intensity radii and separate intercept errors
for finite volume and neglected curvature. Two points alone cannot establish those bounds.

Each dyad contributes (b₁²,2b₁b₂,b₂²). The three rotated rows have infinity-norm
condition number 3904/625. Rational elimination returns S_MM = 3/16, S_MT = −1/8,
S_TT = 1/4. A Gaussian expansion of the composition weight around equilibrium gives
the restricted molar Hessian H = RT S⁻¹. For the ideal example H/RT has diagonal 8, 6
and off-diagonal 4. With errors, every corner must be positive definite.
Concavity of log determinant on that cone bounds the denominator from below.
The inverse intervals are conservative. Rank loss yields a specific new contrast.
The output contains no global stability, mechanism or heat claim.
