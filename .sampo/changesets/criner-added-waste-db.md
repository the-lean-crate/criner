---
cargo/criner: minor (Added)
---

Add `waste_db::run` and `waste_db::Options`, which read the crates.io db-dump and write the waste of every crate's latest unyanked version into a sqlite file with a row per crate. A run continues where it stopped, skipping crates already measured by the same report version.
