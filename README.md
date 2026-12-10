# cf-tail-pii-scrubber

[![ci](https://github.com/gchaitanyabharath9/cf-tail-pii-scrubber/actions/workflows/ci.yml/badge.svg)](https://github.com/gchaitanyabharath9/cf-tail-pii-scrubber/actions/workflows/ci.yml) [![crates.io](https://img.shields.io/crates/v/cf-tail-pii-scrubber.svg)](https://crates.io/crates/cf-tail-pii-scrubber) [![license](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

A small, dependency-free Rust function that redacts common secrets from log lines before they are shipped. It is the scrubbing core of a Cloudflare [Tail Worker](https://developers.cloudflare.com/workers/observability/logs/tail-workers/) pipeline, extracted so it can be tested natively and compiled to `wasm32-unknown-unknown`.

```rust
use cf_tail_pii_scrubber::scrub_and_truncate;
let s = scrub_and_truncate("GET /cb?token=abc&ok=1 alice@example.com Bearer eyJhbGci");
assert_eq!(s, "GET /cb?token=[REDACTED]&ok=1 [REDACTED_EMAIL] Bearer [REDACTED]");
```

## What it redacts

- values of `token=`, `access_token=`, `code=`, `secret=`, `password=`, `api_key=`, `email=` when the key begins a token (after `?`, `&`, space or a quote, case-insensitive; `error_code=` is left alone);
- the value after `Bearer `;
- email-shaped words;
- messages are capped at 2,048 bytes on a char boundary.

## Tests and measurements

`cargo test`: 13 tests (all keys, case-insensitivity, token-boundary rule, emails inside URLs and with trailing punctuation, Unicode safety, truncation, idempotence, a many-`@` stress input, and the documented gaps below). The crate has `#![forbid(unsafe_code)]` and no dependencies. `cargo build --release --target wasm32-unknown-unknown` is checked in CI. `cargo run --example demo` prints before/after for realistic lines.

`cargo run --release --example bench` and `python bench/scrub_baseline.py`, on one machine (Intel i9-13950HX, Windows 11), rustc 1.97.1, Python 3.14.11; native, not a Workers measurement. Median of 5 runs each, re-measured 2026-12-10 while other programs were using the CPU, so the spread is large (min to max in brackets); raw output in [`upgrade-evidence/bench.txt`](upgrade-evidence/bench.txt):

| input | bytes | Rust | Python `re` baseline | ratio of medians |
| :--- | ---: | ---: | ---: | ---: |
| typical log line | 164 | 1.04 µs (0.44 to 1.22) | 22.3 µs (19.8 to 24.3) | 21x |
| 2 KB ASCII message | 2,025 | 19.0 µs (7.7 to 21.6) | 215 µs (206 to 224) | 11x |
| 3.7 KB non-ASCII message | 3,740 | 17.6 µs (9.1 to 20.2) | 191 µs (166 to 199) | 11x |

`bench/scrub_baseline.py` is the Python baseline (comparable rules, not byte-identical). Timings vary run to run; treat the ratios as rough. The chart below is from an earlier, quieter run (36x, 28x, 27x) and was not regenerated.

![Rust vs Python per call](docs/img/post3-fig4-bench.png)

v0.2.0 replaced a per-position prefix check that fell back to lower-casing the entire remainder of the string whenever byte 13 was not a char boundary. That is quadratic on non-ASCII input (2x the input, about 4x the time): on 146 KB of Japanese text the old check alone took 0.11 to 0.42 s per call depending on the run, versus about 0.4 to 1.2 ms for the whole new scrub (5 runs, same machine and conditions as above). v0.2.1 additionally fixes the email masker so it replaces only the address, not the whole URL it appears in.

## Limits (read before relying on it)

This is a data-minimisation aid, **not** a PII detector and **not** a compliance control. By design and by test (`documented_gaps`) it does **not** catch JSON key/value pairs such as `{"password":"x"}`, card numbers, AWS key shapes, names, addresses or IP addresses. Scrub at the source where you can, and log less.

## Author

Chaitanya Bharath Gopu ([ORCID 0009-0004-2511-3850](https://orcid.org/0009-0004-2511-3850)). To cite this tool, use [CITATION.cff](CITATION.cff).

## License

Apache-2.0. © Chaitanya Bharath Gopu.
