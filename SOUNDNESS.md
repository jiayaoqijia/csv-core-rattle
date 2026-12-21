# Proof boundary

## Reading one record

The [model](csv_core/specs/Lib.antt) maps a list of byte values to an optional pair of a row and a tail.
A row is a list of lists. A nonempty input starts in mode 0 with an empty row and field. Each step either
rejects, finishes a record or consumes a byte and recurses. End of input is a separate case in every mode.

The [reader](csv_core/src/lib.rt) has no caller precondition. On success its `read` clause fixes both the
field values and the remaining bytes. Its `less` clause requires strictly fewer bytes in that tail.
On failure `bad` says the model also has no result. Together these exclude false acceptance and false rejection
relative to the model. They describe the contents of slices. They make no pointer identity claim.

The [invariant](csv_core/proofs/Invariants.antt) says that finishing from the current mode, completed fields,
pending field and unread input gives the original decision. The unread length never exceeds the initial length.
The private split function establishes an exact head and tail on nonempty input. Each continued iteration shortens
the slice. A CR outside quotes therefore leaves the reader in mode 4 until the LF arrives or the record fails.

## Writing and reading back

The exact writer clause makes an empty row fail. Every other row has a unique output under `encode`.
The output of a one-field row containing zero bytes is a pair of quotes followed by CRLF.
The escape function doubles every quote, with no other payload changes.

The [recovery proof](csv_core/specs/Laws.antt) uses two inductions.

1. In quoted mode, scanning the escaped form of a field and any continuation has the same effect as
   appending the field to the current buffer and scanning just the continuation. An escaped quote traverses
   both the pending-quote and quoted modes.
2. Immediately after the closing quote, the encoded remaining fields followed by an arbitrary tail produce
   the completed row and exactly that tail. For no remaining fields the CRLF ends the scan. Otherwise the
   comma and opening quote lead back to the previous lemma.

The first field then gives `recover`. Instantiating the tail with the empty list gives `single`.
Both laws appear as writer postconditions. The [client](example/src/main.rt) proves that composing the
actual functions returns the original fields whenever the model produces a wire representation. It also
proves failure when the model has none.

## Review against RFC 4180 and csv-core

[Section 2](https://www.rfc-editor.org/rfc/rfc4180#section-2) describes text files.
This model adopts its structural rules for one record with a broader payload alphabet.

| Rule | Interpretation |
|:--|:--|
| 1 and 2 | CRLF between records, optional after the last one. The writer always includes it. |
| 3 | The caller decides whether the initial row is a header. |
| 4 | Commas separate fields. Spaces remain data. A final comma introduces an empty field under the ABNF. |
| 5 and 6 | A quote can only open at field start. Quoted data admits commas, CR and LF. |
| 7 | A pair of quotes inside a quoted field gives one literal quote. |
| TEXTDATA | Extended to other bytes, including NUL, without validating an encoding. |

Empty input means no record. CRLF alone represents one empty field. Record counts, equal column counts and
media types are outside the model. This mapping is a manual interpretation.

The Rust [reader](https://docs.rs/csv-core/0.1.13/csv_core/struct.Reader.html) accepts malformed
quoting and several line boundaries. It skips blank lines and can strip an initial UTF-8 BOM.
The comparison covers shared valid records and compares fields. In particular the Rust reader can report
completion after CR and consume the LF on the next call. The Rattle reader consumes the pair in one call.
The Rust [writer](https://docs.rs/csv-core/0.1.13/csv_core/struct.WriterBuilder.html) is configured with
CRLF and always-quote for the exact output comparison. Necessary quoting supplies additional reader inputs.

## Trust and resource limits

Only a normal Bazel build with exit status 0 on the pinned x86-64 Linux toolchain gives a verdict.
The guarantees depend on the AnTT checker, Rattle translation and standard library contracts, native code
generation, runtime and hardware. They assume sufficient address space, stack and memory. Rows and escaped
output can exhaust resources. No time, space or allocation bound follows.

The RFC mapping, Rust library, comparison programs, timings and unconfined example driver sit outside the
functional proof. No production or audit claim follows. See [SECURITY.md](SECURITY.md).
