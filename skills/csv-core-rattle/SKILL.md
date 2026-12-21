---
name: csv-core-rattle
description: Read and write byte-oriented CSV records with csv-core-rattle or extend its checked model and proofs.
---

Read README.md and SOUNDNESS.md in the checkout. Use the pinned Rattle revision.
A sibling Bazel module can depend on `@csv_core_rattle//csv_core` after configuring its path.

Pass a whole record or a larger complete input to `csv_core::read_record`. Stop when the slice is empty.
On success keep the returned tail. A nonempty input returning None is malformed for this grammar.
Keep quoted CRLF inside fields and preserve spaces, empty fields and arbitrary bytes.
Use `csv_core::write_record` on a nonempty row for all-quoted, CRLF-terminated output.
Validate widths, encoding, resource budgets and downstream spreadsheet policy separately.
This is unaudited research software.

For changes, keep totality, exact rejection, decreasing input length, canonical output and suffix recovery.
Run the full README quickstart on x86-64 Linux and check the build status and comparison count.
