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

The full KATs run on 32-bit and 64-bit x86 with AES, SSSE3, AVX2 and FMA.
On AArch64 the crate currently supports the shared CRT arithmetic test.

```sh
cargo test -p lav-vrf
```
