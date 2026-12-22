// Copyright 2026 The rs_merkle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `rs_merkle`, with which it compares: see README.md.

use rs_merkle::algorithms::{Keccak256, Sha256};
use rs_merkle::{Hasher, MerkleProof, MerkleTree};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 15;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<36} {:>11}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn sha_leaves(count: usize) -> Vec<[u8; 32]> {
    let mut leaves: Vec<[u8; 32]> = Vec::new();
    let mut i = 0;
    while i < count {
        leaves.push(Sha256::hash(&[i as u8, (i >> 8) as u8]));
        i += 1;
    }
    leaves
}

fn keccak_leaves(count: usize) -> Vec<[u8; 32]> {
    let mut leaves: Vec<[u8; 32]> = Vec::new();
    let mut i = 0;
    while i < count {
        leaves.push(Keccak256::hash(&[i as u8, (i >> 8) as u8]));
        i += 1;
    }
    leaves
}

fn build_sha(name: &str, leaves: &Vec<[u8; 32]>, rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let tree: MerkleTree<Sha256> = MerkleTree::from_leaves(black_box(leaves));
            black_box(tree.root());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, rounds);
}

fn build_keccak(name: &str, leaves: &Vec<[u8; 32]>, rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let tree: MerkleTree<Keccak256> = MerkleTree::from_leaves(black_box(leaves));
            black_box(tree.root());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, rounds);
}

/// Times making a proof of these leaves, and checking it.
fn prove(name: &str, tree: &MerkleTree<Sha256>, leaves: &Vec<[u8; 32]>, indices: &Vec<usize>, rounds: usize) {
    let mut proven: Vec<[u8; 32]> = Vec::new();
    for &i in indices {
        proven.push(leaves[i]);
    }
    let root = match tree.root() {
        Some(root) => root,
        None => return,
    };
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let proof = tree.proof(black_box(indices));
            black_box(proof.proof_hashes().len());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(&format!("{} proof", name), best, rounds);
    let proof: MerkleProof<Sha256> = tree.proof(indices);
    if !proof.verify(root, indices, &proven, leaves.len()) {
        println!("{}: the proof doesn't check", name);
    }
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(proof.verify(black_box(root), indices, &proven, leaves.len()));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(&format!("{} verify", name), best, rounds);
}

pub fn all() {
    let leaves = sha_leaves(1024);
    build_sha("tree of 1024, SHA-256", &leaves, 20);
    build_keccak("tree of 1024, Keccak-256", &keccak_leaves(1024), 20);
    build_sha("tree of 16, SHA-256", &sha_leaves(16), 2000);
    let tree: MerkleTree<Sha256> = MerkleTree::from_leaves(&leaves);
    prove("1 of 1024", &tree, &leaves, &vec![700], 2000);
    let mut some: Vec<usize> = Vec::new();
    let mut i = 3;
    while i < 1024 {
        some.push(i);
        i += 33;
    }
    prove("32 of 1024", &tree, &leaves, &some, 100);
}
