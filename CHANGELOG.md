# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### CI

- Added a macOS build job covering aarch64-apple-darwin and x86_64-apple-darwin on the self-hosted macOS runner pool.

- Added the `Audit` workflow (`cargo audit` and `cargo deny check advisories bans sources`) on a weekly cron, the `Fuzz` workflow with the `fuzz_from_slice` and `fuzz_from_reader` targets on a weekly cron, the `alloc`-only test target, and Dependabot updates for the pinned GitHub Actions.

## [0.3.2] - 2026-12-30

### Security

- X4: the CI toolchains are pinned explicitly. The MSRV job states
  `toolchain: 1.99.1` on the action snapshot, runs `cargo +1.99.1
  check`, and prints `rustc +1.99.1 --version`; the fuzz job states
  `toolchain: nightly`.
- XC-16: the audit workflow adds the license gate, running `cargo deny
  check advisories bans licenses sources` on the weekly cron.
- XC-15: the manifest lints forbid `unsafe` code
  (`unsafe_code = "forbid"`).
- XC-11: SECURITY.md documents the CI trust model: the self-hosted
  runners execute code from branches of this repository, forked pull
  requests do not run, and the maintainers accept this risk.
- XC-14: the root and `fuzz/` lockfiles are committed, so the resolved
  dependency versions ride the repository and CI audits the exact
  versions the builds use.

## [0.3.1] - 2026-12-27

### CI

