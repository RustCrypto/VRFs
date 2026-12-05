# [RustCrypto]: Verifiable Random Functions (VRFs)

[![Dependency Status][deps-image]][deps-link]
[![Project Chat][chat-image]][chat-link]

Pure Rust implementations of [verifiable random functions (VRFs)][RFC 9381].

A VRF is the public-key analogue of a keyed hash. The secret key holder can
compute a pseudorandom output for a given input and a proof that the output is
correct. Anyone with the public key can use the proof to check the output against
the input, much like verifying a digital signature. For a given key and input
there is only one valid output. To someone with only the public key, the output
for a fresh input looks random.

## Crates

| Crate | crates.io | Documentation | Description |
|-------|-----------|---------------|-------------|
| [`lav-vrf`](./lav-vrf) | [![crates.io][lav-crate-image]][lav-crate-link] | [![docs.rs][lav-docs-image]][lav-docs-link] | Experimental lattice-based VRF |

## Use cases

A key transparency directory can use a VRF to turn email addresses into public
directory indices, as in [CONIKS]. With an ordinary hash, a spammer could hash
a list of likely addresses and look for matches in the log. With a VRF, the
directory can publish the indices and give each user the proof for their own
address separately. The user can then check their index offline. Keeping the
proof out of the public log matters because anyone who has it can test guesses
for the address.

Another use is committee selection in a consensus protocol. In [Algorand], each
validator uses its secret key and a public seed to check whether it was selected
for a particular role in a round. A selected validator can attach the proof to
its vote so that everyone else can verify its eligibility.

## License

RustCrypto contributions are dual-licensed under the [Apache License, Version
2.0][Apache-2.0] or the [MIT license][MIT], at your option. The LaV reference
code is covered by the [BSD Zero Clause License][0BSD].

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

[RustCrypto]: https://github.com/RustCrypto
[RFC 9381]: https://www.rfc-editor.org/rfc/rfc9381.html
[CONIKS]: https://www.usenix.org/conference/usenixsecurity15/technical-sessions/presentation/melara
[Algorand]: https://pdos.csail.mit.edu/papers/algorand:sosp17.pdf
[Apache-2.0]: ./lav-vrf/LICENSE-APACHE
[MIT]: ./lav-vrf/LICENSE-MIT
[0BSD]: ./lav-vrf/LICENSE-0BSD
[deps-image]: https://deps.rs/repo/github/RustCrypto/VRFs/status.svg
[deps-link]: https://deps.rs/repo/github/RustCrypto/VRFs
[chat-image]: https://img.shields.io/badge/zulip-join_chat-blue.svg
[chat-link]: https://rustcrypto.zulipchat.com/
[lav-crate-image]: https://img.shields.io/crates/v/lav-vrf.svg
[lav-crate-link]: https://crates.io/crates/lav-vrf
[lav-docs-image]: https://docs.rs/lav-vrf/badge.svg
[lav-docs-link]: https://docs.rs/lav-vrf/
