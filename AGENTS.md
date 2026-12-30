# AGENTS.md

Dependency-free log redaction function, native or `wasm32-unknown-unknown`. Rust 1.82 or newer.

## Build, test, lint

```sh
cargo test --locked --all-targets
cargo build --locked --release
cargo build --locked --release --target wasm32-unknown-unknown
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings

# fuzzing (nightly, cargo-fuzz 0.13.2)
cargo +nightly fuzz run scrub -- -max_total_time=60 -max_len=65536
```

## Layout

- `src/lib.rs`: the scrubber. `tests/scrub.rs`: its tests.
- `fuzz/`: the `scrub` fuzz target. `examples/`, `bench/`: demo and benchmarks.
- `.github/workflows/`: CI, fuzz, CodeQL and Scorecard.

## Scanning

- `cargo audit` (run by CI).
- CodeQL, fuzzing and OpenSSF Scorecard run from `.github/workflows/`.

The tools used for the last recorded scan are listed in [SECURITY.md](SECURITY.md).

A clean run shows that no known pattern was found, not that the code has no flaws.

## Rules for AI agents

- No dependencies and no `unsafe`.
- This is a data-minimisation aid, not a PII detector. Do not describe it as more.
- A change in what is redacted needs a test and an update to the README, including its limits.
- Do not delete, weaken or `#[ignore]` an existing test to make a change pass.
- Do not edit `LICENSE`. Do not commit or print secrets.
- Keep LF line endings (`.gitattributes`).
- Put only numbers and claims that a command or file in this repository supports.
- Commit, push, publish or merge only when the maintainer asks.
