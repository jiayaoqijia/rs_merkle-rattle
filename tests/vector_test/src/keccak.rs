// Copyright 2026 The rs_merkle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases for one hash function. keccak.rs is the same file, but for its first `use` line.

use rs_merkle::algorithms::Keccak256 as H;
use crate::cases::{hex, maybe};
use rs_merkle::{Hasher, MerkleProof, MerkleTree};

pub fn run(kind: u8, input: &[u8]) -> String {
    match kind {
        b'a' => tree(input),
        b'b' => proof(input),
        _ => history(input),
    }
}

fn leaf_of(seed: u8, index: usize) -> [u8; 32] {
    H::hash(&[seed, index as u8, (index >> 8) as u8])
}

/// A tree of input[1] leaves, a proof of the indices after input[2], and what the proof gives.
fn tree(input: &[u8]) -> String {
    let count = input[1] as usize;
    let seed = input[2];
    let mut leaves: Vec<[u8; 32]> = Vec::new();
    let mut i = 0;
    while i < count {
        leaves.push(leaf_of(seed, i));
        i += 1;
    }
    let tree: MerkleTree<H> = MerkleTree::from_leaves(&leaves);
    let mut indices: Vec<usize> = Vec::new();
    let mut proven: Vec<[u8; 32]> = Vec::new();
    let mut j = 3;
    while j < input.len() {
        let index = input[j] as usize;
        indices.push(index);
        if index < count {
            proven.push(leaves[index]);
        } else {
            proven.push(leaf_of(255, index));
        }
        j += 1;
    }
    let root = tree.root();
    let proof = tree.proof(&indices);
    let mut out = format!("{} {} {} ", maybe(root), tree.depth(), tree.leaves_len());
    out.push_str(&hex(&proof.to_bytes()));
    out.push(' ');
    match proof.root(&indices, &proven, count) {
        Ok(found) => out.push_str(&hex(&found)),
        Err(why) => out.push_str(&format!("{}", why)),
    }
    out.push(' ');
    match root {
        Some(root) => {
            out.push_str(&format!(
                "{} {} {}",
                proof.verify(root, &indices, &proven, count),
                proof.verify(root, &indices, &proven, count + 1),
                proof.verify(root, &indices, &leaves, count)
            ));
        }
        None => out.push('-'),
    }
    out
}

/// A proof from the bytes after the indices, for a tree of input[1] leaves.
fn proof(input: &[u8]) -> String {
    if input.len() < 5 {
        return String::from("short");
    }
    let count = input[1] as usize;
    let seed = input[2];
    let total = input[3] as usize;
    let k = input[4] as usize;
    let mut indices: Vec<usize> = Vec::new();
    let mut proven: Vec<[u8; 32]> = Vec::new();
    let mut j = 5;
    while j < 5 + k && j < input.len() {
        let index = input[j] as usize;
        indices.push(index);
        if index < count {
            proven.push(leaf_of(seed, index));
        } else {
            proven.push(leaf_of(255, index));
        }
        j += 1;
    }
    let bytes = &input[j..];
    match MerkleProof::<H>::from_bytes(bytes) {
        Ok(proof) => {
            let mut out = format!("{} ", proof.proof_hashes().len());
            match proof.root(&indices, &proven, total) {
                Ok(found) => out.push_str(&hex(&found)),
                Err(why) => out.push_str(&format!("{}", why)),
            }
            out.push(' ');
            match proof.root(&indices, &proven[..proven.len() / 2], total) {
                Ok(found) => out.push_str(&hex(&found)),
                Err(why) => out.push_str(&format!("{}", why)),
            }
            out.push_str(if proof.to_bytes() == bytes { " same" } else { " other" });
            out
        }
        Err(why) => format!("{}", why),
    }
}

/// Inserts, appends, commits and rollbacks, as the bytes after input[1] say.
fn history(input: &[u8]) -> String {
    let seed = input[1];
    let mut tree: MerkleTree<H> = MerkleTree::new();
    let mut made = 0;
    let mut out = String::new();
    let mut j = 2;
    while j < input.len() {
        let op = input[j] % 6;
        if op == 0 || op == 1 {
            tree.insert(leaf_of(seed, made));
            made += 1;
        } else if op == 2 {
            let mut more: Vec<[u8; 32]> = Vec::new();
            let mut k = 0;
            while k < (input[j] / 6) % 5 {
                more.push(leaf_of(seed, made));
                made += 1;
                k += 1;
            }
            tree.append(&mut more);
        } else if op == 3 {
            tree.commit();
        } else if op == 4 {
            tree.rollback();
        } else {
            tree.abort_uncommitted();
        }
        let root = tree.root();
        out.push_str(&format!(
            "{}:{}:{}:{};",
            maybe(root),
            maybe(tree.uncommitted_root()),
            tree.leaves_len(),
            match tree.leaves() {
                Some(leaves) => leaves.len(),
                None => 9999,
            }
        ));
        j += 1;
    }
    out
}
