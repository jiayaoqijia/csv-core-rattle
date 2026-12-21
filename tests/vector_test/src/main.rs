// Copyright 2026 The csv-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use csv_core::{read_record, write_record};

fn unhex(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for pair in text.as_bytes().chunks_exact(2) {
        let c = |x: u8| if x <= b'9' { x - 48 } else { x - 87 };
        out.push(16 * c(pair[0]) + c(pair[1]));
    }
    assert!(out.len() * 2 == text.len());
    out
}

fn main() {
    for bad in ["", "\r", "\n", "\rX", "x\ny", "x\ry", "\"", "x\"", "\"x", "\"x\" ",
                "\"x\"a", "\"\"\"", "x,\"\r\n", "x,\"a\"\n"] {
        assert!(read_record(bad.as_bytes()).is_none());
    }
    assert!(write_record(&[]).is_none());
    let (blank, rest) = read_record(b"\r\n,").unwrap();
    assert!(blank.len() == 1 && blank[0].is_empty());
    let (two, end) = read_record(rest).unwrap();
    assert!(two.len() == 2 && two[0].is_empty() && two[1].is_empty() && end.is_empty());
    let (bom, _) = read_record(b"\xef\xbb\xbfx").unwrap();
    assert!(bom[0].as_slice() == b"\xef\xbb\xbfx");

    let path = std::env::args().nth(1).unwrap();
    let mut passed = 0;
    for line in std::fs::read_to_string(&path).unwrap().lines() {
        let v: Vec<Vec<u8>> = line.split('\t').map(unhex).collect();
        let row = &v[2..];
        let encoded = write_record(row).unwrap();
        assert!(encoded == v[0]);
        for wire in &v[..2] {
            let (a, rest) = read_record(wire).unwrap();
            assert!(a.as_slice() == row && rest.is_empty());
            let mut both = wire.clone();
            both.extend_from_slice(b"\"open");
            let (b, tail) = read_record(&both).unwrap();
            assert!(b.as_slice() == row && tail == b"\"open");
            let eof = &wire[..wire.len() - 2];
            if !eof.is_empty() {
                let (c, last) = read_record(eof).unwrap();
                assert!(c.as_slice() == row && last.is_empty());
            }
        }
        passed += 1;
    }
    assert!(passed == 8707);
    println!("vector_test: {} passed, 0 failed", passed);
}
