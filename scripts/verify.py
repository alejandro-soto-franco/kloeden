#!/usr/bin/env python3
"""Fail-closed integrity gate for one complete, freshly generated benchmark run."""
from __future__ import annotations
import argparse
import csv
import math
from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parent.parent
SCHEMES = ("euler", "milstein", "taylor15")
TOL_STDERRS = 4.0
SHARED = ("cpp-strict", "cpp-fast", "rust-hand-rolled")
EXPECTED = {(i, s, "none") for i in SHARED for s in SCHEMES}
EXPECTED |= {("elworthy", s, "none") for s in SCHEMES[:2]}
EXPECTED |= {(i, "exact", p) for i in ("cpp-strict", "rust-hand-rolled") for p in ("digital_naive", "digital_bel")}
EXPECTED |= {("elworthy", "exact", "digital_bel")}

def validate(directory: Path, meta: dict) -> dict:
    rows = {}
    for path in sorted(directory.glob("*.csv")):
        with path.open() as f:
            for r in csv.DictReader(f):
                key = (r["impl"], r["scheme"], r["payoff"])
                if key in rows or key not in EXPECTED:
                    raise ValueError(f"duplicate or unexpected row {key}")
                if r["width"] != "scalar" or r["process"] != "gbm":
                    raise ValueError(f"unexpected width/process {key}")
                if (int(r["n_paths"]), int(r["n_steps"])) != (meta["n_paths"], meta["n_steps"]):
                    raise ValueError(f"fixture dimensions differ {key}")
                if r["fixture_sha256"] != meta["sha256"]:
                    raise ValueError(f"fixture hash differs {key}")
                rng = "independent-elworthy" if key[0] == "elworthy" and key[-1] == "none" else "shared"
                if r["rng"] != rng:
                    raise ValueError(f"RNG provenance disagrees {key}")
                nums = [float(r[k]) for k in ("mc_mean","mc_stderr","ns_per_path_step","paths_per_s")]
                if not all(math.isfinite(x) for x in nums) or nums[1] < 0:
                    raise ValueError(f"nonfinite metric or negative SE {key}")
                if r["payoff"] == "none":
                    if nums[2] <= 0 or nums[3] <= 0 or not math.isclose(nums[2]*nums[3], 1e9, rel_tol=1e-10):
                        raise ValueError(f"invalid throughput {key}")
                elif nums[2:] != [-1.0, -1.0]:
                    raise ValueError(f"digital row must not claim timing {key}")
                rows[key] = nums[:2]
    missing = EXPECTED - rows.keys()
    if missing:
        raise ValueError(f"missing rows: {sorted(missing)}")
    # These are common-input implementations, so MC uncertainty is irrelevant.
    for s in SCHEMES:
        a = rows[("cpp-strict",s,"none")]
        b = rows[("rust-hand-rolled",s,"none")]
        c = rows[("cpp-fast",s,"none")]
        for name, other in [("Rust",b), ("fast-math",c)]:
            if not all(math.isclose(x,y,rel_tol=1e-10,abs_tol=1e-12) for x,y in zip(a,other)):
                raise ValueError(f"shared-fixture discrepancy {s}: {name} {a} vs {other}")
    # Independently generated JIT paths: compare statistical estimates only.
    for s in SCHEMES[:2]:
        a = rows[("cpp-strict",s,"none")]
        b = rows[("elworthy",s,"none")]
        if abs(a[0]-b[0]) > TOL_STDERRS*math.hypot(a[1],b[1]):
            raise ValueError(f"independent RNG means disagree {s}: {a} vs {b}")
    t, x0 = meta["t"],meta["x0"]
    if not (math.isfinite(t) and t>0 and math.isfinite(x0) and x0>0):
        raise ValueError("invalid fixture horizon or x0")
    d2 = (0.05-0.5*0.2**2)*math.sqrt(t)/0.2
    analytic=math.exp(-0.5*d2*d2)/(math.sqrt(2*math.pi)*x0*0.2*math.sqrt(t))
    bel_ref=rows[("cpp-strict","exact","digital_bel")]
    for key,(mean,se) in rows.items():
        if key[-1]=="digital_naive" and (mean,se)!=(0.0,0.0):
            raise ValueError(f"naive pathwise nonzero {key}")
        if key[-1]=="digital_bel":
            if abs(mean-analytic)>TOL_STDERRS*se:
                raise ValueError(f"exact GBM BEL estimate outside finite statistical control {key}")
            # Elworthy uses a different standard-error normalization; means must
            # agree numerically on shared terminals, not necessarily bitwise.
            if not math.isclose(mean,bel_ref[0],rel_tol=1e-12,abs_tol=1e-14):
                raise ValueError(f"common-input BEL mean differs {key}")
    return {"rows":len(rows),"analytic_delta":analytic,"fixture_sha256":meta["sha256"]}

def main() -> int:
    parser=argparse.ArgumentParser()
    parser.add_argument("--results",type=Path,default=ROOT/"results")
    parser.add_argument("--fixture",type=Path,default=ROOT/"fixtures")
    args=parser.parse_args()
    try:
        meta=tomllib.loads((args.fixture/"brownian_increments.meta").read_text())
        import hashlib
        digest=hashlib.sha256((args.fixture/"brownian_increments.bin").read_bytes()).hexdigest()
        if digest!=meta["sha256"]:
            raise ValueError("fixture hash mismatch")
        print("verify: OK",validate(args.results,meta))
    except (OSError, ValueError, KeyError) as error:
        print(f"verify: FAIL: {error}")
        return 1
    return 0

if __name__=="__main__":
    raise SystemExit(main())
