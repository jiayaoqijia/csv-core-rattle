<p align="center"><img src="docs/logo.svg" width="112" alt="Two CSV fields and a check mark" /></p>
<h1 align="center">csv-core-rattle</h1>
<p align="center"><strong>Read a record. Keep every byte of the next one.</strong><br />
A record-oriented subset of <a href="https://docs.rs/csv-core/0.1.13/csv_core/">csv-core 0.1.13</a> in
<a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/round%20trip-proved-18634b" alt="Proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/rows-8707-255da3" alt="8,707 rows" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#scope">Scope</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Timings</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

A comma inside quotes stays in the field. A doubled quote becomes one byte.
After the record's CRLF, the reader returns the rest of the input untouched.

```rust
use csv_core::{read_record, write_record};

let (row, rest) = read_record(b"red,\"blue,green\",\"a\"\"b\"\r\nnext").unwrap();
assert!(rest == b"next");
```

The [example](example/src/main.rt) also writes those fields and proves it can read them back.

| Evidence | Scope |
|:--|:--|
| Proved | Exact fields, remaining bytes and rejection under the model. Strict progress on success. |
| Proved | Exact output and recovery of any nonempty row, even with arbitrary bytes appended. |
| Tested | Reader fields and writer output against Rust csv-core 0.1.13 on 8,707 rows. |
| No claim | Complete Rust API, full file validation, equivalence on all inputs or spreadsheet safety. |

## Features

- Preserve arbitrary byte payloads, empty fields, spaces, commas, quotes and multiline values.
- Read one record at a time from a complete slice. The final CRLF is optional.
- Serialize each field in quotes, doubling embedded quotes. Every output record ends in CRLF.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If the pinned checkout is already built, begin with the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/csv-core-rattle.git
cd csv-core-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/csv.tsv)
bazel run //tests/vector_test -- "$PWD/tests/vectors/csv.tsv"
```

The example prints `3 fields recovered`. Expect `vector_test: 8707 passed, 0 failed`.

## Formal verification

Write a row, append any bytes and read one record. The recovered fields equal the original fields.
The returned tail equals exactly the appended bytes, even when they form a malformed record.

```mermaid
flowchart LR
    row["Nonempty row"] --> write["Quote all fields"]
    write --> wire["Record with CRLF"]
    wire --> join["Append"]
    tail["Any tail"] --> join
    join --> read["Read one record"]
    read --> a["Original fields"]
    read --> b["Original tail"]
    style a fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
    style b fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
```

### What is proved

The [library contracts](csv_core/src/lib.rt) cover both public functions with no caller preconditions.

- Every reader result agrees with the [model](csv_core/specs/Lib.antt), including every rejection.
  Each success leaves fewer bytes to process.
- The writer returns exactly the modeled encoding. Only a row with zero fields fails.
- [Two inductions](csv_core/specs/Laws.antt) establish recovery across arbitrary fields and arbitrary tails.
  The first follows escape pairs inside one field. The second follows the commas between fields.
- The library and the caller's `copy_row` function are checked for totality.

### What the proofs rest on

The checker relies on AnTT, Rattle's translation, the standard library contracts and the underlying toolchain.
Execution assumes enough memory, stack and address space. A successful normal Bazel build is the proof verdict.
The [proof boundary](SOUNDNESS.md) explains the manual mapping to RFC 4180 and the differences from the crate.

### What it took

Excluding comments and blank lines, the library has 68 lines of executable Rattle, 12 lines of contracts and
ghost imports, 33 lines of specifications and 51 lines of proofs including invariants and lemmas.

## Design

At field start a quote opens a quoted field. After a quote inside it, one more quote produces a literal quote.
A comma or CR in that same position ends the field. A different byte is an error.

```mermaid
stateDiagram-v2
    [*] --> Start
    Start --> Quoted: quote
    Start --> Bare: ordinary byte
    Bare --> Bare: ordinary byte
    Bare --> Start: comma
    Start --> Start: comma
    Quoted --> Quoted: any other byte
    Quoted --> AfterQuote: quote
    AfterQuote --> Quoted: quote
    AfterQuote --> Start: comma
    Start --> AfterCR: CR
    Bare --> AfterCR: CR
    AfterQuote --> AfterCR: CR
    AfterCR --> [*]: LF
