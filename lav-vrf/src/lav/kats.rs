//! Known-answer tests for the LaV API. See tests/data/README.md.

use super::*;
use crate::rand_core::{TryCryptoRng, TryRng, UnwrapErr, utils::next_word_via_fill};
use crate::{InvalidEncoding, rounding};
use crypto_common::typenum::Unsigned;
use std::{collections::BTreeMap, fmt::Debug, io::Read, str::FromStr, sync::Arc};

const GAMMA_LEN: usize = 2 * 32;

// Supply the exact seed bytes recorded by the C KAT generator.
struct KatRng<'a>(&'a [u8]);

impl TryRng for KatRng<'_> {
    type Error = std::io::Error;
    fn try_next_u32(&mut self) -> std::io::Result<u32> {
        next_word_via_fill(self)
    }
    fn try_next_u64(&mut self) -> std::io::Result<u64> {
        next_word_via_fill(self)
    }
    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> std::io::Result<()> {
        self.0.read_exact(dst)
    }
}

impl TryCryptoRng for KatRng<'_> {}

#[derive(Clone, Copy)]
enum Mode {
    Compare,
    Load,
}

struct Kat {
    count: usize,
    fields: BTreeMap<&'static str, &'static str>,
    mode: Mode,
}

fn vectors(mode: Mode) -> Vec<Kat> {
    let lines: Vec<_> = include_str!("../../tests/data/lav-kats.rsp")
        .lines()
        .collect();
    let vectors: Vec<_> = lines
        .split(|line| line.is_empty())
        .enumerate()
        .map(|(count, record)| {
            let fields: BTreeMap<_, _> = record
                .iter()
                .map(|line| {
                    let (name, value) = line.split_once('=').unwrap();
                    (name.trim(), value.trim())
                })
                .collect();
            assert_eq!(fields.len(), record.len(), "duplicate field in KAT {count}");
            assert_eq!(fields["count"].parse::<usize>().unwrap(), count);
            Kat {
                count,
                fields,
                mode,
            }
        })
        .collect();
    assert_eq!(vectors.len(), 3);
    vectors
}

impl Kat {
    fn bytes(&self, name: &str) -> Vec<u8> {
        let hex = self.fields[name];
        assert_eq!(hex.len() % 2, 0);
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    fn seed(&self, name: &str) -> [u8; 32] {
        self.bytes(name).try_into().unwrap()
    }

    // The C driver prints decimal coefficients in reference order.
    fn coefficient_bytes(&self, name: &str) -> Vec<u8> {
        self.fields[name]
            .split_ascii_whitespace()
            .flat_map(|word| word.parse::<u32>().unwrap().to_le_bytes())
            .collect()
    }

    fn keypair<P: ParameterSet>(&self) -> ProvingKey<P> {
        let seeds = [self.seed("param_seed"), self.seed("key_seed")].concat();
        let mut rng = KatRng(&seeds);
        let key = ProvingKey::generate_from_rng(&mut UnwrapErr(&mut rng));
        assert!(rng.0.is_empty());
        key
    }

    // Use the same field order and lengths to check generated coefficients and load verifier inputs.
    fn coefficients<'a, T>(&self, name: &str, dst: impl IntoIterator<Item = &'a mut T>)
    where
        T: Debug + PartialEq + FromStr + 'a,
        T::Err: Debug,
    {
        let mut words = self.fields[name].split_ascii_whitespace();
        for (i, actual) in dst.into_iter().enumerate() {
            let word = words
                .next()
                .unwrap_or_else(|| panic!("KAT {} missing {name}[{i}]", self.count));
            let expected = word.parse().unwrap();
            match self.mode {
                Mode::Compare => assert_eq!(*actual, expected, "KAT {} {name}[{i}]", self.count),
                Mode::Load => *actual = expected,
            }
        }
        assert!(
            words.next().is_none(),
            "KAT {} has extra {name} coefficients",
            self.count
        );
    }

    fn public_key<P: ParameterSet>(&self, pk: &mut VerifyingKey<P>) {
        self.coefficients("pk.t", pk.t.iter_mut().flat_map(|p| &mut p.poly));
    }

