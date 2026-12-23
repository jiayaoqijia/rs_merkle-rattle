---
name: rs_merkle-rattle
description: "Use rs_merkle-rattle, Merkle trees with proofs and multiproofs (the crate rs_merkle 1.5.0) for Rattle. Use when Rattle code (.rt files) builds a Merkle tree, makes or checks an inclusion proof of one leaf or many, keeps commits of a tree and rolls them back, when porting Rust code that uses the `rs_merkle` crate, or when a proof has to say what a tree's root is or what `verify` accepted."
license: GPL-3.0-only
---

# rs_merkle-rattle

Merkle trees with the interface of the Rust crate `rs_merkle` 1.5.0, with SHA-256 and Keccak-256. Its contracts are
proved: each tree, root and proof is the one that a definition gives, and `verify` is true only for the root that the
definition works out of the proof.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `rs_merkle-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/rs_merkle-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "rs_merkle_rattle")
   local_path_override(module_name = "rs_merkle_rattle", path = "../rs_merkle-rattle")
   ```

3. Add `"@rs_merkle_rattle//rs_merkle"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.
   For SHA-256 words in a proof, add `"@rs_merkle_rattle//sha256"` too.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use rs_merkle::algorithms::Sha256;
use rs_merkle::{Hash, Hasher, MerkleProof, MerkleTree};

let leaves: Vec<Hash> = vec![Sha256::hash(b"a"), Sha256::hash(b"b"), Sha256::hash(b"c")];
let tree: MerkleTree<Sha256> = MerkleTree::from_leaves(&leaves);
let root: Option<Hash> = tree.root();                      // None without leaves
let proof: MerkleProof<Sha256> = tree.proof(&indices);     // indices: &Vec<usize>, sorted, without repeats
let fine: bool = proof.verify(root_hash, &indices, &proven_leaves, leaves.len());
let bytes: Vec<u8> = proof.to_bytes();                     // and MerkleProof::<Sha256>::from_bytes(&bytes)
```

- `Hash` is `[u8; 32]`. `insert` and `append` return nothing; call `commit` to add the leaves, `rollback` to undo one.
- The leaves are hashes already: hash your data first. Leaves and inner nodes are hashed the same way, so prefix the
  data of leaves if they have to be told apart.
- Give `verify` the indices in the same order as the leaves. The crate sorts them, and so does this library.
- Sha384, `MerkleProofSerializer`, `PartialTree`, `uneven_layers` and `no_std` are missing.

## Prove with it

`Rattle.rs_merkle.specs` has the words, each taking the hash function `d : List ℕ → List ℕ` first:

| Word | Meaning |
|:--|:--|
| `layers d leaves` | The layers of the tree, from the leaves to the root |
| `top ls` | The root: the node of the last layer, or `None` |
| `helpers ls indices` | The hashes of a proof of these leaves |
| `proof_root d hashes indices leaves count` | The root worked out of a proof, as the crate does it, or `None` |

`Rattle.rs_merkle.specs.Law` has two theorems for a proof of one leaf: `inclusion-one` (an accepted proof means that the
leaf is in the tree, or it gives a `Collision d`) and `verify-proof-one` (the proof that `helpers` picks is accepted).

`Rattle.sha256.specs.sha256` and `Rattle.tiny_keccak.specs.keccak256` are the hash functions.

| After | The fact is |
|:--|:--|
| `MerkleTree::<Sha256>::from_leaves(&leaves).root()` gives `r` | `r ≡ top (layers sha256 leaves.now)` |
| `proof.verify(root, &indices, &leaves, count)` is true | `proof_root sha256 proof.now.proof_hashes indices.now leaves.now count ≡ Some root` |
| `proof.root(&indices, &leaves, count)` gives `Ok r` | `proof_root … ≡ Some r` |

These contracts are proved in the example, by the tactic in
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt):

```rattle
ghost { from Rattle.sha256.specs use sha256 };
ghost { from Rattle.rs_merkle.specs use layers, proof_root, top };

#[total]
fn root_of(leaves: &Vec<Hash>) -> Option<Hash>
    ensures { result ≡ top (layers sha256 leaves.now) }
{
    let tree: MerkleTree<Sha256> = MerkleTree::from_leaves(leaves);
    tree.root()
}
```

A hash function of your own implements `Hasher` with `ghost digest = { your_definition };` and a `hash` whose result is
`your_definition data.now`. That an honest proof passes `verify` is tested and not proved, so a proof can't use it.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
