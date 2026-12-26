use cf_tail_pii_scrubber::*;

#[test]
fn query_params_bearer_and_email() {
    let raw = "GET https://api.example.com/cb?token=secret123&ok=1 user alice@example.com Bearer eyJhbGciOi";
    let s = scrub_and_truncate(raw);
    for leaked in ["secret123", "alice@example.com", "eyJhbGciOi"] {
        assert!(!s.contains(leaked), "{leaked} leaked: {s}");
    }
    assert!(s.contains("token=[REDACTED]&ok=1"));
    assert!(s.contains("[REDACTED_EMAIL]"));
    assert!(s.contains("Bearer [REDACTED]"));
}
#[test]
fn every_listed_key_is_redacted() {
    for k in [
        "token",
        "access_token",
        "code",
        "secret",
        "password",
        "api_key",
        "email",
    ] {
        let s = scrub(&format!("/x?{k}=VALUE&keep=1"));
        assert_eq!(s, format!("/x?{k}=[REDACTED]&keep=1"), "{k}");
    }
}
#[test]
fn keys_match_case_insensitively() {
    assert_eq!(scrub("/x?TOKEN=abc&a=1"), "/x?TOKEN=[REDACTED]&a=1");
    assert_eq!(
        scrub("authorization: BEARER abc.def"),
        "authorization: BEARER [REDACTED]"
    );
}
#[test]
fn key_must_start_a_token() {
    // `error_code=` and `mytoken=` must not be treated as `code=` / `token=`.
    assert_eq!(scrub("error_code=42"), "error_code=42");
    assert_eq!(scrub("mytoken=abc"), "mytoken=abc");
}
#[test]
fn emails() {
    assert_eq!(
        scrub("mail bob@corp.io, carol@x.org;"),
        "mail [REDACTED_EMAIL], [REDACTED_EMAIL];"
    );
    assert_eq!(scrub("not an email: a@b"), "not an email: a@b");
    assert_eq!(scrub("@nolocal.com"), "@nolocal.com");
}
#[test]
fn unicode_is_preserved_and_never_panics() {
    assert_eq!(
        scrub("héllo wörld ✓ token=ü&x=日本"),
        "héllo wörld ✓ token=[REDACTED]&x=日本"
    );
    let nasty = "é".repeat(5000) + " token=abc";
    assert!(!scrub(&nasty).contains("abc"));
}
#[test]
fn truncation_is_bounded_and_char_safe() {
    let s = scrub_and_truncate(&"日".repeat(3000));
    assert!(s.len() <= MAX_MSG_BYTES);
    assert!(s.ends_with("...[truncated]"));
    assert_eq!(scrub_and_truncate("short"), "short");
}
#[test]
fn scrubbing_is_idempotent() {
    let once = scrub("a?token=abc Bearer xyz me@x.io");
    assert_eq!(scrub(&once), once);
}
/// Known, documented gaps (see README "Limits"). If you fix one, flip the assertion.
#[test]
fn documented_gaps() {
    assert!(
        scrub(r#"{"password":"hunter2"}"#).contains("hunter2"),
        "JSON key/value pairs are not redacted"
    );
    assert!(
        scrub("card 4111111111111111").contains("4111111111111111"),
        "card numbers are not detected"
    );
}

/// Obviously fake ids, joined at run time so secret scanners stay quiet.
fn fake_key_id(prefix: &str) -> String {
    [prefix, "FAKEFAKE", "FAKE2345"].concat()
}

#[test]
fn aws_access_key_ids() {
    for prefix in ["AKIA", "ASIA"] {
        let id = fake_key_id(prefix);
        assert_eq!(scrub(&id), "[REDACTED_AWS_KEY_ID]");
        let line = format!("id={id}, again \"{id}\" é{id}.");
        let s = scrub_and_truncate(&line);
        assert_eq!(
            s,
            "id=[REDACTED_AWS_KEY_ID], again \"[REDACTED_AWS_KEY_ID]\" é[REDACTED_AWS_KEY_ID]."
        );
        assert_eq!(scrub(&s), s);
        assert_eq!(scrub(&format!("{id}@example.com")), "[REDACTED_EMAIL]");
    }
}

#[test]
fn tokens_that_only_resemble_aws_key_ids_are_left_alone() {
    let id = fake_key_id("AKIA");
    for keep in [
        format!("{id}A"),        // longer
        format!("{id}_x"),       // longer
        format!("X{id}"),        // not at a word start
        id[..19].to_string(),    // shorter
        id.replace('2', "1"),    // 1 is outside A-Z and 2-7
        id.to_ascii_lowercase(), // wrong case
    ] {
        assert_eq!(scrub(&keep), keep);
    }
}

#[test]
fn email_inside_a_url_does_not_swallow_the_url() {
    assert_eq!(
        scrub("POST /reset?token=abc&user=alice@example.com 302"),
        "POST /reset?token=[REDACTED]&user=[REDACTED_EMAIL] 302"
    );
}
#[test]
fn email_with_trailing_period_and_unicode_local_part() {
    assert_eq!(
        scrub("contact bob@example.org."),
        "contact [REDACTED_EMAIL]."
    );
    assert_eq!(
        scrub("ユーザー@example.jp failed"),
        "[REDACTED_EMAIL] failed"
    );
}
#[test]
fn bare_at_signs_are_left_alone() {
    assert_eq!(scrub("@everyone a@b @@ x@y"), "@everyone a@b @@ x@y");
}
#[test]
fn many_at_signs_stay_fast_and_safe() {
    let s = "a@".repeat(50_000);
    let _ = scrub(&s);
}
