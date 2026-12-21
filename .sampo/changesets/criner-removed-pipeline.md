---
cargo/criner: minor (Removed)
---

Remove the mining pipeline, which `criner mine` no longer needs:

- `run`, with `run::blocking`, `run::non_blocking`, `run::StageRunSettings`, `run::GlobStageRunSettings` and `run::Interruptible`
- the stages that fetched the crates.io index, downloaded crates and processed them
- the HTML report generation
- the `prodash` re-export
