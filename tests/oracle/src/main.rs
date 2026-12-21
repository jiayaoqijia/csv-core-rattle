// Copyright 2026 The csv-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use csv_core::{Reader, ReadRecordResult, WriterBuilder, WriteResult, QuoteStyle, Terminator};
use std::io::{BufWriter, Write};

fn encode(row: &[Vec<u8>], style: QuoteStyle) -> Vec<u8> {
    let mut w = WriterBuilder::new().terminator(Terminator::CRLF).quote_style(style).build();
    let mut out = vec![0; 4096];
    let mut n = 0;
    for (i, f) in row.iter().enumerate() {
        if i != 0 {
            let (status, written) = w.delimiter(&mut out[n..]);
            assert_eq!(status, WriteResult::InputEmpty);
            n += written;
        }
        let (status, read, written) = w.field(f, &mut out[n..]);
        assert_eq!(status, WriteResult::InputEmpty);
        assert_eq!(read, f.len());
        n += written;
    }
    let (status, written) = w.terminator(&mut out[n..]);
    assert_eq!(status, WriteResult::InputEmpty);
    out.truncate(n + written);
    out
}

fn decode(wire: &[u8]) -> Vec<Vec<u8>> {
    let mut r = Reader::new();
    let mut out = vec![0; wire.len()];
    let mut ends = vec![0; wire.len() + 1];
    let (status, used, n, count) = r.read_record(wire, &mut out, &mut ends);
    assert_eq!(status, ReadRecordResult::Record);
    // csv-core can finish at CR and eat the following LF on the next call.
    assert!(used == wire.len() || &wire[used..] == b"\n");
    let mut start = 0;
    let mut row = vec![];
    for &end in &ends[..count] {
        row.push(out[start..end].to_vec());
        start = end;
    }
    assert_eq!(start, n);
    row
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn case(out: &mut impl Write, row: &[Vec<u8>]) {
    let quoted = encode(row, QuoteStyle::Always);
    let minimal = encode(row, QuoteStyle::Necessary);
    let fields = decode(&quoted);
    assert_eq!(row, fields);
    assert_eq!(decode(&minimal), fields);
    write!(out, "{}\t{}", hex(&quoted), hex(&minimal)).unwrap();
    for f in fields { write!(out, "\t{}", hex(&f)).unwrap(); }
    writeln!(out).unwrap();
}

fn main() {
    let file = std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();
    let mut out = BufWriter::new(file);
    case(&mut out, &[vec![]]);
    case(&mut out, &[(0..=255).collect()]);
    case(&mut out, &["東京".as_bytes().to_vec(), b"\r\na,\"".to_vec()]);
    for b in 0..=255 {
        case(&mut out, &[vec![b]]);
        case(&mut out, &[vec![], vec![b, b], vec![]]);
    }
    let alphabet = b"a,\r\n\" \x00\xff";
    for mut index in 0..4096 {
        let mut field = Vec::new();
        for _ in 0..4 {
            field.push(alphabet[index % 8]);
            index /= 8;
        }
        case(&mut out, &[field.clone()]);
        case(&mut out, &[b"a".to_vec(), field.clone(), field, vec![]]);
    }
    out.flush().unwrap();
}
