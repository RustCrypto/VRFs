# RustCrypto: Verifiable Random Functions (VRFs)

Support for public-key pseudorandom functions with uniformly random outputs
that can be verified correct for a given input using a public key and associated
proof of correct generation.

VRFs have many similarities to digital signature algorithms, but can ensure that
an attacker who knows only the public key and random VRF output cannot preimage
the random output back into the original message unless they also know the
associated proof.

This makes it possible to publish the random outputs of sensitive data such as
PII like email addresses, e.g. in an transparency log, without revealing the
preimages to an attacker (who may want to mass harvest them for e.g. spam).
The prover who holds the secret key can distribute a proof offline which ensures
a unique 1:1 mapping from the VRF input to its output.
