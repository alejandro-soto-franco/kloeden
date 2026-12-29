#!/usr/bin/env bash
# Common-input conformance, independent of timing and Monte Carlo uncertainty.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fixture="${KLOEDEN_FIXTURES_DIR:-$ROOT/fixtures}"
c++ -std=c++20 -O3 -ffp-contract=off -Wall -Wextra -Wpedantic -Icpp/include \
    cpp/tests/replay.cpp cpp/src/buffer.cpp cpp/src/gbm_{euler,milstein,taylor15}_scalar.cpp \
    -lcrypto -o "$tmp/cpp"
"$tmp/cpp" "$fixture" > "$tmp/cpp.bin"
cargo run --locked --quiet --release --manifest-path rust/Cargo.toml -p kloeden-bench --bin replay -- "$fixture" > "$tmp/rust.bin"
cmp "$tmp/cpp.bin" "$tmp/rust.bin"
python3 - "$fixture" "$tmp/cpp.bin" <<'PY'
import hashlib, json, pathlib, sys, tomllib
fixture, output = map(pathlib.Path, sys.argv[1:])
meta = tomllib.loads((fixture/'brownian_increments.meta').read_text())
raw = output.read_bytes()
assert len(raw) == 3*meta['n_paths']*8
print(json.dumps({'scope': 'finite strict C++ and hand-written Rust terminal bits; not an SDE proof',
                  'fixture_sha256': meta['sha256'], 'terminal_sha256': hashlib.sha256(raw).hexdigest(),
                  'n_paths': meta['n_paths'], 'n_steps': meta['n_steps'],
                  'schemes': ['euler', 'milstein', 'taylor15'], 'exact_terminal_comparisons': 3*meta['n_paths']}, indent=2))
PY
