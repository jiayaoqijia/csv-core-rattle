// Copyright 2026 The csv-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;
use csv_core::{read_record, write_record};
use std::hint::black_box;

fn run(row: &[Vec<u8>]) {
    let wire = write_record(row).unwrap();
    assert!(read_record(&wire).unwrap().0.as_slice() == row);
    let read = times::measure(|| { black_box(read_record(black_box(&wire)).unwrap()); });
    let write = times::measure(|| { black_box(write_record(black_box(row)).unwrap()); });
    println!("{} bytes: read {} ns, write {} ns", wire.len(), read, write);
}

fn main() { times::all(); }
