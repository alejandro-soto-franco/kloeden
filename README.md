# kloeden

![Rust · C++](https://img.shields.io/badge/Rust-C%2B%2B-26675f?style=flat-square)

Kloeden compares scalar SDE integrators in C++ and Rust on the same Brownian increments. The [Elworthy](https://github.com/alejandro-soto-franco/elworthy) JIT timings include random number generation. Read them separately from the fixed-input timings.

The benchmark accompanies [Kunita](https://github.com/alejandro-soto-franco/kunita) and takes its name from Peter Kloeden.

[Reproduce](#reproduce) · [Scope](#scope)

<img src="docs/readme/milstein.png" width="610" alt="The Milstein correction is zero at standardised increments of minus one and one. Between those points the correction is negative.">

One analytical step with $\sigma=0.2$ and $\Delta t=0.25$. Both [C++](cpp/src/gbm_milstein_scalar.cpp) and [Rust](rust/kloeden-bench/src/schemes.rs) use this correction. [Figure source](docs/readme/milstein.tex)

## Scope

| Lane | Workload | Input provenance |
|---|---|---|
| Strict C++ and hand-written Rust | Euler, Milstein, strong Taylor 1.5 on GBM | Identical immutable Brownian increments |
| Fast-math C++ | The same three schemes | Identical increments, distinct floating-point semantics |
| Elworthy 0.1.4 JIT | Euler and Milstein | Independent RNG, included in timing |
| Exact GBM likelihood score | Digital delta, C++ and Rust/Elworthy | Identical Brownian increments; no time-discretisation bias |

The hand-written Rust lane is not a call into Pathwise or Kunita. JIT timings are end-to-end, not an isolated kernel-speed ratio. Published receipts are finite conformance evidence, not a claim of universal accuracy or machine-independent throughput.

## Reproduce

Prerequisites: C++20 compiler with `std::format`, CMake, Google Benchmark, GoogleTest, OpenSSL, Rust 1.98, Python 3.11+.

On Fedora:

```bash
sudo dnf install -y gtest-devel google-benchmark-devel openssl-devel cmake gcc-c++ python3
```

Generate a deterministic fixture and check strict C++ against Rust terminal-by-terminal:

```bash
./scripts/gen-fixtures.sh
./scripts/replay.sh
```

Run the full benchmark, selecting an allowed CPU core:

```bash
CORE=2 ./scripts/run-bench.sh
```

Each full run gets its own results directory and reports the path. Results contain raw CSVs with fixture digest and RNG provenance, the fail-closed integrity check, an exact terminal replay receipt, and a generated Markdown report. The verification gate rejects missing, duplicate, nonfinite or mismatched rows.

See [methodology](docs/methodology.md) for the distinctions between arithmetic conformance, statistical checks and throughput.

## License

MIT OR Apache-2.0.
