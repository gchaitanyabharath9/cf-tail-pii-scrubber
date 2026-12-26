#![forbid(unsafe_code)]
//! Dependency-free log scrubber.
//!
//! Redacts, in this order:
//! 1. values of sensitive `key=` parameters (`token`, `access_token`, `code`, `secret`,
//!    `password`, `api_key`, `email`) when the key starts a token (after `?`, `&`, space or a quote);
//! 2. the value after `Bearer ` (case-insensitive);
//! 3. email-shaped words (`local@domain.tld`);
//! 4. AWS access key ids (`AKIA` or `ASIA` and 16 characters from `A-Z` and `2-7`, as a whole word).
//!
//! It is a data-minimisation aid, not a PII detector: see the "Limits" section of the README.
//! No allocation beyond the output `String`; runs in linear time.

/// Upper bound on a shipped log message, in bytes.
pub const MAX_MSG_BYTES: usize = 2048;

const SENSITIVE_KEYS: &[&[u8]] = &[
    b"token=",
    b"access_token=",
    b"code=",
    b"secret=",
    b"password=",
    b"api_key=",
    b"email=",
];

fn starts_with_ci(hay: &[u8], at: usize, pat: &[u8]) -> bool {
    hay.len() >= at + pat.len() && hay[at..at + pat.len()].eq_ignore_ascii_case(pat)
}

fn is_local(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-')
}

fn is_domain(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '.' | '-')
}

/// Redact secrets and emails from `input`.
pub fn scrub(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < bytes.len() {
        let at_boundary = i == 0 || matches!(bytes[i - 1], b'?' | b'&' | b' ' | b'"' | b'\'');
        if at_boundary {
            if let Some(key) = SENSITIVE_KEYS.iter().find(|k| starts_with_ci(bytes, i, k)) {
                out.push_str(&input[i..i + key.len()]);
                out.push_str("[REDACTED]");
                i += key.len();
                while i < bytes.len()
                    && !matches!(bytes[i], b'&' | b' ' | b'"' | b'\'' | b'\n' | b'\r')
                {
                    i += 1;
                }
                continue;
            }
        }
        if starts_with_ci(bytes, i, b"bearer ") {
            out.push_str(&input[i..i + 7]);
            out.push_str("[REDACTED]");
            i += 7;
            while i < bytes.len() && !matches!(bytes[i], b' ' | b'"' | b'\'' | b'\n' | b'\r' | b',')
            {
                i += 1;
            }
            continue;
        }
        // `i` is always on a char boundary: we only ever skip ASCII delimiters or whole chars.
        let ch = input[i..].chars().next().expect("i < len");
        out.push(ch);
        i += ch.len_utf8();
    }
    mask_aws_key_ids(mask_emails(&out))
}

/// Replace each whole-word AWS access key id with a marker. Runs after the email
/// masker, so an address whose local part looks like a key is still masked whole.
fn mask_aws_key_ids(s: String) -> String {
    const LEN: usize = 20;
    let bytes = s.as_bytes();
    let is_word = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_';
    let mut out = String::new();
    let (mut last, mut i) = (0, 0);
    while i + LEN <= bytes.len() {
        let token = &bytes[i..i + LEN];
        if (token.starts_with(b"AKIA") || token.starts_with(b"ASIA"))
            && token[4..]
                .iter()
                .all(|b| matches!(b, b'A'..=b'Z' | b'2'..=b'7'))
            && !bytes[..i].last().is_some_and(is_word)
            && !bytes.get(i + LEN).is_some_and(is_word)
        {
            // The token is ASCII, so both cuts are on char boundaries.
            out.push_str(&s[last..i]);
            out.push_str("[REDACTED_AWS_KEY_ID]");
            i += LEN;
            last = i;
        } else {
            i += 1;
        }
    }
    if last == 0 {
        return s;
    }
    out.push_str(&s[last..]);
    out
}

/// Replace each `local@domain.tld` with a marker, touching only the address itself.
/// Linear time: every scan stops at the nearest non-address character (including another `@`).
fn mask_emails(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let (mut last, mut search) = (0, 0);
    while let Some(rel) = s[search..].find('@') {
        let at = search + rel;
        let mut start = at;
        for (i, c) in s[last..at].char_indices().rev() {
            if is_local(c) {
                start = last + i;
            } else {
                break;
            }
        }
        let mut end = at + 1;
        for (i, c) in s[at + 1..].char_indices() {
            if is_domain(c) {
                end = at + 1 + i + c.len_utf8();
            } else {
                break;
            }
        }
        while end > at + 1 && matches!(s.as_bytes()[end - 1], b'.' | b'-') {
            end -= 1; // a trailing sentence period is not part of the domain
        }
        let domain = &s[at + 1..end];
        if start < at && domain.contains('.') && !domain.starts_with('.') {
            out.push_str(&s[last..start]);
            out.push_str("[REDACTED_EMAIL]");
            last = end;
            search = end;
        } else {
            search = at + 1;
        }
    }
    out.push_str(&s[last..]);
    out
}

/// Scrub, then cap at [`MAX_MSG_BYTES`] on a char boundary, appending a truncation marker.
pub fn scrub_and_truncate(input: &str) -> String {
    const MARK: &str = "...[truncated]";
    let s = scrub(input);
    if s.len() <= MAX_MSG_BYTES {
        return s;
    }
    let mut end = MAX_MSG_BYTES - MARK.len();
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{MARK}", &s[..end])
}
