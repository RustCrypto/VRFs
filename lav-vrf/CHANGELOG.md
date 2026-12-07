# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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
