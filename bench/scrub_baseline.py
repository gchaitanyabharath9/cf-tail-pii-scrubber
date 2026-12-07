"""Idiomatic Python (re) baseline for the scrubber: comparable rules, same three inputs.

Rules are equivalent in intent, not byte-identical to the Rust code (see README).
usage: python bench/scrub_baseline.py
"""
import re, timeit

KEY = re.compile(r"(?i)(?:(?<=^)|(?<=[?&\s\"']))(token|access_token|code|secret|password|api_key|email)=[^&\s\"']*")
BEARER = re.compile(r"(?i)\bBearer\s+\S+")
EMAIL = re.compile(r"[\w.+\-]+@[\w\-]+(?:\.[\w\-]+)+")
MAX = 2048


def scrub(s: str) -> str:
    s = KEY.sub(lambda m: m.group(1) + "=[REDACTED]", s)
    s = BEARER.sub("Bearer [REDACTED]", s)
    s = EMAIL.sub("[REDACTED_EMAIL]", s)
    b = s.encode()
    if len(b) > MAX:
        s = b[: MAX - 14].decode(errors="ignore") + "...[truncated]"
    return s


typical = "GET https://api.example.com/cb?token=abc123&ok=1 user alice@example.com Bearer eyJhbGciOiJIUzI1NiJ9.payload.sig status=500 trace=00-4bf92f3577b34da6a3ce929d0e0e4736"
ascii_2k = "request handled ok id=1234 " * 75
cjk_2k = "日本語のログメッセージ " * 110

assert scrub("GET /cb?token=abc&ok=1 alice@example.com Bearer eyJhbGci") == "GET /cb?token=[REDACTED]&ok=1 [REDACTED_EMAIL] Bearer [REDACTED]"
print("| input | bytes | us/call (Python re) |\n|---|---|---|")
for name, s in [("typical log line", typical), ("2 KB ASCII", ascii_2k), ("2 KB non-ASCII", cjk_2k)]:
    n = 20000
    us = min(timeit.repeat(lambda: scrub(s), number=n, repeat=5)) / n * 1e6
    print(f"| {name} | {len(s.encode())} | {us:.2f} |")
