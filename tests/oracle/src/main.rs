// Copyright 2026 The rs_merkle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `rs_merkle` 1.5.0 gives.
//!
//! A line is `KIND INPUT RESULT`. KIND is a letter, which says what `cases.rs` does with the bytes INPUT, in hexadecimal
//! after an `x`. RESULT is the text that it gives.
//!
//! The inputs are trees of up to 255 leaves with proofs of sorted sets of leaves, and also of unsorted ones, with
//! repeats and indices past the end; proofs as bytes, right and with a mistake; and series of inserts, commits and
//! rollbacks.

#[path = "../../vector_test/src/cases.rs"]
mod cases;
#[path = "../../vector_test/src/keccak.rs"]
mod keccak;
#[path = "../../vector_test/src/sha.rs"]
mod sha;

use rs_merkle::algorithms::{Keccak256, Sha256};
use rs_merkle::{Hasher, MerkleTree};
use std::io::Write;

/// SplitMix64
struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: u64) -> usize {
        (self.next() % limit) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    fn count(&mut self) -> usize {
        match self.below(8) {
            0 => self.below(3),
            1 | 2 | 3 => self.below(17),
            4 | 5 => self.below(70),
            _ => self.below(256),
        }
    }

    /// Indices of leaves: mostly a sorted set, sometimes in any order, with repeats or past the end.
    fn indices(&mut self, count: usize) -> Vec<u8> {
        let mut out = Vec::new();
        match self.below(5) {
            0 => {
                let k = self.below(6);
                for _ in 0..k {
                    out.push(self.below(count as u64 + 3) as u8);
                }
            }
            _ => {
                let chance = 1 + self.below(6) as u64;
                for i in 0..count {
                    if self.below(chance * 2) == 0 {
                        out.push(i as u8);
                    }
                }
                if out.is_empty() && count > 0 {
                    out.push(self.below(count as u64) as u8);
                }
            }
        }
        out
    }
}

fn leaf_of<H: Hasher<Hash = [u8; 32]>>(seed: u8, index: usize) -> [u8; 32] {
    H::hash(&[seed, index as u8, (index >> 8) as u8])
}

/// The bytes of a right proof, for kind b.
fn proof_bytes<H: Hasher<Hash = [u8; 32]>>(count: usize, seed: u8, indices: &[u8]) -> Vec<u8> {
    let leaves: Vec<[u8; 32]> = (0..count).map(|i| leaf_of::<H>(seed, i)).collect();
    let tree: MerkleTree<H> = MerkleTree::from_leaves(&leaves);
    let wanted: Vec<usize> = indices.iter().map(|&i| i as usize).collect();
    tree.proof(&wanted).to_bytes()
}

fn inputs(kind: u8, r: &mut Random) -> Vec<Vec<u8>> {
    let mut all = vec![vec![], vec![0], vec![1, 2]];
    for _ in 0..4000 {
        let hasher = r.below(2) as u8;
        let count = r.count();
        let seed = r.next() as u8;
        let input = match kind {
            b'a' => {
                let mut input = vec![hasher, count as u8, seed];
                input.extend(r.indices(count));
                input
            }
            b'b' => {
                let indices = r.indices(count);
                let total = if r.below(4) == 0 { r.count() } else { count };
                let mut input = vec![hasher, count as u8, seed, total as u8, indices.len() as u8];
                input.extend(&indices);
                let mut bytes = if hasher == 0 {
                    proof_bytes::<Sha256>(count, seed, &indices)
                } else {
                    proof_bytes::<Keccak256>(count, seed, &indices)
                };
                match r.below(7) {
                    0 | 1 | 2 => {}
                    3 => {
                        if !bytes.is_empty() {
                            let at = r.below(bytes.len() as u64);
                            bytes[at] ^= 1 << r.below(8);
                        }
                    }
                    4 => bytes.truncate(bytes.len().saturating_sub(32)),
                    5 => bytes.extend(r.bytes(32)),
                    _ => {
                        let at = r.below(bytes.len() as u64 + 1);
                        bytes.truncate(at);
                    }
                }
                input.extend(bytes);
                input
            }
            b'c' => {
                let mut input = vec![hasher, seed];
                let len = r.below(40);
                input.extend(r.bytes(len));
                input
            }
            _ => {
                let mut input = r.next().to_be_bytes().to_vec();
                if r.below(3) == 0 {
                    let shift = r.below(64) as u32;
                    input = (r.next() >> shift).to_be_bytes().to_vec();
                }
                let n = r.count();
                let mut indices: Vec<u8> = r.indices(n);
                indices.sort();
                input.extend(indices);
                input
            }
        };
        all.push(input);
    }
    all
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random { state: 20261223 };
    let mut lines = 0;
    for &kind in cases::KINDS {
        for input in inputs(kind, &mut random) {
            write!(out, "{} x", kind as char).unwrap();
            for byte in &input {
                write!(out, "{byte:02x}").unwrap();
            }
            writeln!(out, " {}", cases::result(kind, &input)).unwrap();
            lines += 1;
        }
    }
    println!("{lines} cases");
}
