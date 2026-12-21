// Copyright 2026 The fdt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The answer to one question about a tree, as a line of text. tests/oracle compiles this file too, against its own
// reader with the same interface.

use fdt::Fdt;
use fdt::node::{FdtNode, MemoryRegion};

pub fn escaped(out: &mut String, bytes: &[u8]) {
    out.push('"');
    for &byte in bytes {
        if byte > 32 && byte < 127 && byte != b'"' && byte != b'\\' {
            out.push(byte as char);
        } else {
            let digits = b"0123456789abcdef";
            out.push('\\');
            out.push(digits[(byte / 16) as usize] as char);
            out.push(digits[(byte % 16) as usize] as char);
        }
    }
    out.push('"');
}

fn text(it: Option<&str>) -> String {
    let mut out = String::new();
    match it {
        Some(it) => escaped(&mut out, it.as_bytes()),
        None => out.push_str("none"),
    }
    out
}

fn number(it: Option<usize>) -> String {
    match it {
        Some(it) => format!("{}", it),
        None => String::from("none"),
    }
}

// What tells a node from the others: its name, and its properties and children in short.
fn seen(node: Option<FdtNode<'_, '_>>) -> String {
    let node = match node {
        Some(node) => node,
        None => return String::from("none"),
    };
    let mut hash: u64 = 0xcbf29ce484222325;
    for property in node.properties() {
        for &byte in property.name.as_bytes() {
            hash = (hash ^ byte as u64).wrapping_mul(0x100000001b3);
        }
        hash = (hash ^ 256).wrapping_mul(0x100000001b3);
        for &byte in property.value {
            hash = (hash ^ byte as u64).wrapping_mul(0x100000001b3);
        }
        hash = (hash ^ 257).wrapping_mul(0x100000001b3);
    }
    let name = if node.name() == "/" { "" } else { node.name() };
    format!("{} {:x}", text(Some(name)), hash)
}

fn regions(all: impl Iterator<Item = MemoryRegion>) -> String {
    let mut out = String::from("[");
    for it in all {
        out.push_str(&format!("{}+{} ", it.starting_address, number(it.size)));
    }
    out
}

fn about_node(node: FdtNode<'_, '_>, kind: &str) -> String {
    let mut out = String::new();
    if kind == "properties" {
        for it in node.properties() {
            escaped(&mut out, it.name.as_bytes());
            escaped(&mut out, it.value);
            out.push_str(&number(it.as_usize()));
            out.push_str(&text(it.as_str()));
        }
    } else if kind == "children" {
        for it in node.children() {
            out.push_str(&seen(Some(it)));
            out.push(' ');
        }
    } else if kind == "reg" {
        match node.reg() {
            Some(all) => out.push_str(&regions(all)),
            None => out.push_str("none"),
        }
    } else if kind == "raw_reg" {
        match node.raw_reg() {
            Some(all) => {
                out.push('[');
                for it in all {
                    escaped(&mut out, it.address);
                    escaped(&mut out, it.size);
                }
            }
            None => out.push_str("none"),
        }
    } else if kind == "compatible" {
        match node.compatible() {
            Some(all) => {
                out.push('[');
                for it in all.all() {
                    escaped(&mut out, it.as_bytes());
                }
            }
            None => out.push_str("none"),
        }
    } else if kind == "compatible_first" {
        match node.compatible() {
            Some(all) => out.push_str(&text(all.first())),
            None => out.push_str("none"),
        }
    } else if kind == "cell_sizes" {
        let it = node.cell_sizes();
        out.push_str(&format!("{} {}", it.address_cells, it.size_cells));
    } else if kind == "interrupt_parent" {
        out.push_str(&seen(node.interrupt_parent()));
    } else if kind == "interrupt_cells" {
        out.push_str(&number(node.interrupt_cells()));
    } else if kind == "interrupts" {
        match node.interrupts() {
            Some(all) => {
                out.push('[');
                for it in all {
                    out.push_str(&format!("{} ", it));
                }
            }
            None => out.push_str("none"),
        }
    }
    out
}

