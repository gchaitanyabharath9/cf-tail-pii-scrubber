# Changelog

## Unreleased

### Security scan, 2026-12-29 (not released)

- fix(security): address the 2026-12-28 scan findings (#19)
- chore(deps): bump the github_actions group with 4 updates (#20)


## 0.3.0 - 2026-12-27
- Redact AWS access key ids (`AKIA…` / `ASIA…`, whole words only) as `[REDACTED_AWS_KEY_ID]`.
- CI: CodeQL analysis of the Rust code on pull requests, pushes to main and weekly.

## 0.2.2 - 2026-12-24
No change to what the scrubber redacts: the source changes are formatting only.
- Formatting (`cargo fmt`) and a lint-clean build (`clippy -D warnings`); CI now checks fmt, clippy, an MSRV build, `cargo audit` and the wasm32 build.
- Declared `rust-version = "1.82"`; `homepage` and `documentation` links added to the package metadata.
- README: install section and status badges; benchmark figures re-measured with min to max ranges and stated as one machine.

## 0.2.1 - 2026-12-06
- The email masker redacts only the address; `#![forbid(unsafe_code)]`; Python baseline, scaling benchmark, demo and diagrams.

## 0.2.0 - 2026-12-06
- Real implementation: query-secret, Bearer-token and email redaction with a token-boundary rule, truncation, Unicode safety.

## 0.1.0 - 2026-12-06
- Initial Apache-2.0 release.
