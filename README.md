# cf-tail-pii-scrubber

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

`cargo test`: 9 tests (all keys, case-insensitivity, token-boundary rule, emails, Unicode safety, truncation, idempotence, and the documented gaps below). `cargo build --release --target wasm32-unknown-unknown` is checked in CI.

`cargo run --release --example bench` (native, i9-13950HX, rustc 1.97.1; not a Workers measurement): a typical 164-byte log line takes 1.2 µs, a 2 KB ASCII message 8.6 µs, 3.7 KB of non-ASCII text 7.8 µs.

v0.2.0 replaced a per-position prefix check that fell back to lower-casing the entire remainder of the string whenever byte 13 was not a char boundary. That is quadratic on non-ASCII input: on 146 KB of Japanese text the old check alone took 96 ms versus 0.35 ms for the whole new scrub (≈274×).

## Limits (read before relying on it)

This is a data-minimisation aid, **not** a PII detector and **not** a compliance control. By design and by test (`documented_gaps`) it does **not** catch JSON key/value pairs such as `{"password":"x"}`, card numbers, AWS key shapes, names, addresses or IP addresses. Scrub at the source where you can, and log less.

## License

Apache-2.0. © Chaitanya Bharath Gopu.
