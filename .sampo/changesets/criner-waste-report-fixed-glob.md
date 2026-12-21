---
cargo/criner-waste-report: minor (Fixed)
---

Escape file paths before using them as glob patterns, so brackets and backslashes in a path match only that file instead of producing an invalid glob that was skipped.
