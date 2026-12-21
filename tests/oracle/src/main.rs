// Copyright 2026 The fdt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test: trees, and questions about them with the right answers.
//!
//! A line `T` and hexadecimal digits is a tree. Every other line is a question about the last one, in four parts with
//! tabs between them: what is asked, its argument, how the crate `fdt` 0.1.5 answered, and the answer. The answers are
//! those of `reference`, a plain reader that was written from the specification. The third part is 0 if the crate gave
//! the same, 1 if it gave something else, 2 if it panicked, and 3 if it has no such function.
//!
//! On trees that are in order and have no NOP tokens, the crate may differ in only a few functions, which `MAY_DIFFER`
//! lists. This program fails if it differs in any other.

#[path = "../../vector_test/src/answer.rs"]
mod answer;
mod crates;
mod writer;

use std::collections::BTreeMap;
use std::io::Write;
use writer::{write, Random, Style, Tree};

const MAY_DIFFER: [&str; 4] = ["find_all_nodes", "mapped_area", "stdout", "stdin"];

const NODE_QUESTIONS: [&str; 10] = [
    "properties", "children", "reg", "raw_reg", "compatible", "compatible_first", "cell_sizes", "interrupt_parent",
    "interrupt_cells", "interrupts",
];

const TREE_QUESTIONS: [&str; 14] = [
    "new", "is_well_formed", "reservations", "strings", "all_nodes", "depths", "root", "aliases", "bootargs",
    "stdout", "stdin", "memory", "mapped_area", "cpus",
];

struct Oracle<W: Write> {
    out: W,
    /// For each group of trees: how many, and for each question how the crate answered
    counts: BTreeMap<&'static str, (usize, BTreeMap<String, [usize; 4]>)>,
}

impl<W: Write> Oracle<W> {
    fn ask(&mut self, group: &'static str, data: &[u8], kind: &str, arg: &str) {
        if !arg.bytes().all(|b| b.is_ascii_graphic()) {
            return;
        }
        let right = answer::answer(data, kind, arg);
        let flag = match crates::answer(data, kind, arg) {
            crates::Answer::Text(text) if text == right => 0,
            crates::Answer::Text(text) => {
                if group == "in order" && !MAY_DIFFER.contains(&kind) {
                    panic!("the crate differs in {kind} {arg}: {text} and not {right}");
                }
                1
            }
            crates::Answer::Panicked => 2,
            crates::Answer::NoSuchFunction => 3,
        };
        self.counts.get_mut(group).unwrap().1.entry(kind.to_string()).or_default()[flag] += 1;
        writeln!(self.out, "{kind}\t{arg}\t{flag}\t{right}").unwrap();
    }

    fn tree(&mut self, group: &'static str, data: &[u8], random: &mut Random, nodes: usize) {
        self.counts.entry(group).or_default().0 += 1;
        let digits: String = data.iter().map(|b| format!("{b:02x}")).collect();
        writeln!(self.out, "T{digits}").unwrap();
        self.ask(group, data, "new", "");
        let Ok(fdt) = fdt::Fdt::new(data) else {
            return;
        };
        for kind in &TREE_QUESTIONS[1..] {
            self.ask(group, data, kind, "");
        }
        let mut path: Vec<&str> = Vec::new();
        for (i, (depth, node)) in fdt.all_nodes_with_depth().enumerate() {
            path.truncate(depth);
            path.push(if depth == 0 { "" } else { node.name });
            if i >= nodes && !random.once_in(20) {
                continue;
            }
            for kind in NODE_QUESTIONS {
                self.ask(group, data, kind, &i.to_string());
            }
            let whole = if depth == 0 { "/".to_string() } else { path.join("/") };
            let short: Vec<&str> = path.iter().map(|part| part.split('@').next().unwrap()).collect();
            let short = if depth == 0 { "/".to_string() } else { short.join("/") };
            let half = format!("{}/{}", path[..depth].join("/"), node.name.split('@').next().unwrap());
            for path in [whole.clone(), short.clone(), half, format!("{short}/")] {
                self.ask(group, data, "find_node", &path);
                self.ask(group, data, "find_all_nodes", &path);
            }
            self.ask(group, data, "find_node", &format!("{whole}/none"));
            if let Some(it) = node.compatible().and_then(|it| it.all().last()) {
                self.ask(group, data, "find_compatible", it);
            }
        }
        for path in ["", "//", "soc", "/soc//uart", "/soc/uart@", "/@", "/none", "serial0", "0", "x"] {
            self.ask(group, data, "find_node", path);
            self.ask(group, data, "find_all_nodes", path);
            self.ask(group, data, "resolve", path);
        }
        for phandle in ["", "x", "xx", "xxx", "xxxx"] {
            self.ask(group, data, "find_phandle", phandle);
        }
    }

    fn report(&self) {
        println!("group, trees, question: the crate gave the same, another answer, panicked, has no such function");
        for (group, (trees, kinds)) in &self.counts {
            let mut all = [0; 4];
            for (kind, counts) in kinds {
                println!("  {group}, {kind}: {counts:?}");
                (0..4).for_each(|i| all[i] += counts[i]);
            }
            println!("{group}: {trees} trees, {all:?}");
        }
    }
}

