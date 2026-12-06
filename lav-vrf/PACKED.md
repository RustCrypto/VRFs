# Experimental Lav128Packed proof format

`Lav128` uses the C reference parameter set. The name refers to the paper's
security parameter λ = 128. `Lav128Packed` adds a lossless proof encoding to
the same set under the `experimental-packed` Cargo feature. For identical
public and secret seeds, message, and proof coins, the two profiles produce the
same keys, VRF value, and expanded proof coefficients. The packed wire format
is experimental and may change.

## Provenance

[Esgin's publication list][publications] links the [C implementation] for the
CRYPTO 2023 paper. It represents proofs as arrays of coefficients. The
[canonical KAT commit] adds a deterministic driver and records its output.
The parameters, coefficient order within each polynomial, and verification
equations here come from that implementation. RustCrypto chose the byte layout
below. The packed KATs combine those two sources.

The [inner LANES prover] samples its `gamma` and `c` from its AES stream, and
the verifier reads them from the proof. The codec therefore transmits both as
they appear in the C vectors.

In the [revised paper], §2.4, equation (12) estimates communication using the
entropy of Gaussian responses and dropping low commitment bits. It omits the
cost of the hints. Section 6.5 assumes D = 13 and estimates 10.27 KB for a LaV
proof. It gives no byte layout for those hints. This codec keeps the full
commitment residues so that the C transcript can be recovered exactly.

## Encoding

The byte string contains the proof alone. The verifier also needs the public
setup, verifying key, message, and VRF value. With the feature enabled, use
`Proof::<Lav128Packed>::from_bytes` to parse a proof and `VerifyingKey::verify`
to authenticate it. `Proof<Lav128>::pack` and `Proof<Lav128Packed>::unpack`
convert existing proofs. Unpacking requires the public setup of the originating
key to reconstruct the omitted field.

Write the fields in the table from top to bottom. Within a field, use the same
polynomial and coefficient order as `kat --full`. Write each integer most
significant bit first, starting at the high bit of the first byte. Concatenate
fields bit for bit. Pad the last byte with zero low bits and reject extra bytes.
There is no header or length prefix.

| C field | Coefficients | Code |
| --- | ---: | --- |
| `sigma.pi.c` | 32 | One sign bit followed by four bits for `abs(x) - 1` |
| `sigma.pi.z` | 1,280 | Signed Rice, k = 17, absolute bound 1,318,888 |
| `sigma.pi.f` | 32 | Signed Rice, k = 19, absolute bound 6,256,029 |
| `sigma.t.t0`, `sigma.t.t` | 896, 768 | Residue |
| Inner `tN`, `alpha[0..4]`, `gamma` | 384, 512, 64 | Residue |
| Inner `h`, `v`, `v_prime` | 128 each | Residue |
| Inner `c` | 128 | Encode −1, 0, +1 as `00`, `01`, `10`. Reject `11`. |
| Inner `z` | 2,816 | Signed Rice, k = 7, signed 16-bit range |

“Inner” denotes `sigma.pi.lanes_proof`. A sign bit is 1 for a negative value.
For signed Rice, write the sign, the low k bits of the magnitude, then
`floor(abs(x) / 2^k)` zero bits and a one bit. Reject negative zero and
out-of-range magnitudes. For residues, set `s = 2^27 - 67,112,897`.
If `x < s`, write x in 26 bits. Otherwise write `x + s` in 27 bits.

The seven inner `w` polynomials follow from `w = B0 · z − c · t0` in the
LANES NTT domain. The [reference verifier] checks this equality. Reconstruct
`w` from the public setup and decoded proof, then run the reference verification
equations. LaV uses four of the six inner `alpha` slots. The C vector driver
emits those four.

## Reproduce the vectors

Run the following from the Rust workspace root on an x86-64 machine that can
run the C prover. The converter reads the C driver's text and uses only the Rust
standard library. It is independent of the crate's codec.

```sh
work=$(mktemp -d)
git clone https://github.com/tarcieri/lav.git "$work/lav"
git -C "$work/lav" checkout --detach 64574f85c576679eb3216ca71079829b0ede2b11
make -C "$work/lav" kat
"$work/lav/kat" --full > "$work/lav-kats.rsp"
data=lav-vrf/tests/data
cmp "$work/lav-kats.rsp" "$data/lav-kats.rsp"
rustc --edition=2024 "$data/packed/generate.rs" -o "$work/pack"
"$work/pack" "$work" < "$work/lav-kats.rsp"
for i in 0 1 2; do cmp "$work/$i.bin" "$data/packed/$i.bin"; done
cargo test -p lav-vrf --release --features experimental-packed packed_reference_proofs
```

| C KAT | Proof bytes | SHA-256 |
| ---: | ---: | --- |
| 0 | 16,693 | `192c81f32d26b68c49a1e18b402cdc9161fc3bcfedd1d1d83cf3f8a4c9145819` |
| 1 | 16,676 | `6b03f1afb8463c5230f20d97d3fad48580124136db2edc927ff154c91db7ee56` |
| 2 | 16,680 | `9ba51c8d5c1529a8eacb229df35448ff1e615c643d0fc996500627290708e979` |

[publications]: https://mfesgin.github.io/publications/
[C implementation]: https://gitlab.com/raykzhao/lav/-/tree/6d8a10c51cbedddbc315409a2308d48d874519cd
[canonical KAT commit]: https://github.com/tarcieri/lav/commit/64574f85c576679eb3216ca71079829b0ede2b11
[revised paper]: https://opencryptology.org/2022/141/versions/20240114T061334Z.pdf
[inner LANES prover]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes/lanes.c#L167-218
[reference verifier]: https://gitlab.com/raykzhao/lav/-/blob/6d8a10c51cbedddbc315409a2308d48d874519cd/lanes/lanes.c#L260-293
