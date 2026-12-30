# Architecture

The library is one file, `src/lib.rs`, with no dependencies.

## Public items

- `scrub(input)`: returns a redacted copy.
- `scrub_and_truncate(input)`: `scrub`, then a cap at `MAX_MSG_BYTES` (2048) on a char boundary.

## Order of redaction

1. Values of the sensitive `key=` parameters, when the key starts a token.
2. The value after `Bearer ` (case-insensitive).
3. Email-shaped words (`mask_emails`).
4. AWS access key ids (`mask_aws_key_ids`).

The order matters: an address whose local part looks like a key id is masked as an email.

## Scope

It runs in linear time and matches text patterns only. JSON key/value pairs, card numbers,
names and addresses are not detected; see "Limits" in the README.

It is meant as the scrubbing core of a Cloudflare Tail Worker pipeline. The Worker itself is
not part of this repository.
