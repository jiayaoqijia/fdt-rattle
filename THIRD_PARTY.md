# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `fdt`

By Wesley Norris and the other contributors to <https://github.com/repnop/fdt>, under the
[Mozilla Public License 2.0](licenses/fdt/LICENSE).

| Files | Follow |
|:--|:--|
| `fdt/src/lib.rt` | `src/lib.rs` of version 0.1.5: the names of `Fdt`'s functions and of two errors |
| `fdt/src/node.rt` | `src/node.rs`: the names of the types and of their functions, and what they do where the specification leaves it open |
| `fdt/src/standard_nodes.rt` | `src/standard_nodes.rs`: the same |

The code itself is new. The messages of the two errors are the crate's. Whatever in these three files may still be the crate's stays available
under the Mozilla Public License 2.0 too.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. The test cases also use the three device
trees in its source. No copy of either is in this repository.

## The format

`fdt/specs` follows the [Devicetree Specification](https://github.com/devicetree-org/devicetree-specification), version
0.4, by devicetree.org and its contributors. It copies no text from there.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
