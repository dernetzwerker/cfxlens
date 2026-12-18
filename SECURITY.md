# Security Policy

## Reporting a vulnerability

Please **do not open a public issue**. Use GitHub's private reporting instead:
**Security → Report a vulnerability** in this repository. You will get a response as soon as possible.

Include what you found, how to reproduce it and the affected version.

## Supported versions

Only the latest release receives fixes.

## Security design

CfxLens processes data that third parties (server owners) control. The following rules are
enforced in code and covered by tests:

| Area | Measure |
| --- | --- |
| Network | HTTPS only, fixed host allowlist (`src/cfx/http.rs`), redirects validated hop by hop, hard size and time limits |
| Direct queries | Opt-in only (`info.json`, `dynamic.json`, `players.json`; identifiers are never read). Private, loopback, link-local, CGNAT and documentation ranges are always blocked (no SSRF into your LAN), no redirects |
| IP protection | Optional Tor/SOCKS5/HTTP routing, fail-closed (no fallback to a direct connection), remote DNS via SOCKS5h, per-server Tor isolation, reverse DNS disabled while active |
| Untrusted text | Colour codes, control characters and Unicode bidi/zero-width characters are stripped before display or copy |
| Exports | CSV is protected against formula injection; raw JSON has invisible characters escaped |
| Parsing | Protobuf frames, JSON and PNG are size-limited; malformed input is skipped, never panics |
| Privacy | No telemetry, nothing written to disk, player identifiers are never read |
| Code | `unsafe_code = "forbid"`, Clippy with `-D warnings`, `cargo audit` in CI |
