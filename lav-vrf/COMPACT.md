# Lav128Compact v1

`hazmat::Lav128Compact` is a proof-size experiment behind the `hazmat` Cargo
feature. It uses the LaV setup, key generation, and VRF output function from
the [reference C implementation]. It changes the proof protocol. A compact
proof requires a fresh evaluation with its own proving randomness.

**Security is unknown. Use disposable keys.** The `128` in the name identifies
the source parameter set. We have no binding or zero-knowledge analysis for
these compression parameters and the C sampler together. In particular, the
sufficient binding bound in [LNS21a, Lemma B.6] and [Appendix B.4] gives
`8 * 128 * max(beta, 2*gamma + 1) >= 135,283,712`, exceeding our modulus 67,112,897.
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

**The verifier never recovers the discarded bits of `t0`.** The prover
rounds the commitment *before* deriving the outer challenge. The decoder
reconstructs that rounded commitment exactly. The hints solve a different
problem later, when the verifier needs the high part of a mask to replay
the first inner round.

| Quantity | What the verifier needs | How it gets it |
| --- | --- | --- |
| Top commitment `t0` (seven polynomials) | `NTT(8192*T)` for the outer hash | Decode `T`, multiply by 8192, and transform |
| Witness commitment `t` (six polynomials) | Every NTT residue for the linear and cubic equations | Decode the full residues |
| First inner mask `w` (seven polynomials) | `HighBits(w)` for the inner hash | Combine the public opening with the hints |

The [reference C implementation] sets `K = 26` for the public-key relation
in [LaV, Algorithm 4]. All three profiles use that shift. It plays no role
in rounding `t0`.

### Which 13 bits disappear?

Work in the LANES ring modulo `X^128 + 1` and `q = 67,112,897`. Undo the
NTT on each top row. For each ordinary coefficient `0 <= x < q`, apply
`Power2Round` from [LNS21a, Fig. 5] with `D = 13` from [LaV §6.5].

```text
T     = floor((x + 4095) / 8192)
t_low = x - 8192*T                 -4096 < t_low <= 4096
```

The discarded part is a **centered remainder**. At `x = 4096` the tie goes
down to `T = 0`. At `x = 4097` the nearest multiple is 8192, so `T = 1`
and `t_low = -4095`. Shifting right by 13 would give zero in both cases.
Rounding NTT entries would also lose the coefficient bound used below.

Since `q - 1 = 8192*8192 + 4032`, the largest quotient is 8192. There are
8193 possible symbols. The last two take 14 bits and the rest take 13.
The corresponding packed residues take 26 or 27 bits, so the nominal
saving on these rows is `7 * 128 * 13 / 8 = 1456` bytes. The prover hashes
`NTT(8192*T)` and keeps `t_low` privately until it can compute the hints.
Rounding an existing packed proof would change the challenge input.

### Why the verifier can still open the mask

[LNS21a, Fig. 6] puts the identity block last. In C column order write
`B0 = [I_7 | B']` and split the randomness into the first seven entries
`r2` and the remaining 15 entries `r1`. Then `t0 = r2 + B'*r1`. All nine
other rows start with seven zeros, so they never use `r2`.

The prover samples a mask `y` for the last 15 entries and hashes the high
parts of `w = B'*y`. After deriving the sparse **inner** challenge `c`, it
sends only the last 15 responses `z1 = y + c*r1`. Substitution gives
the verifier's public opening `a` in the ring.

```text
a = B'*z1 - c*(8192*T)
  = B'*(y + c*r1) - c*(r2 + B'*r1 - t_low)
  = (w - c*r2) + c*t_low
  = l + e
```

There are two errors to account for. Use the cyclic bins of [LNS21a, Fig. 5]
with width `2*gamma = (q - 1)/508 = 132112`. The high part names a bin
and the low part is the signed distance from its center. Bin indices wrap
from 507 to zero. Bin zero absorbs the one extra residue.

1. **Omitting seven responses.** The prover requires `|c*r2| <= 192` and
   `|LowBits(l)| < gamma - 192` coefficient by coefficient. Adding back
   `c*r2` cannot leave the bin. Thus `HighBits(l) = HighBits(w)` by
   Lemma B.2, an equality the prover also checks directly.
2. **Rounding the commitment.** The error `e = c*t_low` is a negacyclic
   convolution. Its worst-case coefficient bound `44 * 4096 = 180224`
   exceeds `gamma = 66056`. The prover checks the actual centered product
   and retries if any `|e| >= gamma`. Otherwise subtracting `e` from `a`
   crosses at most one boundary. The hint `MakeHint(-e, a, 2*gamma)` marks
   exactly those crossings. By Lemma B.1 the verifier recovers
   `HighBits(a - e) = HighBits(l) = HighBits(w)`.

For example, take one coefficient with `w = 65900`, `c*r2 = 100`, and
`e = 300`. Then `l = 65800` is inside the allowed margin of 65864 in
bin zero. The public value `a = 66100` has crossed into bin one. Its
low part is `66100 - 132112 = -66012`. With the hint set, that negative
sign tells the verifier to step back to bin zero. A positive low part
would tell it to advance. With no hint it keeps the public bin.

### What these checks establish

This argument explains agreement on the hash inputs for accepted openings.
The choices of 508 bins, the 192 margin, and a cap of 128 set hints among
896 positions are experimental. Both parties also require
`||z1||^2 < floor(403616040 * 15 / 22)`, scaling the C squared norm bound by
the fraction of responses sent. An opening rejection restarts the proof
with fresh commitment randomness and masks.

LNS21a Appendix B.2 analyzes a fully split ring and uses `Rej1`. LaV uses
32 quartic factors and one challenge response. This profile retains the C
inner sampler. The opening identities alone establish neither binding nor
zero knowledge for this combination.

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
[LaV, Algorithm 4]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=30
[LaV §6.5]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf#page=34
[ENS20, Fig. 3 and §4.2]: https://eprint.iacr.org/2020/518.pdf#page=19
[LNS21a, Figs. 5–6]: https://opencryptology.org/2020/1448/versions/20240114T061314Z.pdf#page=24
[LNS21a, Fig. 5]: https://opencryptology.org/2020/1448/versions/20240114T061314Z.pdf#page=24
[LNS21a, Fig. 6]: https://opencryptology.org/2020/1448/versions/20240114T061314Z.pdf#page=26
[LNS21a, Lemma B.6]: https://opencryptology.org/2020/1448/versions/20240114T061314Z.pdf#page=27
[Appendix B.4]: https://opencryptology.org/2020/1448/versions/20240114T061314Z.pdf#page=30
