# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.3 (2026-12-14)
### Changed
- Refactor LaV, LANES+, and LANES around the proof equations. Separate the
  rounding witness, public relation, prover responses, and Fiat-Shamir
  transcript, and reuse the public hash prefix across proving attempts ([#44])
- Document how compact proofs round the LANES commitment and use hints to
  recover the high parts of the masks. Add tests for rounding boundaries
  and hint recovery ([#44])

[#44]: https://github.com/RustCrypto/VRFs/pull/44

## 0.1.2 (2026-12-10)
### Security
- Warn against long-term use of all current profiles. One reported upper bound
  on the probability of a non-invertible challenge difference is about 2⁻⁷⁰.
  We plan to replace the parameters to restore the target of about 2⁻⁹⁰ ([#41])

### Added
- `ProvingKey::prove` uses the system RNG when the `getrandom` feature is enabled
  ([#38])
- Tests comparing LANES and LANES+ NTT products with coefficient-domain
  multiplication, and a `cargo checkct` probe for LANES quartic multiplication
  ([#34], [#35])

### Changed
- Use `module-lattice` 0.2.6 for the LANES field definition and pointwise NTT
  multiplication modulo `p` in LANES+ ([#34], [#39])
- Share radix-2 NTT stages between LANES and LANES+ and use Plantard reduction
  for LANES quartic products ([#36], [#37])
- Document the experimental compact proof protocol in rustdoc and cite the
  ACISP 2026 ring VRF paper in the README ([#33], [#40])

[#33]: https://github.com/RustCrypto/VRFs/pull/33
[#34]: https://github.com/RustCrypto/VRFs/pull/34
[#35]: https://github.com/RustCrypto/VRFs/pull/35
[#36]: https://github.com/RustCrypto/VRFs/pull/36
[#37]: https://github.com/RustCrypto/VRFs/pull/37
[#38]: https://github.com/RustCrypto/VRFs/pull/38
[#39]: https://github.com/RustCrypto/VRFs/pull/39
[#40]: https://github.com/RustCrypto/VRFs/pull/40
[#41]: https://github.com/RustCrypto/VRFs/pull/41

## 0.1.1 (2026-12-07)
### Added
- Canonical little-endian byte encodings and checked coefficient constructors
  for `VerifyingKey` and `Output`. Supply the public parameters separately
  when decoding a verifying key ([#25])
- Proof generation on AArch64, using a portable Gaussian sampler that matches
  the AVX2 sampler bit for bit ([#26])
- Known-answer tests for key and output encodings and Gaussian sampler rounding
  boundaries, plus `cargo checkct` coverage on x86-64 and AArch64 ([#29]
- Opt-in `hazmat::Lav128Compact` proof-size experiment. The Rust prover produces
  11.4kB proofs on the three C reference inputs. The security of this construction
  is unknown ([#30])

### Changed
- Consolidate the internal LANES and LANES+ modules under `lanes` and include
  the `checkct` hooks in the published crate ([#31])

[#25]: https://github.com/RustCrypto/VRFs/pull/25
[#26]: https://github.com/RustCrypto/VRFs/pull/26
[#29]: https://github.com/RustCrypto/VRFs/pull/29
[#30]: https://github.com/RustCrypto/VRFs/pull/30
[#31]: https://github.com/RustCrypto/VRFs/pull/31

## 0.1.0 (2026-12-06)
Initial release
