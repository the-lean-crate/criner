---
cargo/criner-cli: minor (Added)
---

`criner mine <DB> --output <SQLITE> [--db-dump <TARBALL>] [--limit <N>] --contact <CONTACT>` ingests the crates.io db-dump, downloads each crate's latest version and writes the bytes of waste per crate into a sqlite file. It continues where it stopped, and `--contact` is sent in the User-Agent of every crates.io request, as crates.io asks.
