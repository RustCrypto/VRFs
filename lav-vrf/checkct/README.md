# Constant-time checks for LaV

Run the following command from the repository root with BINSEC 0.11.3 and the
RustCrypto fork of `cargo-checkct` installed. CI pins the fork in the LaV workflow.

```sh
cargo checkct run --dir lav-vrf --timeout 120 --checks control-flow,memory-access,dividend,divisor
```

CI checks 13 entry points on each of x86-64 and AArch64 Linux. Both targets
check the Q0 rounding lookup with a private coefficient. On x86-64 the probe
enables the same CPU features as the prover. The arithmetic drivers mark the
polynomial coefficients and the ternary reduction input private. The CRT
multiplication driver models a public matrix operand and a private polynomial.
The LANES quartic multiplication driver marks both input polynomials private
and checks all 32 NTT blocks, including both signs of the twiddle fold.
The norm driver checks the work needed to compute the response norm mask.
The freestanding build fails to link if a checked entry point needs the heap.

Set `LAV_CHECKCT_DIAGNOSTICS=1` to include four sampler probes on each target.
With the PRG bytes marked private, BINSEC finds control-flow differences when
the ternary key sampler retries on 255 and when the S2 sampler rejects a
24-bit draw at or above 16,777,068. BINSEC 0.11.3 returns `unknown` for the
CDT and Bernoulli probes on both architectures because it cannot interpret
some instructions. The diagnostic run therefore exits with a failure.
The CI run treats any unknown result as a failure.