- Updated the pinned `actions/checkout` GitHub Action from 4.4.0 to 7.0.1 (PR #9).
- Updated the pinned `dtolnay/rust-toolchain` GitHub Action to `e3de266d830a87de7ef0d2a8fd0427848d6e58f1` (PR #10).

## [0.3.0] - 2026-12-24

### Security

This release applies the security audit. The deserializer is
canonical-strict by default; data that used to decode keeps decoding
through the new `DeserializerConfig::lenient()` preset. See `SECURITY.md`.

- MC-02: the default configuration now rejects non-canonical CBOR:
  indefinite lengths, overlong integer, length, and tag heads,
  non-shortest float encodings (half, single, and double), and `Value`
  maps with duplicate or unsorted keys. The new syntax error codes are
  `IndefiniteLengthForbidden`, `NonMinimalEncoding`, and
  `NonShortestFloat`; duplicate and unsorted `Value` map keys report
  generic errors. `canonical(false)` on a configuration turns the
  checks off.
- MC-01: every allocation-sized read checks the new `max_bytes_len`
  cap (default 8 MiB per byte-string or text item) and the new
  cumulative `max_total_input` budget (default 64 MiB), on the slice
  and reader paths alike. Previously the reader path trusted the
  declared length.
- MC-04: the new `max_total_elements` budget (default 10,000,000)
  bounds the aggregate element count one document may spend, so deeply
  nested containers can no longer multiply the per-container limits;
  `ElementBudgetExceeded` reports the exhaustion.
- MC-03: `max_recursion_depth(0)` now reports
  `RecursionLimitExceeded` instead of underflowing the depth counter.
- MC-05: the ambient tag state restores the outer tag after an inner
  tag completes, so sibling values no longer observe a stale tag.
- MC-06: comparing two `Value`s no longer re-serializes both sides.
  Ordering is a structural walk pinned to the encoding order
  (length-first strings, bytes, arrays, and maps; magnitude-first
  integers; IEEE `total_cmp` floats), so sorting large containers
  stays linear.
- MC-09: `Value::cmp` no longer panics on tag values that carry no
  orderable payload; the internal hidden variant orders strictly last.
- MC-08: removed the dead `src/cid.rs` module copy.
- MC-07: added `SECURITY.md`, the `alloc`-only CI test target, the
  `tags` feature test target, and the fuzz targets. `Error` now
  implements `core::error::Error` on every feature set, so the
  alloc-only test build compiles.
- Updated `serde_json` in the locked development graph to pick up the
  criterion advisory fixes.

### Breaking changes

While this crate is pre-1.0, the following behaviors changed for all
callers of the default configuration (0.2.0 default → 0.3.0 default):

- Non-canonical CBOR (indefinite lengths, overlong heads, non-shortest
  floats, duplicate or unsorted `Value` map keys) is rejected. Use
  `DeserializerConfig::lenient()` to restore the 0.2.0 acceptance.
- The default depth preset keeps 128, but `strict()` now sets a
  1,000-item container limit, a 1 MiB input cap, an 8 MiB byte
  -string cap, and a 100,000-element budget; `unlimited()` disables
  the caps and raises the depth to 255 while keeping canonical
  checking on. Callers of the previous `strict()`/`unlimited()`
  presets must re-review their budgets.
- `Value: Ord` is pinned to the encoding order; the previous
  re-serialization-based comparison is gone.

## [0.2.0] - 2026-10-08


### Changed

- Raised `rust-version` from 1.85 to 1.99. The CI MSRV job pins 1.99.0 and the README MSRV lines read 1.99. This is a minor release under the 0.x rule (bump of the leftmost nonzero digit): a raised MSRV is possibly breaking per the Cargo book rules.
- Fixed the clippy 0.1.99 `useless_format` finding in `tests/value.rs`. No public API changes.

## [0.1.2] - 2026-08-17

### Fixed

- Restored `no_std` build on `thumbv6m-none-eabi` (and other `no_std` targets) by declaring the `half` dependency with `default-features = false` and forwarding the `std`/`alloc` features of `multi-cbor` to `half`. Previously `half = "2.7"` enabled `half`'s default `std` feature unconditionally, so `cargo build --no-default-features --target thumbv6m-none-eabi` linked `std` into a target that does not provide it, failing the `Ensure no_std` CI job with `E0463: can't find crate for std`.

## [0.1.1] - 2026-08-17

### Added

- `src/cid.rs` with the `Cid` struct, `Builder`, `EncodedCid` and `LegacyEncodedCid` type aliases, and the `SIGIL` multicodec constant. The type implements `EncodeIntoBuffer`, `EncodeInto`, `TryDecodeFrom`, `Null`, `CodecInfo`, and `EncodingInfo` and supports v0, v1, v2, and v3 CIDs with binary and base-encoding round-tripping. Staged behind not-yet-wired module plumbing; not yet re-exported from the crate root.

## [0.1.0] - 2026-08-12

### Added

- Initial standalone release of `multi-cbor` on crates.io.
- `tags` cargo feature for [DAG-CBOR] tag round-tripping. When the feature is on, the `Tagged<T>` helper, the `current_cbor_tag()` accessor, and the `TagGuard` RAII thread-local state record CBOR tags during serialization and restore them during deserialization. When the feature is off, the same API compiles but tags are always `None`. This mirrors the behavior the BetterSign workspace needed for IPLD DAG-CBOR encoding. The `tags` feature implies `std` because it uses `thread_local!` and `std::cell::RefCell` for the tag-state plumbing.
- `unsealed_read_write` cargo feature, kept from upstream. It exposes the `read::Read` and `write::Write` traits so external callers can build custom `Deserializer` and `Serializer` input and output sources.
- `alloc` cargo feature for `no_std` + `alloc` builds. It enables `from_slice` and `to_vec` without `std`.
- `no_std` support. With `default-features = false` the crate builds without `std`. The `std` feature enables `from_reader`, `to_writer`, and the `Value` module.
- `[lints.clippy]` config in `Cargo.toml` with `pedantic`, `nursery`, and `cargo` groups. `multiple_crate_versions` is allowed (the `syn 2.x`/`3.x` split clears when the ecosystem upgrades). Crate-level `#![allow(...)]` suppresses stylistic lints where the idiomatic CBOR encoding pattern conflicts with the lint; each allow has a comment explaining why.

### Fixed

- Fixed `no_std` build. Upstream `serde_cbor` did not build with `--no-default-features`. Two `std::mem::take` calls in `src/read.rs` (`MutSliceRead::clear_buffer` and `MutSliceRead::take_buffer`) used `std::mem` unconditionally. Changed to `core::mem::take`, which is available in `no_std`.
- Fixed `no_std` + `tags` build. The `tags` feature used `std::cell::RefCell` and `thread_local!`, which are not in `core` or `alloc`. The `tags` feature now implies `std` in `Cargo.toml`, so `--no-default-features --features tags` pulls in `std` automatically.
- Replaced `std::convert::Into::into` with `core::convert::Into::into` in `src/ser.rs` (15 sites) so the serializer's `map_err` calls compile under `no_std`.
- Replaced `s.len().is_multiple_of(2)` (stable since Rust 1.87) with `s.len() % 2 == 0` in `tests/std_types.rs` to honor the declared MSRV of 1.85.
- Renamed `_msg` parameters to `msg` in `Error::message` (both the `unsealed_read_write` and `not(unsealed_read_write)` variants) and added `let _ = msg;` in the `no_std` branch. The underscore prefix triggered `clippy::used_underscore_binding` when the `std` branch used the value.
- Removed unnecessary `Result` wrapping from `StructSerializer::skip_field_inner` and `StructSerializer::end_inner`. The call sites now wrap with `Ok(())`. `end_inner` keeps `self` by value (annotated `#[allow(clippy::unused_self)]`) to consume the serializer and prevent further field writes after `end`.
- Replaced `for tag in get_tag()` with `if let Some(tag) = get_tag()` in `Serializer::serialize_newtype_struct` to clear `for_loops_over_fallibles`.

### Changed

- Forked from the archived upstream `serde_cbor` 0.7.0 crate. The crate is renamed from `serde_cbor` to `multi-cbor`. All `use serde_cbor::...` references now use `use multi_cbor::...`.
- Updated the crate `repository` field to `https://github.com/cryptidtech/multi-cbor`.
- Updated the `description` field to mention DAG-CBOR tags support.
- Set the MSRV to 1.85.
- Replaced the `serde = { workspace = true }` workspace dependency with a direct `serde = { version = "1.0", default-features = false, features = ["alloc"] }` runtime dependency.
- Dropped the `bs-multibase`, `bs-multicid`, `bs-multicodec`, `bs-multihash`, `bs-multitrait`, and `bs-multiutil` dev-dependencies. These were only used by the `cid_linked_list` example, which is removed. The remaining tests, benches, and examples do not need them.
- Dropped the `cid_linked_list` example. It depended on `bs-*` workspace crates. It will be re-pointed at the standalone `multi-cid` crate in a later release.
- Repointed the bench and example paths from the BetterSign workspace `../../benches/serde_cbor/` and `../../examples/serde_cbor/` locations to the local `benches/` and `examples/` directories.

### Notes

- This is a fork of the archived upstream [`serde_cbor`](https://github.com/pyfisch/cbor) crate. Upstream has been unmaintained since 2021. The fork keeps the MIT OR Apache-2.0 license. The rename to `multi-cbor` avoids the `serde_cbor` crate name on crates.io, which the archived upstream still owns.
- The `tags` feature is the reason this fork exists. Upstream ignored CBOR tags during deserialization and refused to emit them during serialization. The `tags` feature adds the thread-local tag plumbing that DAG-CBOR needs.

[DAG-CBOR]: https://github.com/ipld/carbites/blob/main/dag-cbor.md

[0.1.0]: https://github.com/cryptidtech/multi-cbor/releases/tag/v0.1.0

[0.1.1]: https://github.com/cryptidtech/multi-cbor/releases/tag/v0.1.1

[0.1.2]: https://github.com/cryptidtech/multi-cbor/releases/tag/v0.1.2

[0.2.0]: https://github.com/cryptidtech/multi-cbor/releases/tag/v0.2.0