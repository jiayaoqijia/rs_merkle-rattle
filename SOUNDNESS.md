# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives what a definition gives**, where [`rs_merkle/specs/Tree.antt`](rs_merkle/specs/Tree.antt)
defines the tree, the hashes of a proof and how a root is worked out of a proof:

- `MerkleTree::from_leaves` keeps the layers `layers d leaves`, where `d` is the hash function. `root` is the node of
  the last layer, or `None` without leaves. `proof` gives the hashes `helpers` picks for the indices.
- `insert`, `append` and `abort_uncommitted` change only the leaves that wait for a commit. `commit` builds the layers of
  all the leaves and adds their count to the history. `rollback` builds the layers of the count of the commit before, and
  drops one entry. `uncommitted_root` is the root that a commit would give.
- `MerkleProof::root` gives `Ok` with the root `proof_root` gives, and an error where it gives none. `verify` is true
  only if that root is the one given.
- `to_bytes` puts the hashes one after the other. `from_bytes` gives them back, or an error for a length that isn't a
  multiple of 32.
- `Sha256::hash` is SHA-256 of FIPS 180-4, and `Keccak256::hash` Keccak-256, by the proofs of the copied packages.
- The functions of `utils::indices` and `utils::collections` give what their definitions give.

The contracts on `Hasher` are generic: a hash function of your own needs a contract that names its definition, and the
promises hold for it.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does a proof that `proof` makes for several leaves pass `verify`? | Tested, for every tree and set of leaves in 16,012 cases. For one leaf it is proved: `verify-proof-one` |
| Can a proof for a leaf that isn't in the tree be forged? | For one leaf, only with two inputs that have the same hash, given the tree's true count of leaves: `inclusion-one`. For several leaves in one proof there is no theorem. That no such pair can be found rests on the hash function |
| Which error does a refused proof get? | Tested to be the one of the Rust crate. The contracts say only where there is one |
| Are a commit and a rollback the same as the crate's merge of a partial tree? | Tested. Here both build the layers again from the leaves |
| How long does it take, and how much memory? | Nothing is claimed. The check of a proof of `k` leaves sorts with insertion, in time `k²` |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 16,012 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** `proof_root` follows the crate's algorithm step by step. If it had a step wrong, the code would
  follow it, and the proofs would hold. Against that, the vector test compares the code with the Rust crate.
- **The tree, as the crate has it.** Leaves and inner nodes are hashed in the same way, and a node without a sibling goes
  up unchanged. A caller who wants them apart hashes leaves with a prefix first.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
