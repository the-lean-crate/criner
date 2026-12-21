---
cargo/criner-waste-report: minor (Removed)
---

Remove the HTML report, which criner no longer renders:

- the `html` module, with `html::fix_to_wasted_files_aggregate` and `NO_EXT_MARKER`
- the `html` feature
- the `horrorshow`, `bytesize`, `humantime`, `dia-semver` and `lazy_static` dependencies
