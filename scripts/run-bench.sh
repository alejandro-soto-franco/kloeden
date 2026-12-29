#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BUILD_DIR="${BUILD_DIR:-$ROOT/build}"
RESULTS_DIR="${RESULTS_DIR:-$(mktemp -d "$ROOT/results/run.XXXXXXXX")}"
mkdir -p "$RESULTS_DIR"
RESULTS_DIR="$(realpath "$RESULTS_DIR")"
if compgen -G "$RESULTS_DIR/*.csv" >/dev/null; then
    echo "results directory already contains CSVs; choose a new run directory" >&2; exit 2
fi
export KLOEDEN_RESULTS_DIR="$RESULTS_DIR"
FIXTURES_DIR="$ROOT/fixtures"
export KLOEDEN_FIXTURES_DIR="$FIXTURES_DIR"
CORE="${CORE:-2}"

log() { printf '[run-bench] %s\n' "$*"; }

if ! command -v taskset >/dev/null 2>&1; then
    log "taskset not found; running without core pinning"
    TASKSET=(env)
else
    TASKSET=(taskset -c "$CORE")
fi

SCHEMES=(euler milstein taylor15)
CPP_TARGETS=(strict fast)
RUST_BENCHES=(
    gbm_euler gbm_milstein gbm_taylor15
    gbm_euler_elworthy gbm_milstein_elworthy
    gbm_digital_kernels
)

# 1. Generate fixtures.
log "step 1/5: gen-fixtures"
./scripts/gen-fixtures.sh

# 2. Build C++ if needed.
log "step 2/5: cmake configure"
cmake -S cpp -B "$BUILD_DIR" -DCMAKE_BUILD_TYPE=Release
log "step 2/5: cmake build"
cmake --build "$BUILD_DIR" -j "${BUILD_JOBS:-4}"

# 3. Run C++ benchmarks for each (scheme, target).
for scheme in "${SCHEMES[@]}"; do
    for target in "${CPP_TARGETS[@]}"; do
        bin="$BUILD_DIR/bench/bench_gbm_${scheme}_scalar_${target}"
        log "step 3/5: cpp-${target} ${scheme} bench"
        KLOEDEN_FIXTURES_DIR="$FIXTURES_DIR" KLOEDEN_RESULTS_DIR="$RESULTS_DIR" \
            "${TASKSET[@]}" "$bin" --benchmark_format=console
    done
done

# 3b. Run digital-kernel correctness bench (one binary emits two CSV rows).
log "step 3/5: cpp-strict digital kernels"
KLOEDEN_FIXTURES_DIR="$FIXTURES_DIR" KLOEDEN_RESULTS_DIR="$RESULTS_DIR" \
    "${TASKSET[@]}" "$BUILD_DIR/bench/bench_gbm_digital_kernels_strict"

# 4. Run Rust benchmarks.
for bench_name in "${RUST_BENCHES[@]}"; do
    log "step 4/5: rust ${bench_name}"
    KLOEDEN_RESULTS_DIR="$RESULTS_DIR" \
        "${TASKSET[@]}" cargo bench --locked --quiet --manifest-path rust/Cargo.toml -p kloeden-bench --bench "$bench_name"
done

# 5. Collate + verify.
log "step 5/5: collate"
log "step 5/5: verify"
python3 scripts/verify.py --results "$RESULTS_DIR" --fixture "$FIXTURES_DIR"
./scripts/replay.sh > "$RESULTS_DIR/replay.json"
python3 scripts/collate.py --results "$RESULTS_DIR" --fixture "$FIXTURES_DIR"

log "done: $RESULTS_DIR"
