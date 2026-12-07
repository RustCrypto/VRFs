# Lav128Compact v1

`hazmat::Lav128Compact` is a proof-size experiment behind the `hazmat` Cargo
feature. It uses the LaV setup, key generation, and VRF output function from
the [reference C implementation]. It changes the proof protocol. A compact
proof requires a fresh evaluation with its own proving randomness.

**Security is unknown. Use disposable keys.** The `128` in the name identifies
the source parameter set. We have no binding or zero-knowledge analysis for
these compression parameters and the C sampler together. In particular, the
sufficient binding bound in [LNS21a, Appendix B.4] gives
`8 × 128 × max(β, 2γ + 1) ≥ 135,283,712`, exceeding our modulus 67,112,897.
That bound provides no concrete security guarantee here. LNS21a also analyzes
a rejection sampler for the transmitted Gaussian response. This experiment
retains the C response sampler and enforces a length bound. Its secret-dependent
retries and the distribution of accepted responses and hints require analysis.

## Where the savings come from

| Change from the lossless packed profile | Effect on the wire |
| --- | --- |
| Apply Fiat–Shamir to both inner verifier moves in [ENS20, Fig. 3 and §4.2]. | Replace four `alpha` polynomials, 64 `gamma` scalars, and sparse `c` with a 32-byte final seed. Reconstruct the two polynomials `v` and `v′` from the verification equations. Together these fields previously cost about 2,736 bytes. |
| Apply power-of-two rounding to the seven top commitment polynomials before the outer challenge. | Dropping 13 low bits per coefficient saves about 1,456 bytes. [LaV §6.5] supplies the choice of `D = 13`. |
| Use the identity block of the commitment matrix as in [LNS21a, Figs. 5–6]. | Send 15 of the 22 inner response polynomials and hints for seven rows. The three vectors spend 402, 363, and 468 bits on hints, including their count. |

[LaV Eq. (12)] estimates entropy and neglects small hints. Plugging the paper's
ranks into it counts six top polynomials and 16 transmitted responses. The C
matrix layout gives seven and 15 here. We also use the C Gaussian sampler
and a concrete Rice code. The paper's **10.27 KB** is a size estimate for its
proposed instantiation. The numbers below count every byte of this format.

## Compressed opening

Work in the degree-128 LANES ring with modulus `q = 67,112,897`. In C order
`B0 = [I₇ | B′]` and `t0 = r₂ + B′r₁`. Apply `Power2Round` in the
**coefficient domain**, writing `t0 = 8192 T + t_low (mod q)` with
`−4096 < t_low ≤ 4096`. The outer transcript commits to the NTT of `8192 T`.
The six message commitments and the other nine matrix rows use the reference
arithmetic. Those nine rows have zero entries in the first seven columns.

1. Sample Gaussian masks for the 15 retained coordinates. Set `w = B′y`
   and commit to `HighBits(w)` in the first inner round. Compute
   `z₁ = y + c r₁` after deriving the sparse challenge `c`.
2. For each coefficient set `e = c t_low` and `l = w − c r₂`. Use centered
   representatives for bounds. Reject if `|c r₂| > 192`, `|e| ≥ γ`,
   `|LowBits(l)| ≥ γ − 192`, or `HighBits(l) ≠ HighBits(w)`.
3. The verifier can compute `a = B′z₁ − c·8192 T = l + e`. Send a hint bit
   wherever `HighBits(a) ≠ HighBits(l)`. `UseHint(a, hint)` recovers the
   committed high part with the cyclic wrap and tie rules in LNS21a Fig. 5.
4. Both parties require `‖z₁‖² < floor(403616040 × 15 / 22)` and at most
   128 set hints among 896 positions. A compact-opening rejection restarts
   with a fresh commitment and masks.

Our experimental choices are `2γ = (q − 1) / 508 = 132,112`, `δ = 192`, the
128-hint cap, and scaling the C squared response bound by the fraction of
transmitted coordinates. We check the actual convolution error on each
attempt. The paper specifies neither these choices nor the wire format.

## Transcript and encoding

All hashes use SHAKE256 with 32 output bytes. Each starts with the ASCII
prefix `RustCrypto/LaV/Lav128Compact/v1/`, its label below, and one zero
byte. Concatenated fields have fixed lengths except the message, which comes
last. Encode outer polynomial coefficients as signed little-endian i64 for
`statement` and `inner`. Encode inner polynomials and high parts as unsigned
little-endian u32 in array order. Use the C NTT representation for inner
polynomials and ordinary coefficient order for high parts.

