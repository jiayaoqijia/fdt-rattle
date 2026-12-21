// Copyright 2026 The fdt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use std::hint::black_box;
use std::time::Instant;

fn well_formed(devices: usize, rounds: usize) {
    let data = times::input(devices);
    let mut best = u64::MAX;
    for _ in 0..times::RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            if let Ok(fdt) = fdt::Fdt::new(black_box(&data)) {
                black_box(fdt.is_well_formed());
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    times::report("is_well_formed", devices, best, rounds);
}

fn main() {
    times::all();
    well_formed(10, 20000);
    well_formed(1000, 200);
}
