# Methodology

The fixture generator emits row-major little-endian f64 Brownian increments and a TOML sidecar. Both C++ and Rust check extent, positive finite parameters, time consistency, SHA-256 and increment finiteness before decoding to owned immutable buffers. Fixture setup is outside the timed kernels.

## Common-input arithmetic

Strict C++ is compiled without fast-math or floating-point contraction. The hand-written Rust kernels use matching operation grouping. The standalone replay emits every terminal's little-endian bits for all three schemes; the byte streams must match exactly. This is a finite comparison, not a proof for arbitrary inputs or compiler targets.

Fast-math C++ is a separate lane: reassociation and vectorization may change the arithmetic. Its aggregate statistics are compared against the strict common-input results using numerical, not Monte Carlo, tolerances.

Elworthy's JIT Euler and Milstein lanes sample independently, and the reported timing includes RNG and estimator work. Independent sample means are compared statistically using the combined standard error. They are not common-input arithmetic conformance or pure-kernel speed comparisons.

## Digital delta

For exact GBM with positive initial value and volatility, terminal state
`X_T = X_0 exp((mu - sigma²/2) T + sigma W_T)` and fixed strike K, the likelihood score is `1{X_T > K} W_T/(T sigma X_0)`. The benchmark evaluates this exact terminal rather than using Euler with an exact-process score. The analytic delta at K=X_0 is `phi((mu - sigma²/2) sqrt(T)/sigma)/(X_0 sigma sqrt(T))`. A naive pathwise derivative of the indicator is zero almost surely and misses the boundary term. The finite seeded experiment compares against the analytic delta within four estimated standard errors; this is not a universal bound.

## Timing

Single-threaded pinned CPU where available, 20 timed repetitions per row, median elapsed time reported. C++ fast-math and strict builds and Rust compiler/backend are identified. The benchmark does not claim universal throughput or a speedup independent of hardware, compiler, arithmetic semantics and RNG cost.