```

For nonempty input, EOF also completes a record in Start, Bare or AfterQuote. Other missing transitions reject.
The [loop invariants](csv_core/proofs/Invariants.antt) connect the remaining work to the original input.

## API

| Function | Result |
|:--|:--|
| `read_record(input: &[u8])` | `Option<(Vec<Vec<u8>>, &[u8])>` with owned fields and a borrowed tail |
| `write_record(row: &[Vec<u8>])` | `Option<Vec<u8>>` containing one quoted, terminated record |

Stop iterating when the remaining input is empty. A nonempty slice returning `None` is malformed.
An empty row has zero fields and cannot be written. A single empty field writes as `""` followed by CRLF.

## Scope

The grammar follows the record structure in [RFC 4180 §2](https://www.rfc-editor.org/rfc/rfc4180#section-2)
with a byte extension to TEXTDATA. Unquoted payloads may contain any bytes except comma, quote, CR and LF.
A trailing comma introduces an empty field. CRLF by itself gives a row with one empty field.

Rust csv-core permits lone CR and LF terminators, skips empty lines and accepts malformed quotes.
This reader rejects lone terminators outside quotes, preserves empty records and checks quote placement.
It also preserves an initial byte order mark as data. The Rust API can resume in the middle of a field.
Here the caller supplies complete records. Each call treats the end of the slice as EOF.

### What is missing

No configurable dialect, field-at-a-time API, caller-supplied output buffer, chunked parsing or detailed errors.
The caller handles headers, row widths and text encoding. There is no file reader or Serde integration.

## AI skill

The [skill](skills/csv-core-rattle/SKILL.md) covers imports, iteration, error handling and proof maintenance.
Plugin metadata lives in [.claude-plugin](.claude-plugin).

## Layout

| Directory | Contents |
|:--|:--|
| [csv_core](csv_core) | Implementation, contracts, mathematical model and proofs |
| [example](example) | Checked client and executable demonstration |
| [tests](tests) | Rust generator and comparison program |
| [bench](bench) | Timing drivers for both implementations |

## Tests

The [generator](tests/oracle/src/main.rs) builds 8,707 rows. They cover every single byte, a field with
all 256 byte values, empty fields, UTF-8, and every four-byte string from an eight-byte alphabet.
Rust writes each row twice with CRLF, using always-quote and necessary quoting. It reads both back.

The [comparison](tests/vector_test/src/main.rs) checks the always-quoted output byte for byte and the fields
from both spellings. It also tries each spelling without CRLF and with an unfinished record appended.
Separate assertions cover malformed input, a blank line, an initial byte order mark and zero fields.

### Planted bugs

Ten separate changes to [lib.rt](csv_core/src/lib.rt) each left a contract or invariant goal open in
`bazel build //csv_core`. The restored source built successfully. These checks test the sensitivity of
the proofs to wrong values. They do not establish that the model matches every intended use.

| Change | Example that would expose it |
|:--|:--|
| Start the scan inside quotes | A bare `a` would end in an unfinished field. |
| Expect CR after CR | A normal CRLF would fail. |
| Enter bare mode after a closing quote | `"a"x` would be accepted. |
| Split on semicolon | `a,b` would become one field. |
| Decode a doubled quote to `#` | Four quotes would yield a hash instead of a quote. |
| Reject bare mode at EOF instead of quoted mode | A lone opening quote would succeed. |
| Double nonquotes instead of quotes | A field containing `a` would write two copies of the letter. |
| Emit a tab between fields | Two empty fields would lose their comma. |
| Emit LF twice | A record would lack the required CR. |
| Replace each split head byte with zero | A bare `a` would yield one NUL byte. |

## Benchmarks

Best of nine batches of 20,000 calls in nanoseconds per record, on an Intel Xeon at 2.20 GHz under Linux.
Each cell shows **read / write**. Inputs have three fields. The middle one repeats a four-byte pattern
containing a comma, quote and LF. The sizes include all quoting and the final CRLF.

| Bytes | Rattle O3 | Rust 1.97.1 LTO | Rust LTO with AVX2 |
|--:|--:|--:|--:|
| 18 | 75 / 61 | 280 / 94 | 276 / 103 |
| 173 | 331 / 311 | 876 / 403 | 868 / 465 |
| 1,293 | 1,942 / 1,748 | 5,255 / 2,595 | 5,321 / 2,933 |

The Rust adapter reuses its configured reader and writer. It allocates scratch buffers, including an offsets
array sized for the worst case, and copies fields into owned vectors. Both drivers return owned results.
Rattle took less time in these runs. The table does not measure the Rust crate with reusable buffers and
borrowed fields. Results may differ on ordinary text, other machines or other workloads.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

**Can a quoted field contain line endings?** Yes. Only CRLF outside quotes separates records.

**Does re-encoding preserve the input spelling?** The writer always quotes. The theorem preserves the fields
on a write followed by a read. It allows several input spellings for the same row.

**Are there other CSV projects in Rattle?** See also the
[rattle-seeds CSV](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/csv).

## Security

Use explicit resource limits. A quoted field can still be interpreted as a spreadsheet formula.
Follow [SECURITY.md](SECURITY.md) for private reports.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the Linux checks and requirements for changes.

## License and credits

GPL-3.0-only. See [LICENSE](LICENSE). Thanks to Andrew Gallant and the rust-csv contributors.
[THIRD_PARTY.md](THIRD_PARTY.md) lists the reference implementation, standard and toolchain.
