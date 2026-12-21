# Security

Keep this unaudited research software out of production. Report suspected vulnerabilities through
[private reporting](https://github.com/jiayaoqijia/csv-core-rattle/security/advisories/new).
Give the revision, compiler revision, affected contract and a small synthetic byte sequence.
Keep real customer rows, credentials and other private data out of reports and public issues.

Treat the input as untrusted. Limit record bytes, field count and allocation independently.
The reader allocates owned buffers and accepts arbitrary byte values. Embedded CRLF can span physical lines.
Handle rejection explicitly. A fallback parser may split or decode the same input differently.

CSV quoting preserves bytes. A spreadsheet can still interpret a cell as a formula. Pick a destination-specific
policy before exporting untrusted text. Escape control bytes before putting values in terminals or logs.
Consult the [proof boundary](SOUNDNESS.md) before relying on any guarantee.
