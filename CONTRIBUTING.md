It's great to see you, and thanks for thinking about contributing!
Have you seen [issues that need your help][help-wanted]?

## Changesets

Releases use [sampo](https://github.com/bruits/sampo) changesets. Run `sampo add` and mark the affected packages like so

```md
---
cargo/criner: patch (Fixed)
---

Escape backslashes in file paths used as glob patterns
```

Merging the release pull request that sampo opens publishes the crates.

That's about it for now, and this guide will certainly be expanded as we learn more.

[help-wanted]: https://github.com/the-lean-crate/criner/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22
