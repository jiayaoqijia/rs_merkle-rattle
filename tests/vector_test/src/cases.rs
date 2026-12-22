// Copyright 2026 The rs_merkle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What one line of the test file says. tests/oracle compiles this file too, against the Rust crate, so both programs make
// the same calls.

use rs_merkle::utils::indices::{proof_indices_by_layers, tree_depth};

pub const KINDS: &[u8] = b"abcd";

pub fn result(kind: u8, input: &[u8]) -> String {
    if kind == b'd' {
        return depths(input);
    }
    if input.len() < 3 {
        return String::from("short");
    }
    if input[0] % 2 == 0 {
        crate::sha::run(kind, input)
    } else {
        crate::keccak::run(kind, input)
    }
}

pub fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::new();
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

pub fn maybe(hash: Option<[u8; 32]>) -> String {
    match hash {
        Some(hash) => hex(&hash),
        None => String::from("-"),
    }
}

pub fn list(items: &[usize]) -> String {
    let mut out = String::new();
    for &item in items {
        out.push_str(&format!("{},", item));
    }
    out
}

/// tree_depth of a number of eight bytes, and the indices that a proof of the indices after it needs.
fn depths(input: &[u8]) -> String {
    let mut count: usize = 0;
    let mut i = 0;
    while i < 8 && i < input.len() {
        count = count * 256 + input[i] as usize;
        i += 1;
    }
    let mut indices: Vec<usize> = Vec::new();
    while i < input.len() {
        indices.push(input[i] as usize);
        i += 1;
    }
    let small = count % 300;
    let mut out = format!("{} {} ", tree_depth(count), tree_depth(small));
    for layer in proof_indices_by_layers(&indices, small) {
        out.push_str(&list(&layer));
        out.push('/');
    }
    out
}