/// A tree like those of real machines.
fn machine(random: &mut Random) -> Tree {
    let address = random.pick(&[1, 2, 2, 2, 3]);
    let size = random.pick(&[0, 1, 1, 2, 2]);
    let numbers = |random: &mut Random, n: usize| (0..n).map(|_| random.next() as u32).collect::<Vec<_>>();
    let region = address + size;
    let mut cpus = Tree::named("cpus").cells("#address-cells", &[random.pick(&[1, 1, 2])]).cells("#size-cells", &[0]);
    if random.once_in(2) {
        cpus = cpus.cells("timebase-frequency", &[10_000_000]);
    }
    for i in 0..1 + random.below(3) as u32 {
        let mut cpu = Tree::named(&format!("cpu@{i:x}"))
            .text("device_type", "cpu")
            .cells("reg", &[0, i][random.below(2)..])
            .cells("clock-frequency", &[1, 1_000_000][random.below(2)..])
            .text("compatible", "riscv")
            .child(
                Tree::named("interrupt-controller")
                    .cells("#interrupt-cells", &[1])
                    .with("interrupt-controller", b"")
                    .cells("phandle", &[i + 1]),
            );
        if !random.once_in(3) {
            cpu = cpu.cells("timebase-frequency", &[0, 32768][random.below(2)..]);
        }
        cpus.children.push(cpu);
    }
    cpus.children.push(Tree::named("cpu-map"));
    let mut soc = Tree::named("soc")
        .cells("#address-cells", &[random.pick(&[1, 2, 2])])
        .cells("#size-cells", &[random.pick(&[0, 1, 2])])
        .with("compatible", b"vendor,soc\0simple-bus\0")
        .with("ranges", b"");
    if random.once_in(2) {
        soc = soc.cells("#interrupt-cells", &[random.pick(&[1, 2])]);
    }
    for i in 0..random.below(6) {
        let name = random.pick(&["uart", "virtio_mmio", "plic", "flash", "rtc"]);
        let name = if random.once_in(6) { name.to_string() } else { format!("{name}@{:x}", 0x1000 * i) };
        let count = random.below(9);
        let mut device = Tree::named(&name)
            .cells("reg", &numbers(random, count))
            .with("compatible", random.pick(&[&b"ns16550a\0"[..], b"vendor,x\0x\0", b"x", b"virtio,mmio\0\0", b""]));
        let count = random.below(5);
        if !random.once_in(3) {
            device = device.cells("interrupts", &numbers(random, count));
        }
        if random.once_in(2) {
            device = device.cells("interrupt-parent", &[random.below(5) as u32]);
        }
        if random.once_in(3) {
            device = device.cells("phandle", &[random.below(5) as u32]);
        }
        soc.children.push(device);
    }
    let console = random.pick(&["/soc/uart@0", "/soc/uart", "serial0", "serial0:115200n8", "/none", ""]);
    let mut chosen = Tree::named("chosen").text("bootargs", random.pick(&["console=ttyS0 quiet", ""]));
    chosen = chosen.text("stdout-path", console);
    if random.once_in(2) {
        chosen = chosen.text("stdin-path", random.pick(&["serial0", "/soc/uart@1000", "/none"]));
    }
    let mut memory = Tree::named(random.pick(&["memory@80000000", "memory"])).text("device_type", "memory");
    let count = region as usize * (1 + random.below(3));
    memory = memory.cells("reg", &numbers(random, count));
    if random.once_in(3) {
        memory = memory.cells("initial-mapped-area", &[0, 1, 2, 3, 4]);
    }
    let mut root = Tree::named("")
        .cells("#address-cells", &[address])
        .cells("#size-cells", &[size])
        .with("compatible", b"riscv-virtio\0")
        .text("model", random.pick(&["riscv-virtio,qemu", "m"]))
        .child(chosen);
    if !random.once_in(4) {
        let aliases = Tree::named("aliases").text("serial0", random.pick(&["/soc/uart@0", "/soc/uart", "/none"]));
        root.children.push(aliases.text("0", "/cpus/cpu@0").with("bad", &[255, 0]));
    }
    root.child(memory).child(cpus).child(soc)
}

/// A tree of any shape, with short names that come again and again.
fn shape(random: &mut Random, depth: usize, room: &mut usize) -> Tree {
    let names = ["a", "b", "a@1", "a@2", "b@1", "node", "longer-name@12345678", "é"];
    let mut tree = Tree::named(random.pick(&names));
    let mut properties = ["x", "reg", "phandle", "#size-cells", "compatible", "a-long,name", "y"].to_vec();
    for _ in 0..random.below(5) {
        let name = properties.remove(random.below(properties.len()));
        let mut value: Vec<u8> = (0..random.below(14)).map(|_| random.next() as u8 % 5).collect();
        if name == "phandle" || name == "#size-cells" {
            value = (random.below(4) as u32).to_be_bytes().to_vec();
        }
        if name == "compatible" && !value.ends_with(&[0]) {
            value.push(0);
        }
        tree = tree.with(name, &value);
    }
    if depth > 0 {
        for _ in 0..random.below(5) {
            if *room == 0 {
                break;
            }
            *room -= 1;
            let child = shape(random, depth - 1, room);
            tree.children.push(child);
        }
    }
    tree
}

