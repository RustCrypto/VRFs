# [RustCrypto]: LaV (Lattice VRF)

[![Crate][crate-image]][crate-link]
[![Docs][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
[![License][license-image]](#license)
[![MSRV][msrv-image]](#minimum-supported-rust-version)
[![Project Chat][chat-image]][chat-link]

Pure Rust implementation of LaV, a stateless lattice-based verifiable random
function (VRF) designed for post-quantum security.

[Documentation][docs-link]

## About

LaV lets the holder of a secret key compute a pseudorandom value for a message
and prove to anyone with the public key that it is the correct value for that
message. The key can be used for many messages without keeping track of previous
evaluations. Evaluating the same message twice under the same key gives the same
value, even though the two proofs can differ.

LaV hashes the message to a vector, takes its inner product with the secret key,
and rounds the result. A zero-knowledge proof lets the verifier check this
computation using the public key. The construction is described in
[*Efficient Hybrid Exact/Relaxed Lattice Proofs and Applications to Rounding and
VRFs*][paper] by Muhammed F. Esgin, Ron Steinfeld, Dongxi Liu, and Sushmita Ruj
(CRYPTO 2023).

Jie Xu, Muhammed F. Esgin, and Ron Steinfeld use LaV to build a ring VRF.
A verifier can check that a member of a public set of keys produced the output
without learning which member did so.
[*Lattice-Based Ring Verifiable Random Functions* (ACISP 2026)][ring-vrf]

## Parameter sets

**NOTE: Do not use the current LaV parameters for long-term applications.**
All profiles in this crate share provisional base parameters. A LaV author
reports that one upper bound on the probability of a non-invertible challenge
difference is about 2⁻⁷⁰. The target for that bound is about 2⁻⁹⁰.
We are working on revised parameters to restore that margin and expect to
retire the current set soon.

`Lav128` implements the parameter set in Raymond K. Zhao's [reference C source
at `6d8a10c`][reference]. Section 6.5 of Esgin et al., ePrint 2022/141
(September 1, 2023 revision), explains the choices. The C files pin the
exact primes and bounds used for interoperability. The name refers to the paper's
security parameter λ = 128. [Paper, §6.5][parameters]

| Component | Reference parameters | C source |
| --- | --- | --- |
| LaV | Secret rank ℓ = 40, public rank n = 48, rounding bits k = 26 | [lav.h][lav-header] |
| Prover rejection | Maximum absolute low part = 33,523,200 | [lav.c][lav-bound] |
| LANES+ ring | Degree d = 32, q₀ = 61, p = 2,281,701,377, q = q₀ · p | [lanes_plus_rq.h][ring-header] |
| LANES | Degree d̂ = 128, q̂ = 67,112,897, n̂ = 6, ℓ̂ = 7, challenge weight = 44 | [lanes_rqhat.h][lanes-header] |

`PublicParams<Lav128>` holds the matrices sampled during setup for this set.
Different public seeds give different matrices under the same parameters.
The [canonical C generator and vectors][kat-commit] record separate seeds for
setup, key generation, and proof generation. The Rust tests compare the keys,
VRF values, proof coefficients, and verification decisions to those vectors.

The opt-in `experimental-packed` feature adds `Lav128Packed`. It uses the same
setup, keys, and VRF evaluations as `Lav128` and stores each proof as a byte
string. The three C reference proofs pack to 16,693, 16,676, and 16,680 bytes.
RustCrypto defines this wire format. The 2023 LaV paper assumes additional
commitment compression in its proof-size estimate. See the [format and KAT
provenance][packed].

The separate `hazmat` feature adds `hazmat::Lav128Compact`. It derives the
inner challenges from the transcript, rounds the top commitment, and sends
hints in place of seven response polynomials. The same three inputs give
11,430, 11,423, and 11,447-byte proofs. This is a RustCrypto proof-size
experiment with unknown security. Use disposable keys. [Protocol and vectors][compact]

## Usage

`Lav128` selects the parameters used by the reference implementation. Enable
the `getrandom` feature to generate keys and proofs with the operating system RNG.

```rust
use lav_vrf::{Generate, Lav128, ProvingKey};

let key = ProvingKey::<Lav128>::generate();
let (output, proof) = key.prove(b"message")?;
key.verifying_key().verify(b"message", &output, &proof)?;
# Ok::<(), Box<dyn core::error::Error>>(())
```

To supply your own RNG, use `ProvingKey::generate_from_rng` and
`ProvingKey::prove_with_rng`.

For keys that share a public setup, generate `PublicParams::<Lav128>` once and
call `params.generate_key_from_rng(rng)` for each key. Each call draws a fresh
32-byte secret seed and reuses the expanded matrices. The public seed returned
by `params.seed()` can be distributed to other participants, who can reconstruct
the same setup with `PublicParams::from_seed`.

## Status

This crate is an experimental [C2Rust] translation of
[Raymond K. Zhao's C implementation][reference]. `Lav128` and `Lav128Packed` accept inner
LANES challenges supplied by the prover. The paper derives verifier challenges
from the transcript using Fiat–Shamir. Soundness against untrusted provers
has not been established for the implemented transcript. [Paper, §2.1][paper] ·
[Reference transcript][packed]

The [known-answer tests][kats] check key generation, proof generation, and
proof verification against the C implementation on 32-bit x86, x86-64, and
AArch64. Proof generation is available on x86, x86-64, and AArch64. On x86,
`prove_with_rng` checks for AVX2, FMA, and SSE4.1 and returns
`Err(UnsupportedCpu)` if a required feature is unavailable. AArch64 uses a
portable Gaussian sampler that matches the AVX2 sampler bit for bit. On other
architectures `prove_with_rng` returns `Err(UnsupportedCpu)`.

The LANES transform modulo 67,112,897 uses `module-lattice`'s generic
32-bit SIMD constant multiplication: Montgomery multiplication on AVX2 and
rounded high multiplication on NEON. LaV supplies its own degree-128,
five-stage schedule, quartic factors, and Plantard scaling. Canonical reduction
at each stage preserves the reference coefficient order and exact values
hashed by the transcript. The shared AVX2 operations are selected after runtime
feature detection on x86 and x86-64. Little-endian AArch64 targets with NEON
enabled use the shared NEON operations. Other configurations retain the scalar
transform. The LANES+ modulus 2,281,701,377 exceeds the shared signed 32-bit
modulus bound and retains its 64-bit Plantard arithmetic. Gaussian sampling
remains local to `lav-vrf`.

## Minimum Supported Rust Version

This crate requires Rust 1.87 or newer.

## License

RustCrypto contributions are dual-licensed under the [Apache License, Version
2.0][Apache-2.0] or the [MIT license][MIT], at your option. The code translated
from the C implementation is covered by the [BSD Zero Clause License][0BSD].

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

[RustCrypto]: https://github.com/RustCrypto
[paper]: https://eprint.iacr.org/2022/141
[ring-vrf]: https://eprint.iacr.org/2026/772
[C2Rust]: https://github.com/immunant/c2rust
[reference]: https://gitlab.com/raykzhao/lav/-/tree/6d8a10c51cbedddbc315409a2308d48d874519cd
[parameters]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=32
[packed]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/PACKED.md
[compact]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/COMPACT.md
[lav-header]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lav/lav.h#L7-25
[lav-bound]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lav/lav.c#L103
[ring-header]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes_plus/lanes_plus_rq.h#L7-11
[lanes-header]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes/lanes_rqhat.h#L11-28
[kat-commit]: https://github.com/tarcieri/lav/commit/64574f85c576679eb3216ca71079829b0ede2b11
[kats]: https://github.com/RustCrypto/VRFs/tree/master/lav-vrf/tests/data
[Apache-2.0]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/LICENSE-APACHE
[MIT]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/LICENSE-MIT
[0BSD]: https://github.com/RustCrypto/VRFs/blob/master/lav-vrf/LICENSE-0BSD
[crate-image]: https://img.shields.io/crates/v/lav-vrf.svg
[crate-link]: https://crates.io/crates/lav-vrf
[docs-image]: https://docs.rs/lav-vrf/badge.svg
[docs-link]: https://docs.rs/lav-vrf/
[build-image]: https://github.com/RustCrypto/VRFs/actions/workflows/lav-vrf.yml/badge.svg
[build-link]: https://github.com/RustCrypto/VRFs/actions/workflows/lav-vrf.yml
[license-image]: https://img.shields.io/crates/l/lav-vrf.svg
[msrv-image]: https://img.shields.io/badge/rustc-1.87+-blue.svg
[chat-image]: https://img.shields.io/badge/zulip-join_chat-blue.svg
[chat-link]: https://rustcrypto.zulipchat.com/