    fn output(&self, output: &mut Output, proof: &mut Proof) {
        macro_rules! polys {
            ($name:literal, $polys:expr) => {
                self.coefficients($name, $polys.iter_mut().flat_map(|p| &mut p.poly))
            };
        }
        self.coefficients("v", &mut output.0.poly);
        let t = &mut proof.0.t;
        polys!("sigma.t.t0", t.t0);
        polys!("sigma.t.t", t.t);
        let pi = &mut proof.0.pi;
        self.coefficients("sigma.pi.c", &mut pi.c.poly);
        polys!("sigma.pi.z", pi.z);
        self.coefficients("sigma.pi.f", &mut pi.f.poly);
        let p = &mut pi.lanes_proof;
        polys!("sigma.pi.lanes_proof.tN", p.t_n);
        polys!("sigma.pi.lanes_proof.w", p.w);
        polys!("sigma.pi.lanes_proof.alpha", p.alpha);
        self.coefficients("sigma.pi.lanes_proof.gamma", &mut p.gamma);
        self.coefficients("sigma.pi.lanes_proof.h", &mut p.h.poly);
        self.coefficients("sigma.pi.lanes_proof.v", &mut p.v.poly);
        self.coefficients("sigma.pi.lanes_proof.v_prime", &mut p.v_prime.poly);
        self.coefficients("sigma.pi.lanes_proof.c", &mut p.c.poly);
        polys!("sigma.pi.lanes_proof.z", p.z);
    }
}

#[test]
fn aes256ctr_reference_stream() {
    let key = core::array::from_fn(|i| i as u8);
    let nonce = 0x0123_4567_89ab_cdef;
    let mut whole = [0xa5; 65 * 64];
    Aes256Ctr::new(&key, nonce).fill(&mut whole);

    // AES blocks 0, 255 and 256 from the C reference's aes256ctr_squeezeblocks.
    for (counter, expected) in [
        (0, 0x99cb4b61_876d0a5f_b7f8969a_516ada4d_u128),
        (255, 0x8fc000f9_daec4327_e4135cea_bdca3615),
        (256, 0x738aa7f4_757e14e3_1a0b7383_03c89eb0),
    ] {
        assert_eq!(whole[16 * counter..][..16], expected.to_be_bytes());
    }

    let mut split = [0x5a; 65 * 64];
    let mut rng = Aes256Ctr::new(&key, nonce);
    for block in split.chunks_exact_mut(64) {
        rng.fill(block);
        rng.fill(&mut []);
    }
    assert_eq!(split, whole);
}

fn can_evaluate() -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        is_x86_feature_detected!("avx2")
            && is_x86_feature_detected!("fma")
            && is_x86_feature_detected!("sse4.1")
    }
    #[cfg(target_arch = "aarch64")]
    {
        cfg!(target_feature = "neon")
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")))]
    {
        false
    }
}

#[test]
fn evaluate() {
    for kat in vectors(Mode::Compare) {
        let key = kat.keypair::<Lav128>();
        let msg = kat.bytes("msg");
        let seed = kat.seed("eval_seed");
        let mut rng = KatRng(&seed);
        let result = key.prove_with_rng(&mut UnwrapErr(&mut rng), &msg);
        if can_evaluate() {
            let (mut value, mut proof) = result.unwrap();
            assert!(rng.0.is_empty());
            kat.output(&mut value, &mut proof);
            assert_eq!(key.verifying_key().verify(&msg, &value, &proof), Ok(()));
        } else {
            assert!(matches!(result, Err(UnsupportedCpu)));
            assert_eq!(rng.0, seed);
        }
    }
}

#[test]
fn keygen() {
    for kat in vectors(Mode::Compare) {
        let mut key = kat.keypair::<Lav128>();
        kat.public_key(&mut key.verifying_key);
        kat.coefficients("sk.s", key.s.iter_mut().flat_map(|p| &mut p.poly));

        let params = key.verifying_key().public_params();
        assert_eq!(params.seed(), &kat.seed("param_seed"));
        let mut shared =
            params.generate_key_from_rng(&mut UnwrapErr(KatRng(&kat.seed("key_seed"))));
        assert!(Arc::ptr_eq(
            &params.0,
            &shared.verifying_key().public_params().0
        ));
        kat.public_key(&mut shared.verifying_key);
        kat.coefficients("sk.s", shared.s.iter_mut().flat_map(|p| &mut p.poly));
    }
}

#[test]
fn keygen_propagates_rng_error() {
    for available in [0, 32] {
        let mut rng = KatRng(&[0; 32][..available]);
        assert!(
            matches!(ProvingKey::<Lav128>::try_generate_from_rng(&mut rng), Err(e)
            if e.kind() == std::io::ErrorKind::UnexpectedEof)
        );
    }
}

