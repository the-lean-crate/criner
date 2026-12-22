---
cargo/criner: patch (Added)
cargo/criner-cli: patch (Added)
---

`criner mine` downloads the db-dump from `--db-dump-url` unless `--db-dump` gives a tarball. It no longer reads a database that was ingested earlier without one.
