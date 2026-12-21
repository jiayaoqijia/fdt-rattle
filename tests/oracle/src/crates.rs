// Copyright 2026 The fdt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! What the crate `fdt` 0.1.5 answers, as the same text that `answer.rs` writes, or nothing if it panics.

use crate::answer::escaped;
use crates_fdt::node::FdtNode;
use crates_fdt::{standard_nodes::MemoryRegion, Fdt};

pub enum Answer {
    Text(String),
    Panicked,
    NoSuchFunction,
}

/// One of its iterators doesn't end if both sizes are 0.
const ENOUGH: usize = 100_000;

fn quoted(bytes: &[u8]) -> String {
    let mut out = String::new();
    escaped(&mut out, bytes);
    out
}

fn text(it: Option<&str>) -> String {
    it.map_or("none".to_string(), |it| quoted(it.as_bytes()))
}

fn number(it: Option<usize>) -> String {
    it.map_or("none".to_string(), |it| it.to_string())
}

fn seen(node: Option<FdtNode>) -> String {
    let Some(node) = node else {
        return "none".to_string();
    };
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut add = |it: u64| hash = (hash ^ it).wrapping_mul(0x100000001b3);
    for property in node.properties() {
        property.name.bytes().for_each(|byte| add(byte as u64));
        add(256);
        property.value.iter().for_each(|byte| add(*byte as u64));
        add(257);
    }
    let name = if node.name == "/" { "" } else { node.name };
    format!("{} {:x}", quoted(name.as_bytes()), hash)
}

fn spaced(all: impl Iterator<Item = String>) -> String {
    all.map(|it| it + " ").collect()
}

fn regions(all: impl Iterator<Item = MemoryRegion>) -> String {
    format!("[{}", spaced(all.map(|it| format!("{}+{}", it.starting_address as usize, number(it.size)))))
}

fn numbers(all: impl Iterator<Item = usize>) -> String {
    format!("[{}", spaced(all.map(|it| it.to_string())))
}

fn about_node(node: FdtNode, kind: &str) -> Option<String> {
    let none = || "none".to_string();
    Some(match kind {
        "properties" => node
            .properties()
            .map(|it| quoted(it.name.as_bytes()) + &quoted(it.value) + &number(it.as_usize()) + &text(it.as_str()))
            .collect(),
        "children" => spaced(node.children().map(|it| seen(Some(it)))),
        "reg" => node.reg().map_or_else(none, regions),
        "raw_reg" => node.raw_reg().map_or_else(none, |all| {
            let all = all.take(ENOUGH).map(|it| quoted(it.address) + &quoted(it.size));
            "[".to_string() + &all.collect::<String>()
        }),
        "compatible" => node.compatible().map_or_else(none, |all| {
            "[".to_string() + &all.all().map(|it| quoted(it.as_bytes())).collect::<String>()
        }),
        "compatible_first" => node.compatible().map_or_else(none, |all| text(Some(all.first()))),
        "cell_sizes" => format!("{} {}", node.cell_sizes().address_cells, node.cell_sizes().size_cells),
        "interrupt_parent" => seen(node.interrupt_parent()),
        "interrupt_cells" => number(node.interrupt_cells()),
        "interrupts" => node.interrupts().map_or_else(none, numbers),
        _ => return None,
    })
}

fn about_tree(fdt: &Fdt, kind: &str, arg: &str) -> Option<String> {
    Some(match kind {
        "reservations" => {
            spaced(fdt.memory_reservations().map(|it| format!("{}+{}", it.address() as usize, it.size())))
        }
        "strings" => fdt.strings().map(|it| quoted(it.as_bytes())).collect(),
        "all_nodes" => fdt.all_nodes().map(|it| quoted(it.name.as_bytes())).collect(),
        "find_node" => seen(fdt.find_node(arg)),
        "find_all_nodes" => {
            let arg: &'static str = Box::leak(arg.to_string().into_boxed_str());
            // It wants the path to live as long as the tree's bytes, which every `'static` one does.
            spaced(fdt.find_all_nodes(arg).map(|it| seen(Some(it))))
        }
        "find_compatible" => seen(fdt.find_compatible(&[arg, "no,such"])),
        "find_phandle" => seen(fdt.find_phandle(arg.len() as u32)),
        "root" => text(Some(fdt.root().model())),
        "aliases" => fdt.aliases().map_or("none".to_string(), |all| {
            all.all().map(|(name, path)| quoted(name.as_bytes()) + &quoted(path.as_bytes())).collect()
        }),
        "resolve" => fdt.aliases().map_or("none".to_string(), |all| seen(all.resolve_node(arg))),
        "bootargs" => text(fdt.chosen().bootargs()),
        "stdout" => seen(fdt.chosen().stdout()),
        "stdin" => seen(fdt.chosen().stdin()),
        "memory" => regions(fdt.memory().regions()),
        "mapped_area" => fdt.memory().initial_mapped_area().map_or("none".to_string(), |it| {
            format!("{} {} {}", it.effective_address, it.physical_address, it.size)
        }),
        "cpus" => fdt
            .cpus()
            .map(|cpu| {
                let ids = cpu.ids();
                let ids = number(Some(ids.first())) + &numbers(ids.all());
                format!("{} {} {};", ids, cpu.clock_frequency(), cpu.timebase_frequency())
            })
            .collect(),
        "is_well_formed" | "depths" => return None,
        _ => match fdt.all_nodes().nth(arg.parse().unwrap()) {
            Some(node) => return about_node(node, kind),
            None => "no node".to_string(),
        },
    })
}

pub fn answer(data: &[u8], kind: &str, arg: &str) -> Answer {
    let result = std::panic::catch_unwind(|| match Fdt::new(data) {
        Ok(fdt) if kind == "new" => Some(format!("ok {}", fdt.total_size())),
        Ok(fdt) => about_tree(&fdt, kind, arg),
        Err(error) => Some(format!("{error:?}, {error}")),
    });
    match result {
        Ok(Some(text)) => Answer::Text(text),
        Ok(None) => Answer::NoSuchFunction,
        Err(_) => Answer::Panicked,
    }
}
