// Copyright 2026 The fdt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

mod answer;

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

// Where the next one of these bytes is, or the end.
fn find(data: &[u8], from: usize, byte: u8) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != byte {
        i += 1;
    }
    i
}

fn text(bytes: &[u8]) -> &str {
    match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => "?",
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let (mut passed, mut failed) = (0, 0);
    // How the crate `fdt` answered: the same, otherwise, not at all since it panicked, or there is no such function
    let mut crates: [usize; 4] = [0; 4];
    let mut tree: Vec<u8> = Vec::new();
    let mut trees = 0;
    let mut from = 0;
    while from < data.len() {
        let end = find(&data, from, b'\n');
        if data[from] == b'T' {
            tree.clear();
            let mut i = from + 1;
            while i + 1 < end {
                tree.push(digit(data[i]) * 16 + digit(data[i + 1]));
                i += 2;
            }
            trees += 1;
        } else {
            // KIND TAB ARGUMENT TAB CRATE TAB ANSWER
            let one = find(&data, from, b'\t');
            let two = find(&data, one + 1, b'\t');
            let kind = text(&data[from..one]);
            let arg = text(&data[one + 1..two]);
            let expected = &data[two + 3..end];
            let got = answer::answer(&tree, kind, arg);
            if got.as_bytes() == expected {
                passed += 1;
                crates[(data[two + 1] - b'0') as usize] += 1;
            } else {
                failed += 1;
                if failed < 20 {
                    println!("wrong: tree {}, {} {}: {} and not {}", trees, kind, arg, got, text(expected));
                }
            }
        }
        from = end + 1;
    }
    println!(
        "the crate fdt gave the same in {}, another answer in {}, panicked in {}, and has no such function in {}",
        crates[0], crates[1], crates[2], crates[3]
    );
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
