---
cargo/criner: patch (Added)
cargo/criner-cli: patch (Added)
---

`criner mine --time-limit-secs <N>` and `waste_db::Options::time_limit` stop measuring after that long. Crates in flight are left for the next run.