#[test]
fn verify_reference_proofs() {
    for kat in vectors(Mode::Load) {
        let mut key = VerifyingKey {
            params: PublicParams::from_seed(&kat.seed("param_seed")),
            t: Array::default(),
        };
        kat.public_key(&mut key);
        let mut output = Output(rq::Poly::default(), PhantomData);
        let mut proof = Proof::<Lav128>(rounding::Proof::default(), PhantomData);
        proof
            .0
            .pi
            .z
            .resize(<Lav128 as ParameterSet>::L::USIZE, rq::Poly::default());
        proof.0.pi.lanes_proof.gamma.resize(GAMMA_LEN, 0);
        kat.output(&mut output, &mut proof);

        let verify = |name: &str, msg: &[u8], output: &Output| {
            let expected = kat.fields[name].parse::<i32>().unwrap();
            let actual = key.verify(msg, output, &proof);
            assert_eq!(
                i32::from(actual.is_ok()),
                expected,
                "KAT {} {name}",
                kat.count
            );
        };
        let mut msg = kat.bytes("msg");
        verify("verify", &msg, &output);
        msg.push(0);
        verify("verify_msg_plus_00", &msg, &output);
        msg.pop();
        output.0.poly[0] ^= 1;
        verify("verify_v0_xor_1", &msg, &output);
        output.0.poly[0] ^= 1;

        let other = ProvingKey::from_seed(key.public_params(), &[0; 32]);
        assert_eq!(
            other.verifying_key().verify(&msg, &output, &proof),
            Err(InvalidProof)
        );

        // Check both sides of each length using an otherwise valid reference proof.
        let last_z = proof.0.pi.z.pop().unwrap();
        assert_eq!(key.verify(&msg, &output, &proof), Err(InvalidProof));
        proof.0.pi.z.extend([last_z, last_z]);
        assert_eq!(key.verify(&msg, &output, &proof), Err(InvalidProof));
        proof.0.pi.z.pop();

        let last_gamma = proof.0.pi.lanes_proof.gamma.pop().unwrap();
        assert_eq!(key.verify(&msg, &output, &proof), Err(InvalidProof));
        proof
            .0
            .pi
            .lanes_proof
            .gamma
            .extend([last_gamma, last_gamma]);
        assert_eq!(key.verify(&msg, &output, &proof), Err(InvalidProof));
    }
}

#[cfg(feature = "experimental-packed")]
#[test]
fn packed_reference_proofs() {
    use crate::Lav128Packed;

    let fixtures: [&[u8]; 3] = [
        include_bytes!("../../tests/data/packed/0.bin"),
        include_bytes!("../../tests/data/packed/1.bin"),
        include_bytes!("../../tests/data/packed/2.bin"),
    ];
    for mut kat in vectors(Mode::Load) {
        let bytes = fixtures[kat.count];
        let proof = Proof::<Lav128Packed>::from_bytes(bytes).unwrap();
        let mut coefficients = [0; 32];
        kat.coefficients("v", &mut coefficients);
        let mut value = Output::<Lav128Packed>::from_coefficients(&coefficients).unwrap();
        kat.mode = Mode::Compare;

        let mut key = kat.keypair::<Lav128Packed>();
        kat.public_key(&mut key.verifying_key);
        kat.coefficients("sk.s", key.s.iter_mut().flat_map(|p| &mut p.poly));
        let params = PublicParams::from_seed(&kat.seed("param_seed"));
        let mut expanded = proof.unpack(&params);
        kat.output(&mut Output(value.0, PhantomData), &mut expanded);
        assert_eq!(expanded.pack().as_bytes(), bytes);

        let mut msg = kat.bytes("msg");
        assert_eq!(key.verifying_key().verify(&msg, &value, &proof), Ok(()));
        let other = ProvingKey::from_seed(key.verifying_key().public_params(), &[9; 32]);
        assert_eq!(
            other.verifying_key().verify(&msg, &value, &proof),
            Err(InvalidProof)
        );
        let seed = kat.seed("eval_seed");
        let mut rng = KatRng(&seed);
        let result = key.prove_with_rng(&mut UnwrapErr(&mut rng), &msg);
        if can_evaluate() {
            let (output, generated) = result.unwrap();
            assert!(rng.0.is_empty());
            assert_eq!(output, value);
            assert_eq!(generated.as_bytes(), bytes);
        } else {
            assert!(matches!(result, Err(UnsupportedCpu)));
            assert_eq!(rng.0, seed);
        }
        let mut altered = bytes.to_vec();
        altered[0] ^= 0x80;
        let altered = Proof::<Lav128Packed>::from_bytes(&altered).unwrap();
        assert_eq!(
            key.verifying_key().verify(&msg, &value, &altered),
            Err(InvalidProof)
        );
        msg.push(0);
        assert_eq!(
            key.verifying_key().verify(&msg, &value, &proof),
            Err(InvalidProof)
        );
        msg.pop();
        value.0.poly[0] ^= 1;
        assert_eq!(
            key.verifying_key().verify(&msg, &value, &proof),
            Err(InvalidProof)
        );
    }
}

