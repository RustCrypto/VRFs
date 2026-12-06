//! Standalone byte-vector generator. Feed it the output of `kat --full` from
//! tarcieri/lav@64574f85c576679eb3216ca71079829b0ede2b11. See ../../../PACKED.md.

use std::{collections::BTreeMap, env, fmt::Write, fs, io, path::PathBuf};

enum Encoding {
    Challenge,
    Residue,
    Ternary,
    Rice(usize, u32),
}

use Encoding::*;

const FIELDS: &[(&str, usize, Encoding)] = &[
    ("sigma.pi.c", 32, Challenge),
    ("sigma.pi.z", 1280, Rice(17, 1_318_888)),
    ("sigma.pi.f", 32, Rice(19, 6_256_029)),
    ("sigma.t.t0", 896, Residue),
    ("sigma.t.t", 768, Residue),
    ("sigma.pi.lanes_proof.tN", 384, Residue),
    ("sigma.pi.lanes_proof.alpha", 512, Residue),
    ("sigma.pi.lanes_proof.gamma", 64, Residue),
    ("sigma.pi.lanes_proof.h", 128, Residue),
    ("sigma.pi.lanes_proof.v", 128, Residue),
    ("sigma.pi.lanes_proof.v_prime", 128, Residue),
    ("sigma.pi.lanes_proof.c", 128, Ternary),
    ("sigma.pi.lanes_proof.z", 2816, Rice(7, 32768)),
];

fn encode(record: &BTreeMap<&str, &str>) -> Vec<u8> {
    let mut bits = String::new();
    for (name, count, code) in FIELDS {
        let values: Vec<i32> = record[name]
            .split_ascii_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();
        assert_eq!(values.len(), *count, "{name}");
        for x in values {
            let sign = if x < 0 { '1' } else { '0' };
            let magnitude = x.unsigned_abs();
            match code {
                Challenge => {
                    assert!((1..=16).contains(&magnitude));
                    write!(bits, "{sign}{:04b}", magnitude - 1).unwrap();
                }
                Residue => {
                    let q = 67_112_897;
                    let short = (1 << 27) - q;
                    assert!((0..q).contains(&x));
                    if x < short {
                        write!(bits, "{x:026b}").unwrap();
                    } else {
                        write!(bits, "{:027b}", x + short).unwrap();
                    }
                }
                Ternary => bits.push_str(match x {
                    -1 => "00",
                    0 => "01",
                    1 => "10",
                    _ => panic!("invalid ternary coefficient"),
                }),
                Rice(low, bound) => {
                    assert!(magnitude <= *bound);
                    if *low == 7 {
                        i16::try_from(x).unwrap();
                    }
                    let unit = 1 << low;
                    write!(bits, "{sign}{:0low$b}", magnitude % unit).unwrap();
                    bits.extend(std::iter::repeat_n('0', (magnitude / unit) as usize));
                    bits.push('1');
                }
            }
        }
    }
    while !bits.len().is_multiple_of(8) {
        bits.push('0');
    }
    bits.as_bytes()
        .chunks_exact(8)
        .map(|byte| u8::from_str_radix(str::from_utf8(byte).unwrap(), 2).unwrap())
        .collect()
}

fn main() {
    let out = PathBuf::from(env::args_os().nth(1).expect("expected output directory"));
    let input = io::read_to_string(io::stdin().lock()).unwrap();
    for (id, block) in input.trim_end().split("\n\n").enumerate() {
        let record: BTreeMap<_, _> = block
            .lines()
            .map(|line| {
                let (name, value) = line.split_once('=').unwrap();
                (name.trim(), value.trim())
            })
            .collect();
        assert_eq!(record["count"].parse::<usize>().unwrap(), id);
        fs::write(out.join(format!("{id}.bin")), encode(&record)).unwrap();
    }
}
