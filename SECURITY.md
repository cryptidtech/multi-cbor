# Security Policy

## Supported Versions

| Version | Supported |
| ------- | --------- |
| 0.3.x   | :white_check_mark: |
| < 0.3   | :x: |

## Reporting a Vulnerability

Report vulnerabilities by email to dwg@linuxprogrammer.org. Do not file
public issues in this repo.

## CI Trust Model

The CI runs on self-hosted runners. Those runners execute code from
branches of this same repository, so a pushed branch builds on them
with repository-scoped permissions. The `if:` guards exclude forked
pull requests: a fork pull request never runs on the self-hosted pool.
The maintainers accept the remaining same-repository trust risk
(this records the accepted risk of audit finding XC-11).

## Security Review of 0.3.0

This document describes the security posture of the `multi-cbor` crate
0.3.0. It gives guidance for users on security considerations.

### Areas Reviewed

1. Canonical decoding. Hardened in 0.3.0.
   - The default configuration rejects non-canonical CBOR: indefinite
     lengths, overlong integer, length, and tag heads, non-shortest
     float encodings, and `Value` maps with duplicate or unsorted keys.
     Each rejection is a syntax error, so a parser cannot be steered
     into a different document by a non-canonical encoding.
   - Applications that need to read pre-canonical data call
     `Deserializer::config` with `DeserializerConfig::lenient()`, which
     restores the exact 0.2.0 acceptance. Every configuration knob
     stays explicit: `canonical(false)` turns the checks off, and
     `unlimited()` keeps the caps while disabling them.
   - Risk: Low. The checks run per item (head-byte compares), so the
     rejection path does not add meaningful work to parsing.

2. Byte and element budgets. Hardened in 0.3.0.
   - `from_reader` used to trust the declared lengths and allocate per
     container. Every allocation-sized read now passes a per-item cap
     (`max_bytes_len`, default 8 MiB) and a cumulative cap
     (`max_total_input`, default 64 MiB), on slice and reader paths
     alike, before any buffer grows.
   - The per-container limits (100,000 items) are multiplied by deeply
     nested containers; `max_total_elements` (default 10,000,000)
     bounds the aggregate count a single document may spend. Strict
     usage sets the tighter `strict()` preset (1 MiB input, 100,000
     elements).
   - Risk: Low. Budgets are checked with compares and saturating
     counters only.

3. Recursion. Hardened in 0.3.0.
   - `max_recursion_depth(0)` used to underflow; it now reports
     `RecursionLimitExceeded` instead of tripping an integer overflow.
   - Risk: None. The decode recursion stays inside the configured
     depth on every path.

4. `Value` equality ordering and tags. Hardened in 0.3.0.
   - Comparing two `Value`s used to re-serialize both sides, a
     quadratic slowdown on large containers. Comparison is now a
     structural walk pinned to the encoding order (length-first for
     strings, bytes, arrays, and maps; magnitude-first for integers;
     IEEE `total_cmp` for floats), so sorting stays linear-time at the
     container level and never panics, including tag values that carry
     no orderable payload.
   - The ambient tag state now restores the outer tag after an inner
     tag completes, so sibling fields cannot inherit a wrong tag.
   - Risk: Low. The structural walk is O(len) for unequal prefixes and
     the pinned order keeps `Value` sorts byte-ordered for canonical
     maps.

### CI and Audit Coverage

- `SECURITY.md`, `CHANGELOG.md`, the fuzz targets `fuzz_from_slice`
  and `fuzz_from_reader`, and the scheduled `cargo audit` and
  `cargo deny` runs are part of the 0.3.0 release; see
  `.github/workflows/audit.yml` and `.github/workflows/fuzz.yml`.
- The `alloc`-only feature set is tested in CI (`cargo test
  --no-default-features --features alloc --lib --tests`).