fn about_cpus(fdt: &Fdt<'_>) -> String {
    let mut out = String::new();
    for cpu in fdt.cpus() {
        match cpu.ids() {
            Some(ids) => {
                out.push_str(&number(ids.first()));
                out.push('[');
                for it in ids.all() {
                    out.push_str(&format!("{} ", it));
                }
            }
            None => out.push_str("none"),
        }
        out.push_str(&format!(" {} {};", number(cpu.clock_frequency()), number(cpu.timebase_frequency())));
    }
    out
}

fn about_tree(fdt: &Fdt<'_>, kind: &str, arg: &str) -> String {
    let mut out = String::new();
    if kind == "is_well_formed" {
        out.push_str(if fdt.is_well_formed() { "yes" } else { "no" });
    } else if kind == "reservations" {
        for it in fdt.memory_reservations() {
            out.push_str(&format!("{}+{} ", it.address(), it.size()));
        }
    } else if kind == "strings" {
        for it in fdt.strings() {
            escaped(&mut out, it.as_bytes());
        }
    } else if kind == "all_nodes" {
        for it in fdt.all_nodes() {
            escaped(&mut out, it.name().as_bytes());
        }
    } else if kind == "depths" {
        for (depth, it) in fdt.all_nodes_with_depth() {
            out.push_str(&format!("{}{} ", depth, seen(Some(it))));
        }
    } else if kind == "find_node" {
        out.push_str(&seen(fdt.find_node(arg)));
    } else if kind == "find_all_nodes" {
        for it in fdt.find_all_nodes(arg) {
            out.push_str(&seen(Some(it)));
            out.push(' ');
        }
    } else if kind == "find_compatible" {
        out.push_str(&seen(fdt.find_compatible(&[arg, "no,such"])));
    } else if kind == "find_phandle" {
        out.push_str(&seen(fdt.find_phandle(arg.len() as u32)));
    } else if kind == "root" {
        match fdt.root() {
            Some(root) => out.push_str(&text(root.model())),
            None => out.push_str("no root"),
        }
    } else if kind == "aliases" {
        match fdt.aliases() {
            Some(aliases) => {
                for (name, path) in aliases.all() {
                    escaped(&mut out, name.as_bytes());
                    escaped(&mut out, path.as_bytes());
                }
            }
            None => out.push_str("none"),
        }
    } else if kind == "resolve" {
        match fdt.aliases() {
            Some(aliases) => out.push_str(&seen(aliases.resolve_node(arg))),
            None => out.push_str("none"),
        }
    } else if kind == "bootargs" {
        match fdt.chosen() {
            Some(chosen) => out.push_str(&text(chosen.bootargs())),
            None => out.push_str("no chosen"),
        }
    } else if kind == "stdout" {
        match fdt.chosen() {
            Some(chosen) => out.push_str(&seen(chosen.stdout())),
            None => out.push_str("no chosen"),
        }
    } else if kind == "stdin" {
        match fdt.chosen() {
            Some(chosen) => out.push_str(&seen(chosen.stdin())),
            None => out.push_str("no chosen"),
        }
    } else if kind == "memory" {
        match fdt.memory() {
            Some(memory) => out.push_str(&regions(memory.regions())),
            None => out.push_str("no memory"),
        }
    } else if kind == "mapped_area" {
        match fdt.memory() {
            Some(memory) => match memory.initial_mapped_area() {
                Some(it) => {
                    out.push_str(&format!("{} {} {}", it.effective_address, it.physical_address, it.size));
                }
                None => out.push_str("none"),
            },
            None => out.push_str("no memory"),
        }
    } else if kind == "cpus" {
        out = about_cpus(fdt);
    } else {
        // The question is about the node with this number.
        let mut index: usize = 0;
        for &byte in arg.as_bytes() {
            index = index * 10 + (byte - b'0') as usize;
        }
        let mut i: usize = 0;
        for node in fdt.all_nodes() {
            if i == index {
                return about_node(node, kind);
            }
            i += 1;
        }
        out.push_str("no node");
    }
    out
}

pub fn answer(data: &[u8], kind: &str, arg: &str) -> String {
    match Fdt::new(data) {
        Ok(fdt) => {
            if kind == "new" {
                return format!("ok {}", fdt.total_size());
            }
            about_tree(&fdt, kind, arg)
        }
        Err(error) => format!("{:?}, {}", error, error),
    }
}
