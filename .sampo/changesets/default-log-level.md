---
cargo/criner-cli: patch (Fixed)
---

`criner` logs at `info` by default, as it printed nothing without `RUST_LOG`. `RUST_LOG` still overrides it.
