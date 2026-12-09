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

`cargo run --release --example bench` (native, i9-13950HX, rustc 1.97.1; not a Workers measurement; median of 5 runs):

| input | bytes | Rust | Python `re` baseline | ratio |
| :--- | ---: | ---: | ---: | ---: |
| typical log line | 164 | 0.44 µs | 15.9 µs | 36x |
| 2 KB ASCII message | 2,025 | 5.9 µs | 163 µs | 28x |
| 3.7 KB non-ASCII message | 3,740 | 5.8 µs | 155 µs | 27x |

`bench/scrub_baseline.py` is the Python baseline (comparable rules, not byte-identical). Timings on a shared dev machine vary run to run; ratios are the point.

![Rust vs Python per call](docs/img/post3-fig4-bench.png)

v0.2.0 replaced a per-position prefix check that fell back to lower-casing the entire remainder of the string whenever byte 13 was not a char boundary. That is quadratic on non-ASCII input (2x the input, about 4x the time): on 146 KB of Japanese text the old check alone took 0.1 to 0.3 s per call depending on the run, versus about 0.3 to 0.5 ms for the whole new scrub. v0.2.1 additionally fixes the email masker so it replaces only the address, not the whole URL it appears in.

## Limits (read before relying on it)

This is a data-minimisation aid, **not** a PII detector and **not** a compliance control. By design and by test (`documented_gaps`) it does **not** catch JSON key/value pairs such as `{"password":"x"}`, card numbers, AWS key shapes, names, addresses or IP addresses. Scrub at the source where you can, and log less.

## Author

Chaitanya Bharath Gopu ([ORCID 0009-0004-2511-3850](https://orcid.org/0009-0004-2511-3850)). To cite this tool, use [CITATION.cff](CITATION.cff).

## License

Apache-2.0. © Chaitanya Bharath Gopu.
