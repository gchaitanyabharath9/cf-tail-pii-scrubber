#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        // Must never panic, and the capped form must respect the documented limit.
        let _ = cf_tail_pii_scrubber::scrub(s);
        let capped = cf_tail_pii_scrubber::scrub_and_truncate(s);
        assert!(capped.len() <= cf_tail_pii_scrubber::MAX_MSG_BYTES);
    }
});