#[test]
fn serialization_roundtrips_and_rejects_invalid_encodings() {
    for kat in vectors(Mode::Load) {
        let params = PublicParams::<Lav128>::from_seed(&kat.seed("param_seed"));
        let mut vk = VerifyingKey {
            params: params.clone(),
            t: Array::default(),
        };
        kat.public_key(&mut vk);

        let bytes = vk.to_bytes();
        assert_eq!(bytes.len(), VerifyingKey::<Lav128>::BYTE_LEN);
        assert_eq!(bytes, kat.coefficient_bytes("pk.t"));
        let decoded = VerifyingKey::from_bytes(&params, &bytes).unwrap();
        assert_eq!(decoded, vk);

        let coeffs: Vec<[i64; 32]> = vk.as_coefficients().copied().collect();
        let from_coeffs = VerifyingKey::from_coefficients(&params, &coeffs).unwrap();
        assert_eq!(from_coeffs, vk);

        let mut output = Output::<Lav128>(rq::Poly::default(), PhantomData);
        kat.coefficients("v", &mut output.0.poly);
        let out_bytes = output.to_bytes();
        assert_eq!(out_bytes.as_slice(), kat.coefficient_bytes("v"));
        assert_eq!(Output::<Lav128>::from_bytes(&out_bytes).unwrap(), output);
        assert_eq!(
            Output::<Lav128>::from_coefficients(output.as_coefficients()).unwrap(),
            output
        );
    }

    let params = PublicParams::<Lav128>::from_seed(&[1u8; 32]);
    let vk = params.generate_key_from_rng(&mut UnwrapErr(KatRng(&[2u8; 32])));
    let valid_vk_bytes = vk.verifying_key().to_bytes();

    // Wrong byte lengths.
    assert_eq!(
        VerifyingKey::from_bytes(&params, &valid_vk_bytes[..valid_vk_bytes.len() - 1]),
        Err(InvalidEncoding)
    );
    let mut extended = valid_vk_bytes.clone();
    extended.push(0);
    assert_eq!(
        VerifyingKey::from_bytes(&params, &extended),
        Err(InvalidEncoding)
    );

    // Non-canonical public key residue (`>= rq::P`).
    let mut non_canonical_vk = valid_vk_bytes;
    non_canonical_vk[..4].copy_from_slice(&(rq::P as u32).to_le_bytes());
    assert_eq!(
        VerifyingKey::from_bytes(&params, &non_canonical_vk),
        Err(InvalidEncoding)
    );

    // Wrong polynomial count and invalid coefficient ranges.
    let valid_coeffs: Vec<[i64; 32]> = vk.verifying_key().as_coefficients().copied().collect();
    assert_eq!(
        VerifyingKey::from_coefficients(&params, &valid_coeffs[..valid_coeffs.len() - 1]),
        Err(InvalidEncoding)
    );
    let mut bad_coeffs = valid_coeffs;
    bad_coeffs[0][0] = -1;
    assert_eq!(
        VerifyingKey::from_coefficients(&params, &bad_coeffs),
        Err(InvalidEncoding)
    );
    bad_coeffs[0][0] = rq::P as i64;
    assert_eq!(
        VerifyingKey::from_coefficients(&params, &bad_coeffs),
        Err(InvalidEncoding)
    );

    // Output encoding errors.
    assert_eq!(
        Output::<Lav128>::from_bytes(&[0u8; 127]),
        Err(InvalidEncoding)
    );
    assert_eq!(
        Output::<Lav128>::from_bytes(&[0u8; 129]),
        Err(InvalidEncoding)
    );
    let mut bad_out = [0u8; Output::<Lav128>::BYTE_LEN];
    bad_out[..4].copy_from_slice(&(rq::P as u32).to_le_bytes());
    assert_eq!(Output::<Lav128>::from_bytes(&bad_out), Err(InvalidEncoding));
    let mut coefficients = [0; 32];
    coefficients[0] = 1 << 31;
    coefficients[31] = rq::P as i64 - 1;
    let value = Output::<Lav128>::from_coefficients(&coefficients).unwrap();
    assert_eq!(value.as_coefficients(), &coefficients);
    assert_eq!(Output::from_bytes(&value.to_bytes()), Ok(value));

    for invalid in [i64::MIN, -1, rq::P as i64, i64::MAX] {
        coefficients[31] = invalid;
        assert_eq!(
            Output::<Lav128>::from_coefficients(&coefficients),
            Err(InvalidEncoding)
        );
    }
}

