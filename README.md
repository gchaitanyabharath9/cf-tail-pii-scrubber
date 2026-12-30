# cf-tail-pii-scrubber

[![ci](https://github.com/gchaitanyabharath9/cf-tail-pii-scrubber/actions/workflows/ci.yml/badge.svg)](https://github.com/gchaitanyabharath9/cf-tail-pii-scrubber/actions/workflows/ci.yml) [![crates.io](https://img.shields.io/crates/v/cf-tail-pii-scrubber.svg)](https://crates.io/crates/cf-tail-pii-scrubber) [![license](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![docs.rs](https://docs.rs/cf-tail-pii-scrubber/badge.svg)](https://docs.rs/cf-tail-pii-scrubber)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/gchaitanyabharath9/cf-tail-pii-scrubber/badge)](https://securityscorecards.dev/viewer/?uri=github.com/gchaitanyabharath9/cf-tail-pii-scrubber)

A small, dependency-free Rust function that redacts common secrets from log lines before they are shipped. It is the scrubbing core of a Cloudflare [Tail Worker](https://developers.cloudflare.com/workers/observability/logs/tail-workers/) pipeline, extracted so it can be tested natively and compiled to `wasm32-unknown-unknown`.

```rust
use cf_tail_pii_scrubber::scrub_and_truncate;
let s = scrub_and_truncate("GET /cb?token=abc&ok=1 alice@example.com Bearer eyJhbGci");
assert_eq!(s, "GET /cb?token=[REDACTED]&ok=1 [REDACTED_EMAIL] Bearer [REDACTED]");
```

## Install

```bash
cargo add cf-tail-pii-scrubber
```

No dependencies; builds for native targets and `wasm32-unknown-unknown`.

## What it redacts

- values of `token=`, `access_token=`, `code=`, `secret=`, `password=`, `api_key=`, `email=` when the key begins a token (after `?`, `&`, space or a quote, case-insensitive; `error_code=` is left alone);
- the value after `Bearer `;
- email-shaped words;
- AWS access key ids: `AKIA` or `ASIA` followed by 16 characters from `A-Z` and `2-7`, as a whole word (letters, digits or `_` on either side stop the match);
- messages are capped at 2,048 bytes on a char boundary.

## Tests and measurements

`cargo test`: 15 tests (all keys, case-insensitivity, token-boundary rule, emails inside URLs and with trailing punctuation, Unicode safety, truncation, idempotence, a many-`@` stress input, and the documented gaps below). The crate has `#![forbid(unsafe_code)]` and no dependencies. `cargo build --release --target wasm32-unknown-unknown` is checked in CI. `cargo run --example demo` prints before/after for realistic lines.

`cargo run --release --example bench` and `python bench/scrub_baseline.py`, on one machine (Intel i9-13950HX, Windows 11), rustc 1.97.1, Python 3.14.11; native, not a Workers measurement. Median of 5 runs each (min to max in brackets), measured 2026-12-10, before 0.3.0 added AWS access key id redaction; raw output in [`upgrade-evidence/bench.txt`](upgrade-evidence/bench.txt):

| input | bytes | Rust | Python `re` baseline | ratio of medians |
| :--- | ---: | ---: | ---: | ---: |
| typical log line | 164 | 0.34 µs (0.31 to 0.46) | 16.6 µs (16.2 to 17.2) | 49x |
| 2 KB ASCII message | 2,025 | 5.6 µs (5.5 to 5.8) | 161 µs (160 to 165) | 29x |
| 3.7 KB non-ASCII message | 3,740 | 5.7 µs (5.6 to 5.9) | 138 µs (136 to 229) | 24x |

`bench/scrub_baseline.py` is the Python baseline (comparable rules, not byte-identical). Timings vary run to run, and the sub-microsecond Rust figure for the short line is the least stable; treat the ratios as rough. The chart below is from an earlier run (36x, 28x, 27x) and was not regenerated.

![Rust vs Python per call](docs/img/post3-fig4-bench.png)

v0.2.0 replaced a per-position prefix check that fell back to lower-casing the entire remainder of the string whenever byte 13 was not a char boundary. That is quadratic on non-ASCII input (2x the input, about 4x the time): on 146 KB of Japanese text the old check alone took about 0.10 s per call (median of 5 runs, 0.102 to 0.105 s), versus about 0.23 ms (0.22 to 0.29 ms) for the whole new scrub (same machine as above). v0.2.1 additionally fixes the email masker so it replaces only the address, not the whole URL it appears in.

## Limits (read before relying on it)

This is a data-minimisation aid, **not** a PII detector and **not** a compliance control. By design and by test (`documented_gaps`) it does **not** catch JSON key/value pairs such as `{"password":"x"}`, card numbers, AWS secret access keys or session tokens (only the access key id is matched), names, addresses or IP addresses. Scrub at the source where you can, and log less.

## Security

Report vulnerabilities privately, as described in [SECURITY.md](SECURITY.md).

## Author

Chaitanya Bharath Gopu ([ORCID 0009-0004-2511-3850](https://orcid.org/0009-0004-2511-3850)). To cite this tool, use [CITATION.cff](CITATION.cff).

## License

Apache-2.0. © Chaitanya Bharath Gopu.
