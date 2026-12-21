// Copyright 2026 The csv-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;
use std::hint::black_box;
use csv_core::{Reader, ReadRecordResult, Writer, WriterBuilder, QuoteStyle, Terminator};

fn write_record(w: &mut Writer, row: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0; 2 + row.iter().map(|f| 3 + 2 * f.len()).sum::<usize>()];
    let mut n = 0;
    for (i, f) in row.iter().enumerate() {
        if i != 0 { n += w.delimiter(&mut out[n..]).1; }
        n += w.field(f, &mut out[n..]).2;
    }
    n += w.terminator(&mut out[n..]).1;
    out.truncate(n);
    out
}

fn read_record(r: &mut Reader, wire: &[u8]) -> Vec<Vec<u8>> {
    r.reset();
    let mut out = vec![0; wire.len()];
    let mut ends = vec![0; wire.len() + 1];
    let (status, _, _, count) = r.read_record(wire, &mut out, &mut ends);
    assert_eq!(status, ReadRecordResult::Record);
    let mut start = 0;
    let mut row = vec![];
    for &end in &ends[..count] {
        row.push(out[start..end].to_vec());
        start = end;
    }
    row
}

fn run(row: &[Vec<u8>]) {
    let mut r = Reader::new();
    let mut w = WriterBuilder::new().terminator(Terminator::CRLF).quote_style(QuoteStyle::Always).build();
    let wire = write_record(&mut w, row);
    assert_eq!(read_record(&mut r, &wire), row);
    let read = times::measure(|| { black_box(read_record(&mut r, black_box(&wire))); });
    let write = times::measure(|| { black_box(write_record(&mut w, black_box(row))); });
    println!("{} bytes: read {} ns, write {} ns", wire.len(), read, write);
}

fn main() { times::all(); }
