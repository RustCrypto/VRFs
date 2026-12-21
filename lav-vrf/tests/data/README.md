# LaV known-answer tests

The canonical source for `lav-kats.rsp` is [tarcieri/lav commit
64574f8](https://github.com/tarcieri/lav/commit/64574f85c576679eb3216ca71079829b0ede2b11).
That commit adds `kat.c` and its output to Raymond K. Zhao's
[LaV reference implementation](https://gitlab.com/raykzhao/lav/-/commit/6d8a10c51cbedddbc315409a2308d48d874519cd).
The fixture here is a byte-for-byte copy. To reproduce it in that checkout, run

```sh
make kat
./kat --full > lav-kats.rsp
```

The SHA-256 digest is `2e592aca65891e0ead5f18b2c2b43e1f935bee2efff0f03a918fc53593791085`.

Each case seeds AES-256-CTR separately for parameter generation, key generation,
and evaluation, with nonce zero each time. Cases 0 and 1 use the same key and
message with different proof randomness, yielding the same VRF value and
different proofs. Case 2 uses fresh parameters and a new key with an empty
message. Each case includes a valid proof and the verification results after
appending a zero byte to the message or flipping the low bit of the first
VRF output coefficient.

The key generation and verification KATs run on x86, x86-64, and AArch64.
The evaluation KAT checks the generated value and proof on AArch64 targets
with NEON enabled and on x86 and x86-64 with AVX2, FMA, and SSE4.1. On other
CPUs or targets it checks that
`prove_with_rng` returns `UnsupportedCpu` before reading the proof seed.

The separate AES-CTR test uses blocks 0, 255, and 256 from the reference
`aes256ctr_squeezeblocks` stream with key bytes `00` through `1f` and
nonce `0x0123456789abcdef`. Each LaV squeeze block holds four AES blocks.

```sh
cargo test -p lav-vrf
```

`compact/{0,1,2}.bin` are RustCrypto regression vectors for the `hazmat`
profile. They use the setup seeds, key seeds, messages, evaluation seeds, and
expected VRF values in `lav-kats.rsp`. The Rust prover produces the proof bytes.
See the [protocol notes](../../COMPACT.md#reproduce-the-results).
