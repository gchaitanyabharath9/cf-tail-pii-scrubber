//! cargo run --release --example bench
use cf_tail_pii_scrubber::{scrub, scrub_and_truncate};
use std::time::Instant;

/// The pre-fix approach: lowercase `rest[..13]` (falling back to the whole remainder when byte 13
/// is not a char boundary) at every position. Quadratic on non-ASCII input.
fn prefix_check_old(input: &str) -> usize {
    let (mut i, mut hits) = (0, 0);
    while i < input.len() {
        let rest = &input[i..];
        let lp = rest.get(..13).unwrap_or(rest).to_ascii_lowercase();
        if lp.starts_with("token=") {
            hits += 1;
        }
        i += rest.chars().next().unwrap().len_utf8();
    }
    hits
}

fn time<F: FnMut()>(mut f: F, n: usize) -> f64 {
    for _ in 0..n.min(20) {
        f();
    }
    let t = Instant::now();
    for _ in 0..n {
        f();
    }
    t.elapsed().as_secs_f64() * 1e6 / n as f64
}

fn main() {
    let typical = "GET https://api.example.com/cb?token=abc123&ok=1 user alice@example.com Bearer eyJhbGciOiJIUzI1NiJ9.payload.sig status=500 trace=00-4bf92f3577b34da6a3ce929d0e0e4736";
    let ascii_2k = "request handled ok id=1234 ".repeat(75);
    let cjk_2k = "日本語のログメッセージ ".repeat(110);
    println!("| input | bytes | us/call |\n|---|---|---|");
    for (name, s) in [
        ("typical log line", typical.to_string()),
        ("2 KB ASCII", ascii_2k),
        ("2 KB non-ASCII", cjk_2k.clone()),
    ] {
        println!(
            "| {name} | {} | {:.2} |",
            s.len(),
            time(
                || {
                    std::hint::black_box(scrub_and_truncate(&s));
                },
                20_000
            )
        );
    }
    let big = cjk_2k.repeat(40);
    let new_us = time(
        || {
            std::hint::black_box(scrub(&big));
        },
        200,
    );
    let old_us = time(
        || {
            std::hint::black_box(prefix_check_old(&big));
        },
        20,
    );
    println!(
        "\n{} KB non-ASCII: new scrub() {:.0} us; old prefix check alone {:.0} us ({:.0}x)",
        big.len() / 1024,
        new_us,
        old_us,
        old_us / new_us
    );

    // Scaling: input size vs time, old (quadratic) prefix check vs current linear scrub().
    println!(
        "
| KB | old us | new us |
|---|---|---|"
    );
    for reps in [5usize, 10, 20, 40, 80] {
        let b = cjk_2k.repeat(reps);
        let n = time(
            || {
                std::hint::black_box(scrub(&b));
            },
            200,
        );
        let o = time(
            || {
                std::hint::black_box(prefix_check_old(&b));
            },
            10,
        );
        println!("| {:.1} | {:.0} | {:.1} |", b.len() as f64 / 1024.0, o, n);
    }
}