fn any_tree(random: &mut Random) -> Tree {
    if random.once_in(2) {
        return machine(random);
    }
    let mut room = 30;
    let mut tree = shape(random, 6, &mut room);
    tree.name = String::new();
    tree
}

fn style(random: &mut Random, nops: usize) -> Style {
    Style {
        nops,
        shared: random.once_in(2),
        strings_first: random.once_in(4),
        gap: random.below(3) * random.below(2),
        after: random.below(9) * random.below(2),
        reservations: (0..random.below(4) * random.below(2)).map(|_| (random.next() >> 20, random.next() % 9)).collect(),
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let out = std::io::BufWriter::new(std::fs::File::create(&path).expect("the file can't be made"));
    let mut oracle = Oracle { out, counts: BTreeMap::new() };
    let mut random = Random { state: 20261221 };
    // The crate says a lot when it panics.
    std::panic::set_hook(Box::new(|_| {}));

    for _ in 0..600 {
        let (tree, style) = (any_tree(&mut random), style(&mut random, 0));
        let data = write(&tree, &style, &mut random);
        oracle.tree("in order", &data, &mut random, 8);
    }
    // Nodes in nodes, up to 60 deep
    for depth in [1, 2, 3, 10, 30, 59] {
        let mut tree = Tree::named("last@1").text("compatible", "last").cells("phandle", &[2]);
        for i in 0..depth {
            tree = Tree::named(if i == depth - 1 { "" } else { "a" }).text("compatible", "a").child(tree);
        }
        let data = write(&tree, &Style::default(), &mut random);
        oracle.tree("in order", &data, &mut random, 4);
    }
    // The crate's own trees, which come with its source
    for name in ["test", "issue-3", "sifive"] {
        let home = std::env::var("CARGO_HOME").unwrap_or(std::env::var("HOME").unwrap() + "/.cargo");
        let sources = std::fs::read_dir(home + "/registry/src").expect("cargo has no sources");
        let file = sources.flatten().map(|it| it.path().join(format!("fdt-0.1.5/dtb/{name}.dtb"))).find(|it| it.exists());
        let data = std::fs::read(file.expect("the crate's trees aren't where cargo puts them")).unwrap();
        oracle.tree("of the crate", &data, &mut random, 100);
    }
    // Deeper than the crate can go
    for depth in [64, 65, 200] {
        let mut tree = Tree::named("last");
        for i in 0..depth {
            tree = Tree::named(if i == depth - 1 { "" } else { "a" }).child(tree);
        }
        let data = write(&tree, &Style::default(), &mut random);
        oracle.tree("deep", &data, &mut random, 4);
    }
    for _ in 0..400 {
        let nops = 1 + random.below(8) + 1;
        let (tree, style) = (any_tree(&mut random), style(&mut random, nops));
        let data = write(&tree, &style, &mut random);
        oracle.tree("with NOPs", &data, &mut random, 6);
    }
    // Every truncation of one tree, as it is, and with a header that agrees with it
    let whole = write(&machine(&mut Random { state: 7 }), &Style::default(), &mut random);
    let size = u32::from_be_bytes(whole[36..40].try_into().unwrap()) as usize;
    for len in 0..whole.len() {
        oracle.tree("cut short", &whole[..len], &mut random, 0);
        if len < size {
            let mut data = whole.clone();
            data[36..40].copy_from_slice(&(len as u32).to_be_bytes());
            oracle.tree("cut short", &data, &mut random, 0);
        }
    }
    // One byte changed
    for _ in 0..4000 {
        let (tree, style) = (any_tree(&mut random), style(&mut random, 0));
        let mut data = write(&tree, &style, &mut random);
        let at = if random.once_in(4) { random.below(40) } else { random.below(data.len()) };
        data[at] = if random.once_in(2) { random.next() as u8 } else { data[at] ^ (1 << random.below(8)) };
        oracle.tree("one byte changed", &data, &mut random, 2);
    }
    // Random tokens in a valid header
    for _ in 0..2000 {
        let mut data = write(&Tree::named(""), &Style { gap: 1, ..Style::default() }, &mut random);
        let start = data.len();
        for _ in 0..random.below(40) {
            let word = random.pick(&[1, 1, 2, 2, 3, 3, 4, 9, 5, 0, 0x61000000, 0x61620000, 8]);
            data.extend_from_slice(&(word as u32).to_be_bytes());
        }
        let len = data.len();
        for (i, word) in [(1, len), (2, start), (3, start), (8, len - start), (9, len - start)] {
            data[4 * i..4 * i + 4].copy_from_slice(&(word as u32).to_be_bytes());
        }
        oracle.tree("random tokens", &data, &mut random, 2);
    }
    oracle.report();
}
