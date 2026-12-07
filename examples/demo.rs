//! Before/after for a few realistic log lines. Run: cargo run --example demo
use cf_tail_pii_scrubber::scrub_and_truncate;

fn main() {
    let lines = [
        "GET /oauth/cb?code=4/0AfJoh&state=xyz 200",
        "POST /reset?token=abc123&user=alice@example.com 302",
        "auth failed Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.payload.sig",
        "retry error_code=42 mytoken=keepme status=500",
        "ユーザー taro@example.jp が password=hunter2 で失敗",
        r#"{"password":"hunter2","card":"4111111111111111"}"#,
    ];
    for l in lines {
        println!("IN : {l}\nOUT: {}\n", scrub_and_truncate(l));
    }
}