| Label | Input after the domain prefix |
| --- | --- |
| `statement` | 32-byte public setup seed, all 48 verifying-key polynomials, claimed VRF value, raw message |
| `coins` | Fresh private 32-byte proof seed and statement digest. Use the result to key the prover's private AES-CTR stream. |
| `outer` | Statement digest and the entire legacy LANES+ hash input, with the rounded top commitment described above |
| `inner` | Full outer digest, 40 outer responses `z`, outer response `f` |
| `round1` | Inner statement digest, `tN[0]`, seven recovered high masks |
| `round2` | Round-one digest, `tN[1]`, `tN[2]`, `h`, reconstructed `v`, reconstructed `v′` |

Expand the round-one digest with the reference AES-256-CTR residue samplers,
using nonce 0 for `alpha` and 1 for `gamma`. Expand the round-two digest with
nonce 2 and the reference challenge sampler (11 signed positions per coset).
The verifier starts with that transmitted digest, reconstructs both rounds,
checks the outer challenge, norm, and zero constant of the inverse NTT of
`h`, and compares the recomputed 32-byte round-two digest in full.

The byte string starts with ASCII `LaVC`, version byte `01`, and the 32-byte
round-two digest. The remaining fields form one MSB-first bit string in this
order. Reuse the coefficient codes in [PACKED.md](PACKED.md).

| Field | Encoding |
| --- | --- |
| Outer `c, z, f` | Reference packed challenge and Rice codes |
| Top commitment `T` | Seven × 128 coefficient-domain quotients in `0..=8192`. For `x < 8191`, emit 13 bits. Otherwise emit `x + 8191` in 14 bits. |
| `t, tN, h` | Six, three, and one NTT polynomials, respectively, using the packed residue code |
| Inner `z₁` | Response polynomials 7 through 21 inclusive, signed Rice with `k = 7` |
| Hints | Eight-bit count. Walk the set indices in increasing row-major order. For each gap of skipped zero positions, emit its low three bits, then one zero per complete group of eight, then one. |
| Padding | Zero bits to the next byte. Extra bytes are rejected. |

## Reproduce the results

The [canonical C KAT commit] supplies the public setup seed, secret key seed,
message, evaluation seed, and expected VRF value for each case. RustCrypto's
compact prover produced the [binary fixtures](tests/data/compact). The portable
verifier imports the setup seed and the public key and output coefficients from
the C driver. On AArch64 and on x86 with AVX2, FMA, and SSE4.1, the tests
also regenerate every proof byte and check the original reference and packed vectors.

| C input | Lav128Packed bytes | Lav128Compact bytes | Set hints | SHA-256 of compact proof |
| ---: | ---: | ---: | ---: | --- |
| 0 | 16,693 | 11,430 | 81 | `d5339b4d4f1df80228c168b363cfee7645ba8b42afc791eb13617538c1920b38` |
| 1 | 16,676 | 11,423 | 70 | `bdca2060e667c9c7257524cf4e7a2b8e700ee3c74b8b782e7f671504e6a05d1a` |
| 2 | 16,680 | 11,447 | 99 | `d00955240272431959c8215f607f5b79feadc25a2dd3da5b4509983861f9ad74` |

```sh
cargo test -p lav-vrf --locked --release --features hazmat
cargo test -p lav-vrf --locked --release --features hazmat measure_compact_proofs -- --ignored --nocapture
```

The second command measures and verifies both profiles on 32 additional
messages with public test coins. We observed 16,661–16,699 bytes for packed
proofs and 11,421–11,457 bytes for compact proofs.

[reference C implementation]: https://gitlab.com/raykzhao/lav/-/tree/6d8a10c51cbedddbc315409a2308d48d874519cd
[canonical C KAT commit]: https://github.com/tarcieri/lav/commit/64574f85c576679eb3216ca71079829b0ede2b11
[LaV Eq. (12)]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=17
[LaV §6.5]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=34
[ENS20, Fig. 3 and §4.2]: https://eprint.iacr.org/2020/518.pdf#page=19
[LNS21a, Figs. 5–6]: https://eprint.iacr.org/2020/1448.pdf#page=24
[LNS21a, Appendix B.4]: https://eprint.iacr.org/2020/1448.pdf#page=30
