# Sources and licenses

The Rattle code, mathematical model, proofs and test drivers in this repository use GPL-3.0-only.
See [LICENSE](LICENSE).

- [csv-core 0.1.13](https://github.com/BurntSushi/rust-csv/tree/a0a3c9e4b493c216fb6d8284c9ac918444ba67f3/csv-core)
  by Andrew Gallant and contributors provides the reference implementation for tests and timings.
  Cargo downloads it separately. It is available under the MIT license or the Unlicense.
  See [COPYING](licenses/csv-core/COPYING), [LICENSE-MIT](licenses/csv-core/LICENSE-MIT)
  and [UNLICENSE](licenses/csv-core/UNLICENSE).
- [RFC 4180 §2](https://www.rfc-editor.org/rfc/rfc4180#section-2), by Y. Shafranovich,
  describes the field syntax and record boundaries. The model is written independently.
- [Rattle](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  supplies the compiler, proof checker and standard library via a separate checkout.

The comparison data is generated locally. No third-party dataset is included.
