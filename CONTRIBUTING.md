# Contributing

For security problems, follow [SECURITY.md](SECURITY.md). Share only synthetic inputs.

1. Check the change against [RFC 4180 §2](https://www.rfc-editor.org/rfc/rfc4180#section-2)
   and the byte and delimiter choices in the [README](README.md#scope).
2. Add a differential case to the Rust generator or a strict rejection case to the test program.
3. Preserve the exact decoder, strict progress, writer bytes and suffix recovery contracts.
   Prove new transitions, including the effect on doubled quotes and the pending CR state.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux. Record the full build exit status
   and comparison count. A trial target gives no proof verdict.
5. For changes that affect timing, run both benchmark drivers on the same machine.

Use GPL-3.0-only for contributions. Credit any imported material and preserve its license notices.
