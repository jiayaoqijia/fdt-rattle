---
name: fdt-rattle
description: "Use fdt-rattle, a proved reader for flattened device trees in Rattle. Use when Rattle code (.rt files) reads a device tree or DTB file, when porting Rust code that uses the `fdt` crate, or when a proof has to say which nodes, properties, addresses or memory reservations a device tree has."
license: GPL-3.0-only
---

# fdt-rattle

A reader for flattened device trees. The contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `fdt-rattle`. If there is none, clone `https://github.com/jiayaoqijia/fdt-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "fdt_rattle")
   local_path_override(module_name = "fdt_rattle", path = "../fdt-rattle")
   ```

3. Add `"@fdt_rattle//fdt"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use fdt::Fdt;

let fdt = Fdt::new(data).unwrap();                       // looks at the header only
let whole = fdt.is_well_formed();                        // looks at everything
for (depth, node) in fdt.all_nodes_with_depth() { .. }
let uart = fdt.find_node("/soc/uart@10000000");          // or "/soc/uart", or an alias such as "serial0"
let uart = fdt.find_compatible(&["ns16550a"]);
if let Some(regions) = uart.unwrap().reg() {
    for region in regions { .. }                         // region.starting_address, region.size
}
let model = fdt.root().and_then(|root| root.model());    // Option<&str>
```

- **Check a tree from strangers** with `is_well_formed`. Without that, every list just ends at the first fault.
- **A name is `node.name()`**, not a field. The root is `/` in `all_nodes`, `find_compatible` and `find_phandle`, and
  empty elsewhere.
- **Nothing panics.** Where the Rust crate does because something is missing, there is an `Option`: `root()`,
  `chosen()`, `memory()`, `model()`, `compatible().first()`, `ids()`, `clock_frequency()`.
- **An address is a `usize`**, not a pointer.
- **`interrupts` reads numbers of one or two cells only**, and looks for `interrupt-parent` only in the node itself. For
  a GIC with three cells, read `property("interrupts")` yourself.
- **`ranges` isn't applied.** An address in `reg` is one of the bus that the node is on.
- There is no `from_ptr`. Make a slice first.

## Prove with it

`Rattle.fdt.specs` has the definitions. A contract sees an `Fdt` as a `Tree`, a node as a `Node`, and an iterator as the
list of what is left:

| Word | Meaning |
|:--|:--|
| `tree bytes` | `Ok` of the `Tree`, with `total`, `reserved`, `structure` and `strings`, or the error |
| `is_whole tree` | Everything is in order, as a `Bool` |
| `reservations tree.reserved` | The memory reservations, as pairs of address and size |
| `places tree` | All nodes in order, each a `Place` with its `node` and those that it is `within` |
| `all_nodes tree`, `all_with_depth tree` | The same as the functions give them, with `/` for the root |
| `children node`, `properties node` | The nodes in a node. Its properties, each with `name` and `value` |
| `property node name` | The first property with this name, as an `Option` |
| `nodes_at tree path`, `find_node tree path` | What is found by path, and also by alias |
| `reg node` | `Some` of a list of pairs: the address, and an `Option` with the size |

| After | The fact is |
|:--|:--|
| `Fdt::new(data)` | `known.new.ensures.value : result ≡ tree data.now` |
| `fdt.all_nodes()` | `known.all_nodes.ensures.value : result ≡ all_nodes fdt.now`, and `.few : length result < 2 ^ 63` |
| `node.property(name)` | `known.property.ensures.value : result ≡ property node name.now` |
| `node.reg()` | `known.reg.ensures.value : result ≡ reg node` |

- A loop `for it in fdt.memory_reservations()` has `now.it-iterator`, the list of what is left. An invariant such as
  `f now.it-iterator ≡ f (reservations now.fdt.now.reserved)` is enough for a function `f` by recursion, as in
  [`example/proofs/Invariants.antt`](../../example/proofs/Invariants.antt).
- That such a loop ends follows from the clause `few`, which every function has that gives a list. The tactic uses it.
- `token`, `text_at` and `string_at` are `unfoldable`. A proof that has to look inside needs the line `unfolding token`
  under its signature, and most don't.

`Rattle.fdt.specs.Laws` has `comes_back`: what the writer in `Rattle.fdt.specs.Writing` gives for a tree is read back as
that tree. `Rattle.fdt.specs.Laws.Tokens` has a lemma for each definition by recursion that takes one step of it, such as
`nodes-step` and `properties-step`.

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
