---
cargo/criner-waste-report: minor (Removed)
---

Remove `Report::Crate`, `Report::CrateCollection`, `AggregateFileInfo`, `VersionInfo`, `AggregateVersionInfo`, `Dict`, `add_optional_aggregate`, the `result` module and `globset_from_patterns`. `Report::from_package` only ever returned `Report::Version`.
