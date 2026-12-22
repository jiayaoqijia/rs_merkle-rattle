<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">rs_merkle-rattle</h1>

<p align="center">
  <strong>Merkle trees, their proofs and multiproofs, where each result is the one that a definition gives, and the proofs say so</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/antouhou/rs-merkle"><code>rs_merkle</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20rs__merkle%201.5.0-16%2C012%20cases-blue" alt="tested against rs_merkle 1.5.0: 16,012 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> - **Proved, for a proof of one leaf:** if it is accepted, the leaf is in the tree at that index, or the proof shows
>   two inputs with one hash. And a proof that `MerkleTree::proof` makes for a leaf is accepted.
> - **Tested and not proved:** the second of these for a proof of several leaves at once, and which `Error` a refused
>   proof gets. **Not proved:** the first for several leaves. What `verify` accepts is proved for any number of leaves:
>   exactly the proofs whose root, worked out as the definition says, is the given one.
> - **Leaves and inner nodes are hashed alike**, as in the crate, so an inner node can be passed off as a leaf. Hash
>   your leaves with a prefix of their own, and take the count of leaves from a source that you trust.
> - **Missing:** SHA-384, hash types other than 32 bytes, the serializer trait with the reversed order, and
>   `PartialTree` as a public type. [The list](#what-is-missing).

A Merkle tree hashes its leaves two by two, and the hashes two by two, up to one root. A proof that some leaves are in
the tree gives the hashes of the other nodes that the root needs. Light clients, rollups and data stores use them to
show that an item is part of a set that someone committed to. This library builds such trees, makes and checks
proofs of one leaf or many, and keeps commits that it can roll back, with the interface of the Rust crate `rs_merkle`
1.5.0. Each function's result is proved to be the one that a definition of the crate's tree and its proof check gives.

```rust
use rs_merkle::algorithms::Sha256;
use rs_merkle::{Hash, Hasher, MerkleProof, MerkleTree};

let leaves: Vec<Hash> =
    vec![Sha256::hash(b"a"), Sha256::hash(b"b"), Sha256::hash(b"c"), Sha256::hash(b"d"), Sha256::hash(b"e")];
let tree: MerkleTree<Sha256> = MerkleTree::from_leaves(&leaves);
let root = match tree.root() {
    Some(root) => root,                                    // d71f8983…
    None => return,
};
let indices = vec![1usize, 3];
let proven = vec![leaves[1], leaves[3]];
let proof = tree.proof(&indices);                          // 3 hashes
let fine = proof.verify(root, &indices, &proven, leaves.len());   // true
```

| Claim | Basis |
|:--|:--|
| `from_leaves`, `root`, `commit`, `rollback` and the rest give the tree that the definition gives for the leaves | **Proved**, for every list of leaves |
| `proof` gives the hashes that the definition picks for the indices | **Proved**, for every tree and every list of indices |
| `MerkleProof::root` gives the root that the definition works out, or an error where it gives none, and `verify` is true only for that root | **Proved**, for every proof and input |
| SHA-256 is FIPS 180-4 and Keccak-256 is Keccak with Ethereum's padding | **Proved**, by the copied packages |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results and error messages as the Rust crate, in 16,012 cases | **Tested** |
| A proof from `proof` passes `verify` | **Tested**, in the same cases |
| It takes between 0.6 and 2.2 times as long as the Rust crate | **Measured**, on one machine |

**Related work.** [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36)
has Merkle trees of its own, in its folders `merkle` and `merkle_tree`, with a different interface.

## Features

- **The interface of `rs_merkle` 1.5.0**: `MerkleTree` with `from_leaves`, `root`, `proof`, `insert`, `append`,
  `commit`, `rollback`, `uncommitted_root`, `depth`, `leaves`; `MerkleProof` with `root`, `verify`, `to_bytes`,
  `from_bytes`; the hex forms; `utils::indices` and `utils::collections`.
- **Multiproofs**, of any set of leaves, as the crate makes and checks them, also for indices in any order or repeated.
- **SHA-256 and Keccak-256**, both proved, or any hash function of 32 bytes that implements `Hasher`.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then this block checks every proof, and runs the example, the tests and the benchmarks:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/rs_merkle-rattle.git
cd rs_merkle-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# The same benchmark here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores, and
those of the copied SHA-256 and Keccak packages.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rs_merkle_rattle")
local_path_override(module_name = "rs_merkle_rattle", path = "../rs_merkle-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@rs_merkle_rattle//rs_merkle",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on
definitions in [`rs_merkle/specs/Tree.antt`](rs_merkle/specs/Tree.antt). This is the whole tree:

```
up d (a ∷ b ∷ rest) = d (a ++ b) ∷ up d rest      -- two nodes have the hash of both as parent
up d [ a ] = [ a ]                                -- a node without a sibling goes up as it is
up d [] = []

layers d leaves = leaves, up d leaves, up d (up d leaves), …   -- one layer more than the bits of the count
```

`d` is the hash function. The same file defines what a proof holds (`helpers`), and how the crate works a root out of a
proof (`proof_root`): which indices each layer needs, how the proof's hashes fill them, and how each layer gives the one
above. That last definition follows the crate's algorithm step by step, so that its results, also for odd inputs, are
those of the crate.

```mermaid
flowchart LR
    src["<b>rs_merkle/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>rs_merkle/specs</b><br/>trees and proofs as definitions"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>rs_merkle/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `MerkleTree::from_leaves` | Its layers are `layers d leaves` |
| `root` | The first node of the last layer, or `None` for no leaves |
| `proof` | The hashes `helpers (layers) indices` |
| `insert`, `append`, `abort_uncommitted` | The leaves that wait for a commit, and nothing else, change |
| `commit` | The layers of the committed leaves and the new ones, and one more entry of the history |
| `rollback` | The layers of the leaves of the commit before, and one entry less |
| `uncommitted_root` | The root after a commit, without one |
| `MerkleProof::root` | `Ok` with the root that `proof_root` gives, or an error where it gives none |
| `verify` | True only if `proof_root` gives this root, and false otherwise |
| `to_bytes`, `from_bytes` | The hashes one after the other, and back, or an error for a length that isn't a multiple of 32 |
| `Sha256::hash`, `Keccak256::hash` | SHA-256 of FIPS 180-4, and Keccak-256 |
| `utils::indices` | The definitions of siblings, parents, depth and the indices that a proof needs |

So the code works out the same root as the definition, for every input. Two theorems in
[`specs/Law.antt`](rs_merkle/specs/Law.antt) say what that means for a proof of one leaf, for every hash function `d`
whose results all have the same length, and every tree of fewer than 2^64 leaves:

| Theorem | Says |
|:--|:--|
| `inclusion-one` | If the proof gives the root of the tree for the hash `h` at index `i`, then `h` is the leaf at `i`, or there are two different inputs with the same hash |
| `verify-proof-one` | The proof that `helpers` picks for the leaf at `i` gives the root of the tree |

The first takes the tree's true count of leaves, so take that count from a source that you trust. For several leaves in
one proof, neither is proved. That an honest proof of several leaves passes is tested, for every tree and set of leaves
of the tests. That nobody finds two inputs with one hash rests on the hash function, and no proof here can show it.

The tree hashes leaves and inner nodes in the same way, and moves a node without a sibling up unchanged, as the crate
does. A caller who wants leaves and inner nodes apart has to hash the leaves with a prefix first.

RustSec has no advisories for `rs_merkle`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. `proof_root` follows the crate's algorithm, so read it, or rely on the tests, to see what it accepts.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about time, or about which error comes back. A program can still end because it has no stack
or heap left. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines of `rs_merkle`, without comments and blank ones, and without the copied hash functions:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 610 | 245 | 296 |

The two theorems about a proof of one leaf, in `specs/Law.antt`, are another 615 lines.

The tactic proved most loops once each had an invariant in terms of the definition and a lemma for one more step of
it. The code was cut into small functions for that, such as `zip_from`, `pick_into` and `sort_nodes`, each with a
contract.

## Design

```mermaid
flowchart LR
    leaves["leaves"] --> up["<b>up</b><br/>pairs of nodes"]
    up --> layers["layers, up to the root"]
    layers --> pick["<b>proof</b><br/>siblings that are missing"]
    pick --> hashes["proof hashes"]
    hashes --> needed["<b>proof_indices_by_layers</b><br/>where each hash goes"]
    needed --> build["<b>build</b><br/>sort, pair, hash, layer by layer"]
    build --> root["a root, to compare"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class up,pick,needed,build step
    class root done
```

[`merkle_tree.rt`](rs_merkle/src/merkle_tree.rt) keeps the layers of the committed leaves, the count of leaves after
each commit and the leaves that wait. A commit and a rollback build the layers again from the leaves; the crate merges
a partial tree into them, and the tests show the same results. [`partial_tree.rt`](rs_merkle/src/partial_tree.rt) works
a root out of known nodes as the crate's `PartialTree` does, with a stable insertion sort.

## API

| Part | Available |
|:--|:--|
| `MerkleTree<T>` | `new`, `from_leaves`, `root`, `root_hex`, `proof`, `insert`, `append`, `commit`, `rollback`, `uncommitted_root`, `uncommitted_root_hex`, `abort_uncommitted`, `depth`, `leaves`, `leaves_len` |
| `MerkleProof<T>` | `new`, `root`, `root_hex`, `verify`, `proof_hashes`, `proof_hashes_hex`, `to_bytes`, `from_bytes` |
| `Hasher` | `hash`, with `algorithms::Sha256` and `algorithms::Keccak256`, and `concat_and_hash` |
| `Error`, `ErrorKind` | The crate's kinds and messages |
| `utils` | `indices::{is_left_index, get_sibling_index, sibling_indices, parent_index, parent_indices, tree_depth, div_ceil, proof_indices_by_layers}`, `collections::{difference, to_hex_string}` |

### What is missing

- `algorithms::Sha384`, and hashes of other sizes than 32 bytes: `Hash` is `[u8; 32]` here, where the crate lets the
  hasher choose.
- `MerkleProofSerializer`, `DirectHashesOrder` and `ReverseHashesOrder`. `to_bytes` and `from_bytes` use the direct
  order, as in the crate.
- `PartialTree` as a public type, `utils::indices::uneven_layers`, `TryFrom` for `MerkleProof`, and `Error::message`.
- A `no_std` build.

### What differs

- `insert` and `append` return nothing, where the crate returns `&mut Self` to chain calls.
- `concat_and_hash` is a function with an `Option<Hash>`, and not a method of `Hasher` with an `Option<&Hash>`.
- `get_sibling_index(usize::MAX)` and `depth()` of a tree without leaves wrap, as the crate does in a release build.

## Use it with an AI model

[`skills/rs_merkle-rattle`](skills/rs_merkle-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/rs_merkle-rattle
/plugin install rs_merkle-rattle@rs_merkle-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/rs_merkle-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Build a SHA-256 tree of these transactions, give me a proof of the third, and prove that my function returns the
> tree's root.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`rs_merkle/src`](rs_merkle/src) | The code, with its contracts |
| [`rs_merkle/specs`](rs_merkle/specs) | Trees and proofs as definitions, and lemmas |
| [`rs_merkle/proofs`](rs_merkle/proofs) | The proofs |
| [`sha256`](sha256), [`tiny_keccak`](tiny_keccak) | The proved hash functions, copied from other ports |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 16,012 cases, and compares each with what the Rust crate 1.5.0 gives, with SHA-256 and
with Keccak-256: trees of up to 255 leaves, with their root, depth and leaves; proofs of sorted sets of leaves, and of
indices in any order, repeated or past the end, with the root that they give and what `verify` says, also with a wrong
count of leaves; proofs as bytes, right, with a changed byte, a hash too few or too many, or cut anywhere; series of
inserts, appends, commits, rollbacks and aborts; and the indices that a proof needs, for counts up to 2⁶⁴ − 1. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>20 planted bugs, and the build refused each</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

| Function | Bug | Open goal |
|:--|:--|:--|
| `get_sibling_index` | Gives an odd index's sibling on the right | `returns` |
| `parent_indices` | Keeps a parent twice | The loop's invariant |
| `tree_depth` | Gives one layer too few | `returns` |
| `difference` | Keeps the items that both lists have | The loop's invariant |
| `insert` (the sort) | Puts an equal item before the others | The loop's invariant |
| `concat_and_hash` | Hashes the right node first | `returns` |
| `up` (a whole tree) | Hashes a lone node with itself | The loop's invariant |
| `parent_layer` (a partial tree) | Hashes a lone node with itself | The loop's invariant |
| `proof_indices_by_layers` | Rounds the count of a layer down | The loop's invariant |
| `proof_indices_by_layers` | Misses the last node of an odd layer | The loop's invariant |
| `root` | Accepts more hashes than it uses | `found` |
| `root` | Uses a proof hash twice | The loop's invariant |
| `verify` | Accepts any root | `yes` |
| `pick_into` (making a proof) | Leaves out the last node of a layer | The loop's invariant, and an overflow |
| `rollback` | Goes back to the first commit | `returns` |
| `from_bytes` | Wants a multiple of 64 bytes | `failed` |
| `layers_of` | Builds one layer too few | `returns` |
| `build` | Doesn't sort a layer | `failed`, and the loop's invariant |
| `top` (the root) | Gives the first leaf | `returns`, and a bound |
| `commit` | Forgets the new leaves | `added` |

With the originals back, the build passes again.

</details>

## Benchmarks

The lower the better. `Rust` is `rs_merkle` 1.5.0, compiled by rustc 1.97 with LTO, with `sha2` and `tiny-keccak`. Rattle
always uses AVX2, and the last column lets Rust do that too.

| Case | This port | Rust | Rust, AVX2 |
|:--|--:|--:|--:|
| Tree of 1024 leaves, SHA-256 | 1.20 ms | 1.48 ms | 0.94 ms |
| Tree of 1024 leaves, Keccak-256 | 0.84 ms | 1.38 ms | 0.78 ms |
| Tree of 16 leaves, SHA-256 | 18.1 µs | 17.0 µs | 15.3 µs |
| Proof of 1 of 1024 leaves | 1.34 µs | 1.71 µs | 1.67 µs |
| Check of that proof | 17.6 µs | 20.9 µs | 12.4 µs |
| Proof of 32 of 1024 leaves | 8.5 µs | 8.4 µs | 6.6 µs |
| Check of that proof | 395 µs | 182 µs | 179 µs |

The best of three runs, on one x86-64 machine with AVX2 that other jobs shared, with the commands of the
[quickstart](#quickstart). The check of a multiproof sorts with insertion, which costs more as the proof grows.

## FAQ

### Does a proved `verify` mean a proof can't be forged?

For a proof of one leaf, it means that a forged proof gives you two inputs with the same hash (`inclusion-one`). That
nobody can find such a pair rests on the hash function, and no proof here can show that. You also need the right root
and the right count of leaves.

### Why follow the crate's algorithm, odd inputs and all?

So that a program can move between the two, and get the same answer for the same proof. The tests compare them on
indices in any order and on wrong proofs too.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `rs_merkle` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //rs_merkle:rs_merkle.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/rs_merkle-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

rs_merkle-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`rs_merkle`](https://github.com/antouhou/rs-merkle) by Anton Suprunchuk, which is under the MIT
license. He has no part in this library. SHA-256 comes from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle)
and Keccak from [tiny-keccak-rattle](https://github.com/jiayaoqijia/tiny-keccak-rattle), by the same author.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
