# Packaged-crate consumer check

This independent Rust workspace demonstrates the `rstim` 0.4.1 and `rmatching`
0.4.1 registry APIs with zero Python runtime dependencies.

## Default consumer check

Run the minimal single-threaded smoke binary (used by `tools/check_crate_consumer.py`):

```sh
cargo run --manifest-path examples/rust-consumer/Cargo.toml --release
```

Expected output:

```text
validated Bell parity and 128/128 observable predictions
```

## Multi-threaded sampling and MWPM decoding pipeline

Run the companion `parallel_pipeline` binary to parse a `.stim` circuit, extract
a decomposed DEM, and sample + decode across worker threads with deterministic
per-thread seeds:

```sh
cargo run --manifest-path examples/rust-consumer/Cargo.toml --release --bin parallel_pipeline -- \
  --shots 20000 --threads 4 --seed 7
```

Pass `--circuit path/to/circuit.stim` to run against your own `.stim` file.
See [`docs/showcases/rust-library-parallel-pipeline.md`](../../docs/showcases/rust-library-parallel-pipeline.md)
for the full walkthrough and negative-control checks.

## Local checkout override

To test against an unpublished local checkout of this repository instead of
crates.io, add a temporary `[patch.crates-io]` section to `Cargo.toml` (or pass
`--config` flags on the command line):

```toml
[patch.crates-io]
rstim = { path = "../../rstim" }
rmatching = { path = "../../rmatching" }
```

Maintainers can build the default consumer program entirely from real `.crate`
archives:

```sh
python3 tools/check_crate_consumer.py --repo-root . --target-dir target
```
