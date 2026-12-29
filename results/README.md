# Run artifacts

The runner creates a new `run.*` directory for every execution and rejects pre-existing CSVs in an explicitly selected output directory. Each CSV binds its rows to the shared fixture digest and declares RNG provenance. The generated `results.md` and `replay.json` belong to that particular run.

See [methodology](../docs/methodology.md) for the verification scope.
