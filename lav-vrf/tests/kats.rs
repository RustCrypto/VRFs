//! Known-answer tests for the translated Rust implementation. See data/README.md.
#![cfg(any(target_arch = "x86", target_arch = "x86_64"))]

use lav_vrf::{
    lav::lav::{
        LANES_PLUS_Rq, LAV_PK, LAV_PP, LAV_SK, LAV_VRF, aes256ctr_ctx, lav_eval, lav_keygen,
        lav_paramgen, lav_verify,
    },
    prg::aes256ctr::aes256ctr_init,
};
use std::{collections::BTreeMap, ffi::c_void, fmt::Debug, mem, slice, str::FromStr};

const LAV_L: usize = 40;
const GAMMA_LEN: usize = 2 * 32;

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

    fn rng(&self, name: &str) -> aes256ctr_ctx {
        let seed: [u8; 32] = self.bytes(name).try_into().unwrap();
        // aes256ctr_init leaves the spare round-key slot untouched.
        let mut ctx = unsafe { mem::zeroed() };
        unsafe { aes256ctr_init(&mut ctx, seed.as_ptr(), 0) };
        aes256ctr_ctx {
            rkeys: ctx.rkeys,
            n: ctx.n,
        }
    }

    fn parameters(&self) -> Box<LAV_PP> {
        let mut pp = Box::<LAV_PP>::new_uninit();
        // Match the reference driver's zero-initialized parameter storage, on the heap.
        unsafe {
            pp.as_mut_ptr().write_bytes(0, 1);
            let mut pp = pp.assume_init();
            lav_paramgen(&mut *pp, &mut self.rng("param_seed"));
            pp
        }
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

    fn public_key(&self, pk: &mut LAV_PK) {
        self.coefficients("pk.t", pk.t.iter_mut().flat_map(|p| &mut p.poly));
    }

    fn output(&self, out: &mut LAV_VRF, z: &mut [LANES_PLUS_Rq], gamma: &mut [i64]) {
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
        polys!("sigma.pi.z", z);
        self.coefficients("sigma.pi.f", &mut pi.f.poly);
        let p = &mut pi.lanes_proof;
        polys!("sigma.pi.lanes_proof.tN", p.tN);
        polys!("sigma.pi.lanes_proof.w", p.w);
        // LaV uses four of the six alpha slots in the LANES proof.
        polys!("sigma.pi.lanes_proof.alpha", p.alpha[..4]);
        self.coefficients("sigma.pi.lanes_proof.gamma", gamma);
        self.coefficients("sigma.pi.lanes_proof.h", &mut p.h.poly);
        self.coefficients("sigma.pi.lanes_proof.v", &mut p.v.poly);
        self.coefficients("sigma.pi.lanes_proof.v_prime", &mut p.v_prime.poly);
        self.coefficients("sigma.pi.lanes_proof.c", &mut p.c.poly);
        polys!("sigma.pi.lanes_proof.z", p.z);
    }
}

struct Generated(LAV_VRF);

impl Drop for Generated {
    fn drop(&mut self) {
        unsafe extern "C" {
            fn free(ptr: *mut c_void);
        }
        // lav_eval allocates these two buffers with malloc.
        unsafe {
            free(self.0.sigma.pi.z.cast());
            free(self.0.sigma.pi.lanes_proof.gamma.cast());
        }
    }
}

#[test]
fn keygen_and_evaluate() {
    assert!(
        is_x86_feature_detected!("aes")
            && is_x86_feature_detected!("ssse3")
            && is_x86_feature_detected!("avx2")
            && is_x86_feature_detected!("fma"),
        "LaV evaluation requires AES, SSSE3, AVX2 and FMA"
    );
    for kat in vectors(Mode::Compare) {
        let pp = kat.parameters();
        let msg = kat.bytes("msg");
        let mut pk: LAV_PK = unsafe { mem::zeroed() };
        let mut sk: LAV_SK = unsafe { mem::zeroed() };
        unsafe { lav_keygen(&mut pk, &mut sk, &*pp, &mut kat.rng("key_seed")) };
        kat.public_key(&mut pk);
        kat.coefficients("sk.s", sk.s.iter_mut().flat_map(|p| &mut p.poly));

        let mut out = Generated(unsafe { mem::zeroed() });
        unsafe {
            lav_eval(
                &mut out.0,
                &*pp,
                &pk,
                &sk,
                msg.as_ptr(),
                msg.len(),
                &mut kat.rng("eval_seed"),
            );
            let z = slice::from_raw_parts_mut(out.0.sigma.pi.z, LAV_L);
            let gamma = slice::from_raw_parts_mut(out.0.sigma.pi.lanes_proof.gamma, GAMMA_LEN);
            kat.output(&mut out.0, z, gamma);
        }
    }
}

#[test]
fn verify_reference_proofs() {
    assert!(
        is_x86_feature_detected!("aes") && is_x86_feature_detected!("ssse3"),
        "LaV parameter generation requires AES and SSSE3"
    );
    for kat in vectors(Mode::Load) {
        let pp = kat.parameters();
        let mut pk: LAV_PK = unsafe { mem::zeroed() };
        kat.public_key(&mut pk);
        let mut out: LAV_VRF = unsafe { mem::zeroed() };
        let mut z = [LANES_PLUS_Rq { poly: [0; 32] }; LAV_L];
        let mut gamma = [0; GAMMA_LEN];
        kat.output(&mut out, &mut z, &mut gamma);
        out.sigma.pi.z = z.as_mut_ptr();
        out.sigma.pi.lanes_proof.gamma = gamma.as_mut_ptr();

        let verify = |name: &str, msg: &[u8], out: &LAV_VRF| {
            let expected = kat.fields[name].parse::<i32>().unwrap();
            let actual = unsafe { lav_verify(&*pp, &pk, msg.as_ptr(), msg.len(), out) };
            assert_eq!(actual, expected, "KAT {} {name}", kat.count);
        };
        let mut msg = kat.bytes("msg");
        verify("verify", &msg, &out);
        msg.push(0);
        verify("verify_msg_plus_00", &msg, &out);
        msg.pop();
        out.v.poly[0] ^= 1;
        verify("verify_v0_xor_1", &msg, &out);
    }
}
