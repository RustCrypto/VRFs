//! Known-answer tests for the translated Rust implementation. See data/README.md.

use lav_vrf::{
    lav::lav::{
        LanesPlusRq, LanesPlusRqCrt, LanesPublicParams, LanesRqhat, LavOutput, LavPublicKey,
        LavPublicParams, LavSecretKey, lav_keygen, lav_paramgen, lav_verify,
    },
    prg::aes256ctr::Aes256Ctr,
};
use std::{collections::BTreeMap, fmt::Debug, slice, str::FromStr};

const LAV_L: usize = 40;
const LAV_N: usize = 48;
const GAMMA_LEN: usize = 2 * 32;
const EMPTY_PK: LavPublicKey = LavPublicKey {
    t: [LanesPlusRq { poly: [0; 32] }; LAV_N],
};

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
    let lines: Vec<_> = include_str!("data/lav-kats.rsp").lines().collect();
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

    fn rng(&self, name: &str) -> Aes256Ctr {
        let seed: [u8; 32] = self.bytes(name).try_into().unwrap();
        Aes256Ctr::new(&seed, 0)
    }

    fn parameters(&self) -> Box<[LavPublicParams]> {
        const POLY: LanesRqhat = LanesRqhat { poly: [0; 128] };
        const CRT: LanesPlusRqCrt = LanesPlusRqCrt {
            poly_q0: [0; 32],
            poly_p: [0; 32],
        };
        static EMPTY: LavPublicParams = LavPublicParams {
            pp_prime: LanesPublicParams {
                B0: [[POLY; 22]; 7],
                b: [[POLY; 22]; 9],
            },
            A_crt: [[CRT; LAV_L]; LAV_N],
        };
        // Copy directly to the heap without a full parameter set on the test thread's stack.
        let mut pp = Box::<[LavPublicParams]>::from(slice::from_ref(&EMPTY));
        lav_paramgen(&mut pp[0], &mut self.rng("param_seed"));
        pp
    }

    fn keypair(&self, pp: &LavPublicParams) -> (LavPublicKey, LavSecretKey) {
        let mut pk = EMPTY_PK;
        let mut sk = LavSecretKey {
            s: [LanesPlusRq::default(); LAV_L],
        };
        lav_keygen(&mut pk, &mut sk, pp, &mut self.rng("key_seed"));
        (pk, sk)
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

    fn public_key(&self, pk: &mut LavPublicKey) {
        self.coefficients("pk.t", pk.t.iter_mut().flat_map(|p| &mut p.poly));
    }

    fn output(&self, out: &mut LavOutput) {
        macro_rules! polys {
            ($name:literal, $polys:expr) => {
                self.coefficients($name, $polys.iter_mut().flat_map(|p| &mut p.poly))
            };
        }
        self.coefficients("v", &mut out.v.poly);
        let t = &mut out.sigma.t;
        polys!("sigma.t.t0", t.t0);
        polys!("sigma.t.t", t.t);
        let pi = &mut out.sigma.pi;
        self.coefficients("sigma.pi.c", &mut pi.c.poly);
        polys!("sigma.pi.z", pi.z);
        self.coefficients("sigma.pi.f", &mut pi.f.poly);
        let p = &mut pi.lanes_proof;
        polys!("sigma.pi.lanes_proof.tN", p.tN);
        polys!("sigma.pi.lanes_proof.w", p.w);
        // LaV uses four of the six alpha slots in the LANES proof.
        polys!("sigma.pi.lanes_proof.alpha", p.alpha[..4]);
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

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[test]
fn evaluate() {
    use lav_vrf::{UnsupportedCpu, lav::lav::lav_eval};

    let supported = is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("sse4.1");
    let mut out = LavOutput::default();
    out.v.poly.fill(-1);
    out.sigma.pi.lanes_proof.gamma.push(-1);
    for kat in vectors(Mode::Compare) {
        let pp = &kat.parameters()[0];
        let msg = kat.bytes("msg");
        let (pk, sk) = kat.keypair(pp);
        let mut rng = kat.rng("eval_seed");
        let result = lav_eval(&mut out, pp, &pk, &sk, &msg, &mut rng);
        if supported {
            result.unwrap();
            kat.output(&mut out);
        } else {
            assert_eq!(result, Err(UnsupportedCpu));
            assert_eq!(out.v.poly, [-1; 32]);
            assert_eq!(out.sigma.pi.lanes_proof.gamma, [-1]);
            let mut actual = [0; 64];
            let mut expected = [0; 64];
            rng.fill(&mut actual);
            kat.rng("eval_seed").fill(&mut expected);
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn keygen() {
    for kat in vectors(Mode::Compare) {
        let (mut pk, mut sk) = kat.keypair(&kat.parameters()[0]);
        kat.public_key(&mut pk);
        kat.coefficients("sk.s", sk.s.iter_mut().flat_map(|p| &mut p.poly));
    }
}

#[test]
fn verify_reference_proofs() {
    for kat in vectors(Mode::Load) {
        let pp = &kat.parameters()[0];
        let mut pk = EMPTY_PK;
        kat.public_key(&mut pk);
        let mut out = LavOutput::default();
        out.sigma.pi.z.resize(LAV_L, LanesPlusRq::default());
        out.sigma.pi.lanes_proof.gamma.resize(GAMMA_LEN, 0);
        kat.output(&mut out);

        let verify_proof = |msg: &[u8], out: &LavOutput| lav_verify(pp, &pk, msg, out);
        let verify = |name: &str, msg: &[u8], out: &LavOutput| {
            let expected = kat.fields[name].parse::<i32>().unwrap();
            let actual = verify_proof(msg, out);
            assert_eq!(actual, expected, "KAT {} {name}", kat.count);
        };
        let mut msg = kat.bytes("msg");
        verify("verify", &msg, &out);
        msg.push(0);
        verify("verify_msg_plus_00", &msg, &out);
        msg.pop();
        out.v.poly[0] ^= 1;
        verify("verify_v0_xor_1", &msg, &out);
        out.v.poly[0] ^= 1;

        // Check both sides of each length using an otherwise valid reference proof.
        let last_z = out.sigma.pi.z.pop().unwrap();
        assert_eq!(verify_proof(&msg, &out), 0);
        out.sigma.pi.z.extend([last_z, last_z]);
        assert_eq!(verify_proof(&msg, &out), 0);
        out.sigma.pi.z.pop();

        let last_gamma = out.sigma.pi.lanes_proof.gamma.pop().unwrap();
        assert_eq!(verify_proof(&msg, &out), 0);
        out.sigma
            .pi
            .lanes_proof
            .gamma
            .extend([last_gamma, last_gamma]);
        assert_eq!(verify_proof(&msg, &out), 0);
    }
}
