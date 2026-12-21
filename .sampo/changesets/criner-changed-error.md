---
cargo/criner: minor (Changed)
---

Make `Error` a `thiserror` enum with the new variants `Semver`, `UnknownKeyword`, `UnknownCategory`, `Path`, `Migrate`, `Join` and `ReqwestMiddleware`, and return an `Error` where data from the dump used to panic.