#[cfg(feature = "experimental-packed")]
#[test]
fn offline_packed_verification_without_proving_key() {
    use crate::Lav128Packed;

    let fixtures: [&[u8]; 3] = [
        include_bytes!("../../tests/data/packed/0.bin"),
        include_bytes!("../../tests/data/packed/1.bin"),
        include_bytes!("../../tests/data/packed/2.bin"),
    ];
    for kat in vectors(Mode::Load) {
        let params = PublicParams::<Lav128Packed>::from_seed(&kat.seed("param_seed"));
        let vk_bytes = kat.coefficient_bytes("pk.t");
        let out_bytes = kat.coefficient_bytes("v");

        // Offline verifier path: no ProvingKey is ever constructed.
        let vk = VerifyingKey::from_bytes(&params, &vk_bytes).unwrap();
        let out = Output::from_bytes(&out_bytes).unwrap();
        let proof = Proof::<Lav128Packed>::from_bytes(fixtures[kat.count]).unwrap();
        let mut msg = kat.bytes("msg");
        assert_eq!(vk.verify(&msg, &out, &proof), Ok(()));

        msg.push(0);
        assert_eq!(vk.verify(&msg, &out, &proof), Err(InvalidProof));
        msg.pop();

        let mut wrong_out_bytes = out_bytes;
        wrong_out_bytes[0] ^= 1;
        let wrong_out = Output::from_bytes(&wrong_out_bytes).unwrap();
        assert_eq!(vk.verify(&msg, &wrong_out, &proof), Err(InvalidProof));

        // The same key bytes under a different setup identify a different key.
        let other_params = PublicParams::from_seed(&[0x5a; 32]);
        let other_vk = VerifyingKey::from_bytes(&other_params, &vk_bytes).unwrap();
        assert_ne!(vk, other_vk);
        assert_eq!(other_vk.verify(&msg, &out, &proof), Err(InvalidProof));
    }
}

