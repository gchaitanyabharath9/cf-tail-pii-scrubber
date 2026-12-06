pub fn scrub_email(s: &str) -> String { if s.contains("@") { "[REDACTED_EMAIL]".into() } else { s.into() } }
#[cfg(test)] mod tests { use super::*; #[test] fn t() { assert_eq!(scrub_email("a@b.com"), "[REDACTED_EMAIL]"); } }
