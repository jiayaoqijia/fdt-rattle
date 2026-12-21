<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">fdt-rattle</h1>

<p align="center">
  <strong>A reader for flattened device trees, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/repnop/fdt"><code>fdt</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested-641%2C782%20cases-blue" alt="tested: 641,782 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/repnop/fdt"><img src="https://img.shields.io/badge/port%20of-fdt-dea584?logo=rust&amp;logoColor=white" alt="port of: fdt" /></a>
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
> **It runs on x86-64 Linux only**, since Rattle builds for nothing else yet. The machines that boot with a device tree
> are mostly others, so this is a proved reader for tools and hypervisors on x86-64, and not one for a kernel on Arm or
> RISC-V.
> **Tested, but not proved:** the text of an error. **Missing:** `Fdt::from_ptr`, which takes a raw pointer, and the
> [printing of whole trees](#what-is-missing).

A boot loader tells an operating system which hardware there is. On many machines it does so with a
[flattened device tree](https://www.devicetree.org/specifications/), a block of bytes with all devices, their addresses
and their interrupts. The kernel reads it before nearly everything else, and goes where its offsets and lengths lead.
Here it is proved that a reader gives exactly the nodes and properties which the specification defines, for any bytes,
also for damaged and hostile ones, and that it never panics, reads out of bounds or runs forever.

```rust
use fdt::Fdt;

/// Where the first serial port is, and how much memory there is at the start of `/memory`
fn devices(data: &[u8]) -> Option<(usize, usize)> {
    let fdt = Fdt::new(data).ok()?;
    let uart = fdt.find_compatible(&["ns16550a"])?.reg()?.next()?;
    let memory = fdt.memory()?.regions().next()?;
    Some((uart.starting_address, memory.size?))
}
```

| Claim | Basis |
|:--|:--|
| `Fdt::new` accepts exactly the headers that the definition calls valid | **Proved**, for every input |
| The nodes, their order, depth, names and properties, and the memory reservations are those of the definition | **Proved**, for every input |
| So is what is found by path, `compatible` or `phandle`, and what `reg`, `interrupts` and the standard nodes give | **Proved**, for every input |
| Reading what the definition's own writer has written gives back the same tree | **Proved**, for every tree that fits in 4 GiB |
| It agrees with a second reader, in 641,782 cases, and with the Rust crate wherever that follows the specification | **Tested** |
| Walks and searches take 0.2 to 0.6 of the time of the Rust crate. `new` takes about as long | **Measured**, on one machine |

**Related work.** The author knows of no other reader for device trees in Rattle. In Rust there are also
[`fdt-parser`](https://crates.io/crates/fdt-parser), [`fdt-rs`](https://crates.io/crates/fdt-rs),
[`flat_device_tree`](https://crates.io/crates/flat_device_tree) and
[`dtoolkit`](https://crates.io/crates/dtoolkit), and [`vm-fdt`](https://crates.io/crates/vm-fdt), which writes them.
Linux has [libfdt](https://git.kernel.org/pub/scm/utils/dtc/dtc.git), in C.

## Features

- **Proved from the specification**, chapter 5 for the format and chapters 2 and 3 for what is in it.
- **Safe on hostile input**: wrong lengths and offsets, missing ends, deep nesting, aliases in a circle.
- **No tree too deep**, and no limit on how many nodes there are.
- **`is_well_formed`**, which says whether everything is in order up to the last token.
- **The names of the Rust crate**, so that a program can move from one to the other.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/fdt-rattle.git
cd fdt-rattle
bazel build //...
bazel run //example

# Write the test cases with a second reader and the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/fdt.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/fdt.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute more.

The part with `cargo` needs only Rust. It says how often the crate agrees with the second reader, and how often it
panics:

```bash
git clone https://github.com/jiayaoqijia/fdt-rattle.git fdt-cases
cd fdt-cases/tests/oracle
cargo run --release -- cases.txt
```

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "fdt_rattle")
local_path_override(module_name = "fdt_rattle", path = "../fdt-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@fdt_rattle//fdt",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in [`fdt/specs`](fdt/specs), which follows the
[Devicetree Specification](https://github.com/devicetree-org/devicetree-specification/releases/tag/v0.4), version 0.4,
and knows nothing of the code. [`Blocks.antt`](fdt/specs/Blocks.antt) has the header, the numbers and the tokens, and
[`Nodes.antt`](fdt/specs/Nodes.antt) has the nodes. This is how the specification's section 5.4 becomes a list of
nodes, each with those that it is in:

```
walk (suc fuel) tree within bytes =
    elim (token bytes) [
      None ↦ []
    | Some it ↦
        elim it.0 [
          nop ↦ walk fuel tree within it.1
        | begin_node name ↦
            let node : Node = record { tree = tree; name = name; body = it.1; parent = parent_of within } in
            record { within = within; node = node } ∷ walk fuel tree (within ++ [ node ]) (contents it.1)
        | end_node ↦ cond (leb (length within) 1) [] (walk fuel tree (without_last within) it.1)
        | prop _ _ ↦ []
        | end ↦ []
        ]
    ]
```

```mermaid
flowchart LR
    src["<b>fdt/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>fdt/specs</b><br/>which tree some bytes hold"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>fdt/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

Each contract is an equation: the result is what the definition gives for the same bytes.

| Function | Promise |
|:--|:--|
| `Fdt::new` | The tree of the definition, or the error that it names: too few bytes, a wrong magic number, a version that can't be read as 17, or a block outside the total size, inside the header or not aligned |
| `is_well_formed` | `true` exactly if the memory reservations have their end, and the structure block is one node with all others in it, whose properties all have a name, and then the end token and nothing more |
| `memory_reservations`, `strings` | The entries before the one of two zeros. The texts of the strings block |
| `all_nodes`, `all_nodes_with_depth` | All nodes, depth first, up to the end of the root or the first fault |
| `children`, `properties`, `property` | The nodes in a node, and not those in them. Its properties in order, and the first with a name |
| `find_all_nodes`, `find_node` | The nodes whose names, from the root down, fit the parts of the path. `find_node` gives the first, or else the first with the path of that alias |
| `find_compatible`, `find_phandle` | The first node whose `compatible` has one of these texts, or whose `phandle` is this number |
| `reg`, `raw_reg`, `interrupts`, `cell_sizes`, `interrupt_parent` | The regions and numbers of the property, for the numbers of cells that the parent, or the interrupt parent, states |
| `root`, `aliases`, `chosen`, `memory`, `cpus` and what they have | The same for the nodes of chapter 3 |

The specification leaves open what a reader makes of a damaged tree. Here each list ends at the first fault, and
`is_well_formed` says that there is none.

Nothing panics, and every call ends. [`fdt/specs/Laws.antt`](fdt/specs/Laws.antt) has two laws about the definition
itself, with a small [writer](fdt/specs/Writing.antt) that is part of the specification:

| Law | Says |
|:--|:--|
| `comes_back` | What was written is a tree without a fault, and what is read from it is what was written: the memory reservations, and all nodes in their order, each with its depth, its name and its properties |
| `nothing_lost` | If two trees are written as the same bytes, they have the same reservations and the same nodes |

They hold for all names and property names that are UTF-8 without a zero, and for trees whose bytes fit in the header's
32-bit sizes. The writer is there for the proof, and isn't code that you can call.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`fdt/src`](fdt/src), and the definition above. The proof
  checker also computes [a small tree](fdt/specs/Examples.antt) from it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, and a program can still end because it has no stack or heap left.
The walk through all nodes keeps those that it is in on the heap.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,215 | 992 | 2,687 |

About a fifth of the proofs is for the law that a written tree comes back. Much of the rest shows that a function which
goes through the bytes in a loop does the same as a definition by recursion, once for each of them. The search by path
took the most thought: it compares each node with one part of the path, and has to know which parts the nodes around it
agree with.

## Design

**The format.** The header says where three blocks are. The structure block is a list of tokens, each at a multiple of
four bytes. Names of properties are offsets into the strings block:

```mermaid
flowchart TB
    header["<b>header</b><br/>ten numbers"] --> reserved["<b>memory reservations</b><br/>addresses and sizes"]
    header --> structure["<b>structure block</b><br/>BEGIN_NODE, PROP, END_NODE, NOP, END"]
    header --> strings["<b>strings block</b><br/>names of properties"]
    structure -- "name offset" --> strings
    structure --> node["<b>node</b><br/>name, properties, then nodes in it"]
    classDef block fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class header,reserved,structure,strings block
    class node done
```

**Reading.** `Fdt::new` looks at the header only, and cuts the blocks out of the slice. Everything else is read when you
ask for it, and no part of the tree is copied. A node is its name and the bytes from there on. Each iterator goes from
token to token, and stops at the first that it can't read.

**Finding a path.** The search goes through the nodes once. It remembers how many parts of the path the nodes that it
is in agree with, so it compares each node with at most one part:

```mermaid
flowchart LR
    next["<b>next node</b><br/>at some depth"] --> back["parts that agree:<br/>no more than the depth"]
    back --> fits{"do all around agree,<br/>and does its name fit?"}
    fits -- "no" --> next
    fits -- "yes" --> last{"last part?"}
    last -- "no: one more agrees" --> next
    last -- "yes" --> found["found"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class next,back step
    class found done
```

A part without an address, such as `uart`, fits a node with any address, such as `uart@10000000`.

## API

| Type | Available |
|:--|:--|
| `Fdt` | `new`, `is_well_formed`, `total_size`, `memory_reservations`, `strings`, `all_nodes`, `all_nodes_with_depth`, `find_node`, `find_all_nodes`, `find_compatible`, `find_phandle`, `root`, `aliases`, `chosen`, `memory`, `cpus` |
| `FdtError` | `BufferTooSmall`, `BadMagic`, `BadVersion`, `BadBlocks` |
| `node::FdtNode` | `name`, `properties`, `property`, `children`, `reg`, `raw_reg`, `compatible`, `cell_sizes`, `interrupts`, `interrupt_cells`, `interrupt_parent` |
| `node::NodeProperty` | `name`, `value`, `as_usize`, `as_str` |
| `standard_nodes` | `Root`, `Aliases`, `Chosen`, `Memory`, `Cpu`, `Compatible` with the methods of the Rust crate |

`is_well_formed`, `all_nodes_with_depth`, `BadVersion` and `BadBlocks` are new.

### What is missing

- `Fdt::from_ptr` and `BadPtr`. Give `Fdt::new` a slice.
- `Debug` for `Fdt`, which prints the whole tree, and the feature `pretty-printing`.
- `ranges` isn't translated. Version 0.1.5 of the Rust crate doesn't have that either.

### What differs

Version 0.1.5 of the Rust crate is meant for trees that a firmware wrote correctly. This port also has answers for the
others, so it differs where the crate panics or stops:

| | The Rust crate 0.1.5 | This port |
|:--|:--|:--|
| The header | Only the size and the magic number are checked. An offset outside the bytes panics later | Also the version, and that the blocks are inside and aligned |
| A NOP token after a property or between nodes | The list ends there, and some functions panic | Skipped, as the specification says |
| More than 64 nodes in each other | Panics | No limit |
| An alias whose path is itself | Never ends, until the stack is full | An alias is followed once |
| `/chosen`, `/memory`, `model`, `clock-frequency` and others that are missing | Panics | `None`, so these functions return an `Option`. `cpus` and `regions` give an empty list |
| `raw_reg` where an address and a size have no cells | Never ends | An empty list |
| `find_all_nodes` | Looks in the first fitting parent only, and an address in the last part finds nothing | All nodes with the path |
| `stdout-path` with options, as in `serial0:115200n8` | Finds nothing | The part before the colon is the path |
| `initial_mapped_area` | Looks for a name with underscores | `initial-mapped-area`, as in the specification |
| A property that a node has twice | The last one, for `compatible` and the numbers of cells | The first one, always |
| Two roots | Lists both | Ends with the first |

It also differs in types: an address is a `usize` and not a pointer, and a node's name is `name()` and not a field.

These are as in the Rust crate, and you may not expect them:

- `all_nodes`, `find_compatible` and `find_phandle` call the root `/`. Elsewhere its name is empty, as in the bytes.
- `interrupts` looks at `interrupt-parent` in the node itself and then at the parent, but no further up, and it reads
  only numbers of one or two cells. A usual GIC on Arm has three, so there the result is an empty list.
- `reg` is `None` if an address or a size has more than two cells. `raw_reg` gives the bytes.

## Use it with an AI model

[`skills/fdt-rattle`](skills/fdt-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/fdt-rattle
/plugin install fdt-rattle@fdt-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/fdt-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> List the memory that a guest's device tree offers, and prove that no part of it is reserved.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`fdt/src`](fdt/src) | The code, with its contracts |
| [`fdt/specs`](fdt/specs) | The definition of the format, a writer, and laws about both |
| [`fdt/proofs`](fdt/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases, with the answers of a second reader and of the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The Rust crate can't answer for damaged trees, so [`tests/oracle/reference`](tests/oracle/reference/src/lib.rs) has a
second reader in plain Rust, written from the specification and not from the code here. The proved program gives its
answer in all 641,782 cases. They ask 9,563 trees for all of the above:

| Trees | Number | The crate agrees | Another answer | It panics |
|:--|--:|--:|--:|--:|
| Without a fault, like those of real machines or of any shape, up to 60 deep | 606 | 103,154 | 6,016 | 2,368 |
| The three that come with the crate | 3 | 1,784 | 153 | 3 |
| 65 to 201 nodes in each other | 3 | 562 | 30 | 119 |
| With NOP tokens in many places | 400 | 24,874 | 24,284 | 13,433 |
| One tree cut short at each byte, with and without a header that agrees | 2,551 | 26,392 | 2,161 | 26,987 |
| One byte changed | 4,000 | 215,702 | 9,218 | 69,091 |
| Random tokens after a good header | 2,000 | 64,218 | 431 | 36,552 |

The crate has no such function in the other 14,250 cases. In trees without a fault, its answers differ only for
`find_all_nodes`, `initial_mapped_area`, `stdout` and `stdin`, for the reasons [above](#what-differs). The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-eight planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time.

In the header:

- the magic number isn't looked at
- a buffer that is one byte shorter than the total size is taken
- version 16 is taken
- a newer tree that says it can't be read as version 17 is taken
- a block may start within the header
- a block that isn't aligned is taken
- the strings block gets the size of the structure block

In the tokens:

- the end token is read as a NOP
- the padding after a name is a word too short
- the padding after a value isn't skipped
- the length of a value isn't checked
- a value that is one byte longer than the block is cut instead of refused
- the zero after a name is part of the name

In nodes and properties:

- a NOP ends a node's properties, as in the Rust crate
- the offset of a name is halved
- a property's name is given as its value
- the depth is one too large
- the parent of every node is the root
- the nodes in a child are listed as children too
- going past a node stops at the end of a node in it

In paths:

- a part with an address fits any name
- a part without an address has to be the whole name
- a node is found in the wrong parent
- a node is found before the end of the path
- a slash at the end isn't left out for `/`
- an alias is tried before the path
- an alias is resolved again and again, as in the Rust crate

In the typed functions:

- `find_phandle` takes a larger number
- `find_compatible` looks at the first text only
- `reg` takes the cell sizes of the node itself
- a missing `#size-cells` counts as 2
- `raw_reg` never ends if there are no cells, as in the Rust crate
- `interrupts` takes `#interrupt-cells` of the node itself
- `model` gives `compatible`

In the rest:

- the memory reservations end at a size of 0, whatever the address
- address and size of a reservation are swapped
- `is_well_formed` takes bytes after the end token, or doesn't look at the names of properties

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it. Five more were refused only because a step had another name.
They aren't counted.

The build accepts these two, because no contract speaks of them: another text for an error, which the test finds, and
another `CellSizes::default()`, which the example finds.

</details>

## Benchmarks

One call of `Fdt::new` and of the function, and the lower the better. `Rust` is `fdt` 0.1.5, compiled by rustc 1.97 with
LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too. Each device is a node
with four properties, and what is searched for is in the last one.

| Call | Devices | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|--:|
| `new` alone | 10 | 11.1 ns | **10.3 ns** | 11 ns |
|  | 1,000 | 10.8 ns | **10.5 ns** | 11.2 ns |
| `all_nodes` | 10 | **523 ns** | 1.56 µs | 1.49 µs |
|  | 1,000 | **38.2 µs** | 135 µs | 126 µs |
| `all_nodes`, and `properties` of each | 10 | **1.47 µs** | 2.84 µs | 2.6 µs |
|  | 1,000 | **122 µs** | 242 µs | 224 µs |
| `all_nodes`, and `reg` of each | 10 | **1.88 µs** | 3.17 µs | 2.94 µs |
|  | 1,000 | **158 µs** | 266 µs | 251 µs |
| `find_node` | 10 | **643 ns** | 2.13 µs | 2.09 µs |
|  | 1,000 | **44.6 µs** | 197 µs | 196 µs |
| `find_compatible` | 10 | **1.24 µs** | 3.23 µs | 3.07 µs |
|  | 1,000 | **105 µs** | 284 µs | 270 µs |
| `find_phandle` | 10 | **1.29 µs** | 2.5 µs | 2.36 µs |
|  | 1,000 | **106 µs** | 208 µs | 202 µs |
| `is_well_formed` | 10 | 1.15 µs | none | none |
|  | 1,000 | 96.4 µs | none | none |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that others were using at the time, so
small differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I read a device tree from a stranger, such as a guest?

The proofs cover it: no input makes the reader panic, run forever, or read outside the slice. The answers are those of
the definition, and a tree can still lie. Look at `is_well_formed` first, and check that the addresses are ones that
you want to use. The next answer still holds.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it in a kernel, or from Rust or C?

No. Rattle looks like Rust, but it's a language of its own. It makes programs for x86-64 Linux, and there is no C
interface. Use the Rust crate or libfdt there. What can move is the [definition](fdt/specs) and the
[test cases](tests/oracle), which any other reader can be compared with.

### Does it allocate?

`all_nodes` and the searches keep the nodes that they are in on the heap, so at most as many as the tree is deep.
`new`, `properties`, `children` and `property` don't allocate.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //fdt:fdt.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/fdt-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

fdt-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`fdt`](https://github.com/repnop/fdt), by Wesley Norris and its other contributors, which is
under the [Mozilla Public License 2.0](licenses/fdt/LICENSE). They have no part in this port. The format is that of the
[Devicetree Specification](https://www.devicetree.org/), by devicetree.org. [THIRD_PARTY.md](THIRD_PARTY.md) says what
comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