#[cfg(feature = "hazmat")]
#[test]
fn compact_proofs() {
    use crate::{hazmat::Lav128Compact, lav::params::sealed::Sealed};
    let fixtures: [&[u8]; 3] = [
        include_bytes!("../../tests/data/compact/0.bin"),
        include_bytes!("../../tests/data/compact/1.bin"),
        include_bytes!("../../tests/data/compact/2.bin"),
    ];
    for kat in vectors(Mode::Load) {
        // Reconstruct the verifier inputs from the public coefficients in the C vectors.
        let params = PublicParams::<Lav128Compact>::from_seed(&kat.seed("param_seed"));
        let mut t = Array::<[i64; 32], <Lav128Compact as ParameterSet>::N>::default();
        kat.coefficients("pk.t", t.iter_mut().flatten());
        let vk = VerifyingKey::from_coefficients(&params, &t).unwrap();
        let mut coefficients = [0; 32];
        kat.coefficients("v", &mut coefficients);
        let value = Output::from_coefficients(&coefficients).unwrap();
        let mut msg = kat.bytes("msg");
        let bytes = fixtures[kat.count];
        let proof = Proof::<Lav128Compact>::try_from(bytes).unwrap();
        assert_eq!(vk.verify(&msg, &value, &proof), Ok(()));

        // These edits preserve the wire grammar and exercise the verifier.
        let expanded = Lav128Compact::expand(&proof.0, &params.0.lanes);
        for edit in 0..6 {
            let mut raw = expanded.borrow().clone();
            let inner = &mut raw.pi.lanes_proof;
            match edit {
                0 => inner.t_n[0].poly[0] ^= 1,
                1 => inner.t_n[2].poly[0] ^= 1,
                2 => inner.h.poly[1] ^= 1,
                3 => inner.z[7].poly[0] ^= 1,
                4 => inner.z[21].poly[127] = i16::MAX,
                _ => {
                    let i = (0..7 * 128).find(|&i| !inner.compact.hints.get(i)).unwrap();
                    inner.compact.hints.set(i);
                }
            }
            let edited = Proof::<Lav128Compact>(raw.into(), PhantomData);
            assert_eq!(
                vk.verify(&msg, &value, &edited),
                Err(InvalidProof),
                "edit {edit}"
            );
        }

        let key = ProvingKey::from_seed(&params, &kat.seed("key_seed"));
        assert_eq!(key.verifying_key(), &vk);
        let seed = kat.seed("eval_seed");
        let mut rng = KatRng(&seed);
        let result = key.prove_with_rng(&mut UnwrapErr(&mut rng), &msg);
        if can_evaluate() {
            let (v, generated) = result.unwrap();
            assert!(rng.0.is_empty());
            assert_eq!(v, value);
            assert_eq!(generated.as_ref(), bytes);
        } else {
            assert!(matches!(result, Err(UnsupportedCpu)));
            assert_eq!(rng.0, seed);
        }

        let mut changed = bytes.to_vec();
        changed[5] ^= 1; // First byte of the final Fiat–Shamir seed.
        let changed = Proof::<Lav128Compact>::try_from(changed.as_slice()).unwrap();
        assert_eq!(vk.verify(&msg, &value, &changed), Err(InvalidProof));
        msg.push(0);
        assert_eq!(vk.verify(&msg, &value, &proof), Err(InvalidProof));
        msg.pop();
        let mut changed = value.to_bytes();
        changed[0] ^= 1;
        let changed = Output::from_bytes(&changed).unwrap();
        assert_eq!(vk.verify(&msg, &changed, &proof), Err(InvalidProof));
        let other = ProvingKey::from_seed(vk.public_params(), &[0; 32]);
        assert_eq!(
            other.verifying_key().verify(&msg, &value, &proof),
            Err(InvalidProof)
        );
        let params = PublicParams::from_seed(&[0x5a; 32]);
        let other = VerifyingKey::from_bytes(&params, &vk.to_bytes()).unwrap();
        assert_ne!(vk, other);
        assert_eq!(other.verify(&msg, &value, &proof), Err(InvalidProof));
    }
}

#[cfg(feature = "hazmat")]
#[test]
#[ignore = "reproducible proof-size experiment, requires a supported prover CPU"]
fn measure_compact_proofs() {
    use crate::{Lav128Packed, hazmat::Lav128Compact};

    assert!(can_evaluate());
    let kat = vectors(Mode::Load).remove(0);
    let packed = kat.keypair::<Lav128Packed>();
    let compact = kat.keypair::<Lav128Compact>();
    println!("sample packed_bytes compact_bytes");
    for i in 0..32u8 {
        let msg = [b"LaV proof-size experiment".as_slice(), &[i]].concat();
        let seed = [i; 32]; // Public test coins.
        let (v, p) = packed
            .prove_with_rng(&mut UnwrapErr(KatRng(&seed)), &msg)
            .unwrap();
        let (w, q) = compact
            .prove_with_rng(&mut UnwrapErr(KatRng(&seed)), &msg)
            .unwrap();
        assert_eq!(v.as_coefficients(), w.as_coefficients());
        assert_eq!(packed.verifying_key().verify(&msg, &v, &p), Ok(()));
        assert_eq!(compact.verifying_key().verify(&msg, &w, &q), Ok(()));
        println!("{i} {} {}", p.as_bytes().len(), q.as_ref().len());
    }
}

#[test]
fn high_bits_round_ties_down() {
    let bin = 1 << Lav128::K;
    let half = bin / 2;
    for i in [0, 1, 2, 1024] {
        let tie = i * bin + half;
        assert_eq!(power2round::<Lav128>(tie), (i, half));
        assert_eq!(power2round::<Lav128>(tie + 1), (i + 1, 1 - half));
    }
}

#[test]
#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
fn rejection_margin_includes_both_endpoints() {
    let mut w = Array::<rq::Poly, <Lav128 as ParameterSet>::N>::default();
    let bin = 1i64 << Lav128::K;
    let bound = Lav128::REJECTION_BOUND as i64;
    assert_eq!(bound, bin / 2 - 32 * 16 * 61);

    for sign in [-1, 1] {
        w[47].poly[31] = bin + sign * bound;
        assert!(accepted::<Lav128>(&w));
        w[47].poly[31] += sign;
        assert!(!accepted::<Lav128>(&w));
    }
}
