# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`Fdt::new` accepts exactly the headers that the definition calls valid**, and gives the error that it names for the
others. The definition is `tree` in [`fdt/specs/Blocks.antt`](fdt/specs/Blocks.antt).

**Every other function gives what the definition gives for the same bytes**: the memory reservations, the texts of the
strings block, the nodes in their order with their depth, the nodes in a node, the properties with their names and
values, what is found by path, `compatible` or `phandle`, and what `reg`, `interrupts` and the nodes of chapter 3 say.
The definitions are in [`fdt/specs/Nodes.antt`](fdt/specs/Nodes.antt) and
[`fdt/specs/Values.antt`](fdt/specs/Values.antt).

**A tree that was written is read back.** For every tree that fits in the header's 32-bit sizes, the bytes which the
[writer](fdt/specs/Writing.antt) of the specification gives are a tree without a fault, with the same reservations,
nodes, names and properties. This is a law about the definition. Since the functions compute the definition, it holds
for them too.

**They never panic, and always end**, for any bytes.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Is an error's text right? | The [tests](README.md#tests) compare it. `Display` for `FdtError` has no contract |
| Does the reader agree with other readers of damaged trees? | The specification doesn't say what they should give. The [tests](README.md#tests) compare with a second reader, and with the Rust crate |
| Are the addresses in the tree right? | Nothing can say. A tree without a fault can still name memory that isn't there |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that. `all_nodes` and the searches need heap for as many nodes as the tree is deep |

## Where the definition decides something

The specification describes good trees, so these are decisions of this library. The tests and contracts follow them:

- A list ends at the first token that can't be read, and at a name that isn't UTF-8 or has no zero after it.
  `is_well_formed` is `false` then.
- `Fdt::new` wants all three blocks after the 40 bytes of the header. It doesn't look for blocks that overlap, or for
  another order than the usual one.
- It doesn't look at `boot_cpuid_phys`, and `is_well_formed` doesn't look at which characters a name has, whether names
  repeat, or whether padding is zero.
- If a node has a property twice, the first counts.
- A path's part without an `@` fits a node with any address, as in the Rust crate. A path is tried before an alias of
  the same name.
- `interrupts` follows the Rust crate, and doesn't look for an `interrupt-parent` further up than the node itself. The
  specification does.

## What the proofs rest on

- **The definition of the format.** [`fdt/specs/Blocks.antt`](fdt/specs/Blocks.antt) and
  [`fdt/specs/Nodes.antt`](fdt/specs/Nodes.antt) are about 500 lines with their comments, and the first to read.
  [`fdt/specs/Examples.antt`](fdt/specs/Examples.antt) has a small tree that the proof checker reads and writes.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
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
