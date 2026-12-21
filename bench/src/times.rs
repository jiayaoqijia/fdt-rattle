// Copyright 2026 The fdt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// This file also compiles against the Rust crate `fdt`, with which it compares: see README.md.

use fdt::Fdt;
use std::hint::black_box;
use std::time::Instant;

pub const RUNS: usize = 9;

fn word(out: &mut Vec<u8>, word: usize) {
    out.extend_from_slice(&(word as u32).to_be_bytes());
}

fn pad(out: &mut Vec<u8>) {
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

fn begin(out: &mut Vec<u8>, name: &str) {
    word(out, 1);
    out.extend_from_slice(name.as_bytes());
    out.push(0);
    pad(out);
}

// The names of all properties, and where each is
const NAMES: &[u8] = b"compatible\0reg\0phandle\0status\0#address-cells\0#size-cells\0";
const COMPATIBLE: usize = 0;
const REG: usize = 11;
const PHANDLE: usize = 15;
const STATUS: usize = 23;
const ADDRESS_CELLS: usize = 30;
const SIZE_CELLS: usize = 45;

fn property(out: &mut Vec<u8>, name: usize, value: &[u8]) {
    word(out, 3);
    word(out, value.len());
    word(out, name);
    out.extend_from_slice(value);
    pad(out);
}

fn cells(out: &mut Vec<u8>) {
    property(out, ADDRESS_CELLS, &[0, 0, 0, 2]);
    property(out, SIZE_CELLS, &[0, 0, 0, 2]);
}

// A root with /soc in it, and there this many devices with four properties each
pub fn input(devices: usize) -> Vec<u8> {
    let mut nodes: Vec<u8> = Vec::new();
    begin(&mut nodes, "");
    cells(&mut nodes);
    begin(&mut nodes, "soc");
    cells(&mut nodes);
    for i in 0..devices {
        begin(&mut nodes, &format!("serial@{:x}", 0x10000000 + 0x1000 * i));
        property(&mut nodes, COMPATIBLE, format!("vendor,serial-{}\0ns16550a\0", i).as_bytes());
        let mut reg: Vec<u8> = Vec::new();
        word(&mut reg, 0);
        word(&mut reg, 0x10000000 + 0x1000 * i);
        word(&mut reg, 0);
        word(&mut reg, 0x100);
        property(&mut nodes, REG, &reg);
        property(&mut nodes, PHANDLE, &(i as u32 + 1).to_be_bytes());
        property(&mut nodes, STATUS, b"okay\0");
        word(&mut nodes, 2);
    }
    word(&mut nodes, 2);
    word(&mut nodes, 2);
    word(&mut nodes, 9);

    let mut out: Vec<u8> = Vec::new();
    for field in [
        0xd00dfeed, 56 + nodes.len() + NAMES.len(), 56, 56 + nodes.len(), 40, 17, 16, 0, NAMES.len(), nodes.len(),
        0, 0, 0, 0,
    ] {
        word(&mut out, field);
    }
    out.extend_from_slice(&nodes);
    out.extend_from_slice(NAMES);
    out
}

// `best` is the time of all rounds together.
pub fn report(name: &str, devices: usize, best: u64, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    println!("{:<18} {:>5} devices {:>9}.{} ns", name, devices, tenths / 10, tenths % 10);
}

fn nodes(fdt: &Fdt<'_>) -> usize {
    let mut n = 0;
    for _ in fdt.all_nodes() {
        n += 1;
    }
    n
}

fn properties(fdt: &Fdt<'_>) -> usize {
    let mut n = 0;
    for node in fdt.all_nodes() {
        for it in node.properties() {
            n += it.value.len();
        }
    }
    n
}

fn regions(fdt: &Fdt<'_>) -> usize {
    let mut n = 0;
    for node in fdt.all_nodes() {
        if let Some(regions) = node.reg() {
            for it in regions {
                n += it.size.unwrap_or(0);
            }
        }
    }
    n
}

const KINDS: [&str; 7] =
    ["new", "all nodes", "all properties", "all regions", "find_node", "find_compatible", "find_phandle"];

fn one(devices: usize, rounds: usize) {
    let data = input(devices);
    let path = format!("/soc/serial@{:x}", 0x10000000 + 0x1000 * (devices - 1));
    let compatible = format!("vendor,serial-{}", devices - 1);
    for (kind, name) in KINDS.iter().enumerate() {
        let mut best = u64::MAX;
        let mut found = 0;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..rounds {
                let fdt = match Fdt::new(black_box(&data)) {
                    Ok(fdt) => fdt,
                    Err(_) => return println!("the tree can't be read"),
                };
                found = match kind {
                    0 => 1,
                    1 => nodes(&fdt),
                    2 => properties(&fdt),
                    3 => regions(&fdt),
                    4 => fdt.find_node(black_box(&path)).is_some() as usize,
                    5 => fdt.find_compatible(black_box(&[compatible.as_str()])).is_some() as usize,
                    _ => fdt.find_phandle(black_box(devices as u32)).is_some() as usize,
                };
                black_box(found);
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        let right = [1, devices + 2, 0, 256 * devices, 1, 1, 1];
        if kind != 2 && found != right[kind] {
            println!("wrong: {} gave {}", name, found);
        }
        report(name, devices, best, rounds);
    }
}

pub fn all() {
    one(10, 20000);
    one(1000, 200);
}
