# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `rs_merkle`

Copyright (c) 2021 Anton Suprunchuk, under the [MIT license](licenses/rs_merkle/LICENSE.md).

| Files | Follow |
|:--|:--|
| `rs_merkle/src` | The names and signatures of its types and functions, in version 1.5.0, and the steps of its algorithms, so that the results are the same |
| `rs_merkle/src/error.rt` | The kinds of its errors and their messages |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## SHA-256, from openssl-rattle by way of scrypt-rattle

The folder `sha256` was copied unchanged from
[scrypt-rattle](https://github.com/jiayaoqijia/scrypt-rattle/tree/dae58aa49f17921f9f603ea529bc283a8d332582/sha256) at
commit `dae58aa`, which copied it unchanged from
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/43cc3746b402e8f8d1c53a0adc402b763df2dcdb/crypto/sha256)
at commit `43cc374`. Both are by the same author, under GPL-3.0-only. The code follows OpenSSL's `crypto/sha/sha256.c`,
copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE). Each file with code
keeps that notice.

## Keccak, from tiny-keccak-rattle

The folder `tiny_keccak` was copied unchanged from
[tiny-keccak-rattle](https://github.com/jiayaoqijia/tiny-keccak-rattle/tree/bfb519718dae3649ae2c16e3d5e1bc7d95560377/tiny_keccak)
at commit `bfb5197`, by the same author, under GPL-3.0-only. Its own THIRD_PARTY.md names its sources: openssl-rattle
and evm-rattle by the same author, OpenSSL under the Apache License 2.0, and the Rust crate `tiny-keccak` by Marek
Kotewicz under [CC0 1.0](licenses/tiny-keccak/LICENSE).

## borsh-rattle

By the same author, under GPL-3.0-only. The frame of the tests and of the benchmarks is adapted from
[borsh-rattle](https://github.com/jiayaoqijia/borsh-rattle).

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
