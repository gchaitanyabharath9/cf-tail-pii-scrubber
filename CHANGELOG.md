# Changelog

## Unreleased
- Formatting (`cargo fmt`) and a lint-clean build (`clippy -D warnings`); CI now checks fmt, clippy, an MSRV build, `cargo audit` and the wasm32 build.
- Declared `rust-version = "1.82"`.
- CI: CodeQL analysis of the Rust code on pull requests, pushes to main and weekly.

## 0.2.1 - 2026-12-06
- The email masker redacts only the address; `#![forbid(unsafe_code)]`; Python baseline, scaling benchmark, demo and diagrams.

## 0.2.0 - 2026-12-06
- Real implementation: query-secret, Bearer-token and email redaction with a token-boundary rule, truncation, Unicode safety.

## 0.1.0 - 2026-12-06
- Initial Apache-2.0 release.
