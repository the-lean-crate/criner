# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.6.0 — 2026-12-23

### Added

- [4256465](https://github.com/the-lean-crate/criner/commit/425646506f93ea285b43ed7c0ed300b08532a1fb) `criner mine` downloads the db-dump from `--db-dump-url` unless `--db-dump` gives a tarball. It no longer reads a database that was ingested earlier without one. — Thanks @20jasper!
- [184f33c](https://github.com/the-lean-crate/criner/commit/184f33c5f2875c5b3e41a9df524002bbd7918fa4) `criner mine --time-limit-secs <N>` and `waste_db::Options::time_limit` stop measuring after that long. Crates in flight are left for the next run. — Thanks @20jasper!

### Removed

- [3887754](https://github.com/the-lean-crate/criner/commit/38877548dad4533e15008947196f591b56730fba) Make `crates_io::Client`, `crates_io::Config` and the `crates_io` module private. `DB_DUMP_URL` and `Url` are in `waste_db`. — Thanks @20jasper!
- [31731b0](https://github.com/the-lean-crate/criner/commit/31731b03083d3a384dffe3ddf37ca31cb61469d6) Remove unused `prodash` dependency — Thanks @20jasper!
- [8f9e462](https://github.com/the-lean-crate/criner/commit/8f9e462cfe88745c38edac3f35d5d3ab4efebbd1) Remove the `parking_lot` and `rmpv` dependencies, and the unused `futures-util` and `rusqlite` features. — Thanks @20jasper!

### Patch changes

- Updated dependencies: criner-waste-report@0.3.0

## 0.5.0 — 2026-12-21

### Removed

- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Remove the `migration` module, with `migration::migrate`, and the `migration` and `jwalk` features. — Thanks @20jasper!
- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Remove the mining pipeline, which `criner mine` no longer needs:
  
  - `run`, with `run::blocking`, `run::non_blocking`, `run::StageRunSettings`, `run::GlobStageRunSettings` and `run::Interruptible`
  - the stages that fetched the crates.io index, downloaded crates and processed them
  - the HTML report generation
  - the `prodash` re-export — Thanks @20jasper!
- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Remove 24 dependencies, among them `git2`, `crates-index-diff`, `gix-for-configuration`, `jwalk`, `horrorshow`, `async-io`, `async-executor`, `async-channel`, `async-compat`, `blocking`, `futures-lite`, `ctrlc`, `regex`, `toml`, `glob`, `hex`, `once_cell` and `lazy_static`. — Thanks @20jasper!
- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Remove the `export` module, with `export::run_blocking`. — Thanks @20jasper!
- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Remove `Error::send_msg`, `error::FormatDeadline` and these `Error` variants: `Bug`, `InvalidHeader`, `HttpStatus`, `DeadlineExceeded`, `Interrupted`, `Timeout`, `Git2`, `IndexDiffInit`, `IndexDiffChanges`, `FromUtf8`, `ParseInt`, `GlobSet`, `Horrorshow`, `SystemTime`, `StripPrefixError`, `GlobPattern`, `Glob` and `ChannelSendMessage`. — Thanks @20jasper!

### Added

- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Record crates for which crates.io has no file, so a later run does not ask for them again. — Thanks @20jasper!
- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Add `crates_io::Client` and `crates_io::Config`, a client that names its operator in the User-Agent and retries what may pass, honoring `Retry-After`. — Thanks @20jasper!
- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Log with `tracing`, so every line of a crate's run says which crate it is, with a progress line every 1000 crates that shows the rate and the time left. — Thanks @20jasper!
- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Ingest the db-dump's per-version monthly download counts, and accept its new users schema. — Thanks @20jasper!
- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Add `waste_db::run` and `waste_db::Options`, which read the crates.io db-dump and write the waste of every crate's latest unyanked version into a sqlite file with a row per crate. A run continues where it stopped, skipping crates already measured by the same report version. — Thanks @20jasper!

### Changed

- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Make `Error` a `thiserror` enum with the new variants `Semver`, `UnknownKeyword`, `UnknownCategory`, `Path`, `Migrate`, `Join` and `ReqwestMiddleware`, and return an `Error` where data from the dump used to panic. — Thanks @20jasper!
- [7b0cbd5](https://github.com/the-lean-crate/criner/commit/7b0cbd54d21934bb1e7c76ee76ee1ea4145255af) Use `flate2` instead of `libflate`, `semver` instead of `dia-semver`, `jiff` instead of `time` and `humantime`, `thiserror` instead of `quick-error` and `tracing` instead of `log`. — Thanks @20jasper!

### Patch changes

- Updated dependencies: criner-waste-report@0.2.0

## 0.4.1 (2026-06-19)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 6 commits contributed to the release over the course of 2 calendar days.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Adjusting changelogs prior to release of criner-waste-report v0.1.6, criner v0.4.1, criner-cli v0.4.1 ([`db54d53`](https://github.com/the-lean-crate/criner/commit/db54d53482352b00e7d91f697747974a72c2c350))
    - Adjusting changelogs prior to release of criner-waste-report v0.1.6, criner v0.4.1, criner-cli v0.4.1 ([`c596a3a`](https://github.com/the-lean-crate/criner/commit/c596a3a7b4d1fd8dfbf1ea0eebd30f8da8dc32ba))
    - Merge pull request #13 from the-lean-crate/updates ([`d6fc9f3`](https://github.com/the-lean-crate/criner/commit/d6fc9f3f2256e0eaf67aacb4cec3c6130b8f5af8))
    - Clarify how the `gix` dependency is currently used. ([`4d8ea78`](https://github.com/the-lean-crate/criner/commit/4d8ea78a4cbf17d8444fece191318ba83bd6f6d2))
    - Clean up clippy lints after dependency upgrade ([`653b2b8`](https://github.com/the-lean-crate/criner/commit/653b2b81d5d870839432ff6f3efbf0be58012b77))
    - Upgrade workspace to Rust 2024 and latest deps ([`f5dd04b`](https://github.com/the-lean-crate/criner/commit/f5dd04beba9e38f40b739989b91e353c99fee057))
</details>

## 0.4.0 (2024-10-17)

### Chore (BREAKING)

 - <csr-id-081cc14b90e4718ef45190cff1239a9ff5f9a1e7/> upgrade gix-related dependencies

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 3 commits contributed to the release.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release criner v0.4.0, criner-cli v0.4.0, safety bump criner-cli v0.4.0 ([`a075e73`](https://github.com/the-lean-crate/criner/commit/a075e734dede8e1de5fe1652ec86f42da0162c41))
    - Merge branch 'upgrades' ([`cf7fe54`](https://github.com/the-lean-crate/criner/commit/cf7fe541d7a40c21f06c1e256d8f1072439c27d9))
    - Upgrade gix-related dependencies ([`081cc14`](https://github.com/the-lean-crate/criner/commit/081cc14b90e4718ef45190cff1239a9ff5f9a1e7))
</details>

## 0.3.1 (2023-03-16)

A maintenance release without user-facing changes.

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 59 commits contributed to the release.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Thanks Clippy

<csr-read-only-do-not-edit/>

[Clippy](https://github.com/rust-lang/rust-clippy) helped 6 times to make code idiomatic. 

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Release criner-waste-report v0.1.5, criner v0.3.1, criner-cli v0.3.1 ([`e0cd0e1`](https://github.com/the-lean-crate/criner/commit/e0cd0e1c7937477c466d46e4fd571ddfd15fb4d7))
    - Update chnagelogs prior to release ([`2faff3e`](https://github.com/the-lean-crate/criner/commit/2faff3e850634f6dcaaef843b041c7129d84b1d7))
    - Upgrade `toml` in `criner-waste-report` ([`7be638b`](https://github.com/the-lean-crate/criner/commit/7be638bab4c6c7d7c2f753470d09d77ac9bc5ed2))
    - Upgrade `toml` ([`a4291f9`](https://github.com/the-lean-crate/criner/commit/a4291f916fb228d53c355e30f2347f685d0c42f2))
    - Cargo fmt ([`94b7095`](https://github.com/the-lean-crate/criner/commit/94b70957b3aa2010a8231fbe56fa6012a84b3818))
    - Upgrade `git2`, `crates-index-diff` and `prodash`. ([`09fb11f`](https://github.com/the-lean-crate/criner/commit/09fb11f4077b8426aadc139fe8d72dfdf6d65bbe))
    - Upgrade dia-semver ([`2e3ab36`](https://github.com/the-lean-crate/criner/commit/2e3ab36a2360ecbf50abfae20c6a25ba7889ca52))
    - Fix build ([`d5f8aed`](https://github.com/the-lean-crate/criner/commit/d5f8aedd25b33b2b379ef6ca4569d02865552d51))
    - Git2 needs to push, so enable default features ([`15e1fd3`](https://github.com/the-lean-crate/criner/commit/15e1fd315b1a1accaafacd56fd4b56dc7d8c29f9))
    - Merge branch 'upgrade-index-diff' ([`85e0ca1`](https://github.com/the-lean-crate/criner/commit/85e0ca1b4c9e8abefc450fca89e1f6d8b5c9d17e))
    - Update to latest version of `crates-index-diff` ([`d81c0ca`](https://github.com/the-lean-crate/criner/commit/d81c0ca74d966c9693aaa6a9e69eae564c5117a9))
    - Add a flag to skip downloading the database entirely ([`c8908bf`](https://github.com/the-lean-crate/criner/commit/c8908bf5356626e4cfd0f0a7ddd24cd9b6f96e09))
    - Fetch with gitoxide ([`b8ca847`](https://github.com/the-lean-crate/criner/commit/b8ca847c47b13d2c80455071d82b462b00a2167d))
    - Upgrade crates-index-diff thus far ([`44463f3`](https://github.com/the-lean-crate/criner/commit/44463f375c257b89a1ca72bfa18b7d9c4098813e))
    - Upgrade to crates-index-diff 11 (from 9) ([`ec18d7a`](https://github.com/the-lean-crate/criner/commit/ec18d7a2b06244e36699fd585fc81fc8a1135e57))
    - Thanks clippy ([`459cc26`](https://github.com/the-lean-crate/criner/commit/459cc26ef2bf0da1c74c807dc355db7ac3497a6a))
    - Upgrade rusqlite ([`14c6a7e`](https://github.com/the-lean-crate/criner/commit/14c6a7e9921a99ecd1ed902721c4715422fce149))
    - Avoid deprecration warning ([`365ca27`](https://github.com/the-lean-crate/criner/commit/365ca27f7945c4c4efd7564d90f01c41798384c7))
    - More gracefully handle real-world corner case ([`a4fcdec`](https://github.com/the-lean-crate/criner/commit/a4fcdecbf3f74ef09eb8aa70a2a7dcb6321a6eca))
    - Thanks clippy ([`342945d`](https://github.com/the-lean-crate/criner/commit/342945d095e425ca10427d6fea751f41129d2488))
    - Upgrade to prodash 19 ([`e44f498`](https://github.com/the-lean-crate/criner/commit/e44f498d990b1813e16712d4c8b909c45d9f7c7b))
    - Upgrade dependencies ([`c7017b3`](https://github.com/the-lean-crate/criner/commit/c7017b3ac6e52464a4574f3b7b6c49ac02761c84))
    - Upgrade to prodash 18 ([`8fcf507`](https://github.com/the-lean-crate/criner/commit/8fcf5072ce05ff49692146ab3e7c285e1b5f3323))
    - Upgrade to rmp-serde 1.0 ([`b6b1109`](https://github.com/the-lean-crate/criner/commit/b6b1109e8feb220bdc9ddd834182cb2734a1394f))
    - Upgrade to prodash 17 ([`0cbd562`](https://github.com/the-lean-crate/criner/commit/0cbd562c5bb19b660dbd7f55bf2c6a7d533185f9))
    - Try to restore 'running()' state a little more ([`645dd3b`](https://github.com/the-lean-crate/criner/commit/645dd3bb74774b44d573bef2026e4ca5da2f9e6c))
    - Upgrade to latest version of prodash ([`68ec5ad`](https://github.com/the-lean-crate/criner/commit/68ec5ad5baba479e353aabd0de94d024587c12f6))
    - Save an invocation of SystemTime::now() ([`e780d47`](https://github.com/the-lean-crate/criner/commit/e780d4712f397109342b87e199e5bb9bc6e016f1))
    - Skip sub-second parsing as it now doesn't seem to work. ([`cde7b23`](https://github.com/the-lean-crate/criner/commit/cde7b237d379e872399789a1efa7d295da428514))
    - Fix all of the time::format descriptions to v0.3 ([`25a6416`](https://github.com/the-lean-crate/criner/commit/25a64167c340b61a8f25db79293f910bf452b744))
    - Upgrade to latest time/prodash at the loss of local time support ([`1100c83`](https://github.com/the-lean-crate/criner/commit/1100c830a8a9bf21c60d8e65f19953e71fa752ef))
    - Upgrade rusqlite ([`8bce357`](https://github.com/the-lean-crate/criner/commit/8bce357c59668ff248c65cb74bd6a54fb72c1295))
    - Update changelogs with `cargo changelog` ([`e80897e`](https://github.com/the-lean-crate/criner/commit/e80897e265ab4d5af7e095a106516bc701c3f315))
    - Much more stable progress bars… ([`38e3f28`](https://github.com/the-lean-crate/criner/commit/38e3f2848678557977c3bd8f2e75c68ebd3225cc))
    - Dependency upgrade ([`6089587`](https://github.com/the-lean-crate/criner/commit/6089587fd23645ba16590eb639cbcd9eae7228d1))
    - Dependency update; upgrade ([`d15e4e7`](https://github.com/the-lean-crate/criner/commit/d15e4e7f537338a4a9c0b90bb4fa7c6cc6f099b4))
    - Use the static endpoint for downloading crates to load crates.io less ([`7d1ef17`](https://github.com/the-lean-crate/criner/commit/7d1ef1795669c6154523085952d6aac8be6fb475))
    - Thanks clippy ([`dc3b15e`](https://github.com/the-lean-crate/criner/commit/dc3b15e4f0ccf72ab0e1ff973784edcacbdb0980))
    - Fix deprecation warnings ([`8a3b978`](https://github.com/the-lean-crate/criner/commit/8a3b978fa53a26cb754881eb933001ebb5ed0e26))
    - Thanks clippy ([`07c6594`](https://github.com/the-lean-crate/criner/commit/07c659410f252631f982dda39b4003f3c75da33c))
    - Dependency upgrade ([`2f8c330`](https://github.com/the-lean-crate/criner/commit/2f8c3308dbbc28792471a24fbd0d0e544875de4b))
    - Thanks clippy ([`dbfd426`](https://github.com/the-lean-crate/criner/commit/dbfd42691997c526d6851976c820d5ce22180524))
    - Update dependencies ([`9b5d81b`](https://github.com/the-lean-crate/criner/commit/9b5d81bde4b2b4ea63402e8c980e9d08292b448f))
    - Compatibility with latest database dump (remove version_authors) ([`772df0b`](https://github.com/the-lean-crate/criner/commit/772df0b5dbc8bb278943e4431954caef12d47201))
    - Push the waste report to 'main' ([`c144da8`](https://github.com/the-lean-crate/criner/commit/c144da8930bc26c05610df61a54f8f5dd28aeffb))
    - Update to prodash 13 ([`702b3bc`](https://github.com/the-lean-crate/criner/commit/702b3bcd3884d414b9e3c1df3b99c702693c254e))
    - Fix Rust 1.51 build warnings ([`fd4a0b7`](https://github.com/the-lean-crate/criner/commit/fd4a0b79a2925b29da30097230253579705bc1b5))
    - Thanks clippy ([`b4fb778`](https://github.com/the-lean-crate/criner/commit/b4fb7783d67f9605ff0f97d299e075a2df3bc5fb))
    - A little less futures-util ([`17517c4`](https://github.com/the-lean-crate/criner/commit/17517c4a3d85ef7ef0d4dca939056b883d2b859c))
    - Cleanup ([`6b52caf`](https://github.com/the-lean-crate/criner/commit/6b52cafa2566fd3e8183e9cbef3f51bd77512c40))
    - Use new spawning mechanism ([`57d9c02`](https://github.com/the-lean-crate/criner/commit/57d9c0292dc08b68975191a10d947b66ebcfa38e))
    - With tokio support (for now just 0.22) ([`2c39ec2`](https://github.com/the-lean-crate/criner/commit/2c39ec22a31d4bf1920d779e71bbc0968794c927))
    - First step towards using smol 1 ecosystem functionality ([`1784275`](https://github.com/the-lean-crate/criner/commit/178427575c8d4e22903284eb8b0434d19e913046))
    - Revert "upgrade to tokio 1.0" ([`74588ba`](https://github.com/the-lean-crate/criner/commit/74588ba428316c9943dc4effde4880a145fb50a5))
    - Upgrade to tokio 1.0 ([`c6153b5`](https://github.com/the-lean-crate/criner/commit/c6153b5d2bed881b92dfe6b945428594644b9552))
    - Upgrade to prodash 12; ([`55968e7`](https://github.com/the-lean-crate/criner/commit/55968e726c3eb231f15af33846f16b30ed961a25))
    - Dependency upgrade ([`c583f50`](https://github.com/the-lean-crate/criner/commit/c583f50ff3e8db1f81309778d06980cae5047fb5))
    - Cargo clippy ([`d285e06`](https://github.com/the-lean-crate/criner/commit/d285e0609eb699bfb164d584ca44a99dbe2c8d71))
    - Upgrade to prodash 11 (with tui 13 and crossterm 18) ([`268e829`](https://github.com/the-lean-crate/criner/commit/268e829ec8f85573439173334b6b1c6459a552b2))
</details>

## v0.3.0 (2020-11-02)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 24 commits contributed to the release over the course of 122 calendar days.
 - 139 days passed between releases.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Bump criner minor version ([`4744aa2`](https://github.com/the-lean-crate/criner/commit/4744aa288e408d7e5d063b8b91009d72a9c1bb68))
    - Some expectations don't always hold ([`58c703f`](https://github.com/the-lean-crate/criner/commit/58c703ff5e5d9fafb70c3972ffd06f5cea2e121c))
    - Upgrade to prodash 10 ([`72cccf7`](https://github.com/the-lean-crate/criner/commit/72cccf77a5e228fdbbe7ee60c75f1db5f3ad1a37))
    - Upgrade async-io to 1.0 ([`a47eaa2`](https://github.com/the-lean-crate/criner/commit/a47eaa28ac6d974b277454b344a6f5095a7e04f1))
    - Upgrade to rusqlite 0.24 ([`b9cd9b8`](https://github.com/the-lean-crate/criner/commit/b9cd9b8a49ac421a8afd9e284770a1c5d3eb0382))
    - Upgrade to quick-error 2 ([`1da8309`](https://github.com/the-lean-crate/criner/commit/1da8309a6ac8287d7e3a3801539501d6f0eb2dca))
    - Refactor ([`710d48d`](https://github.com/the-lean-crate/criner/commit/710d48dd8c4596413483f1efc0dccddfefca90cf))
    - Upgrade futures-lite and blocking ([`c01174e`](https://github.com/the-lean-crate/criner/commit/c01174ec4aeb05f02cc5d803776b8d2e1ff5858b))
    - Replace structopt with Clap 3 ([`c2313b3`](https://github.com/the-lean-crate/criner/commit/c2313b3601e8a848ae68f42301a3f113bdd807af))
    - Dependency update ([`d6da6ab`](https://github.com/the-lean-crate/criner/commit/d6da6ab5ef762e29c2eb15a176bc804ed6e7be61))
    - Allow interrupt request sending to fail - for no_TUI environments ([`e886001`](https://github.com/the-lean-crate/criner/commit/e8860014b9d0306ae59a88cf303e34d63842af26))
    - Better error messages if sending fails ([`93734d5`](https://github.com/the-lean-crate/criner/commit/93734d51bf3185c5c9c235fbf3ccc80a587950f2))
    - It seems now it wants two threads to not freeze the GUI ([`175184a`](https://github.com/the-lean-crate/criner/commit/175184ad78ad3bbaece70f8acb7c7bbde9cd7d61))
    - Only use rt-threaded, seems enough to run reqwest ([`2e355f8`](https://github.com/the-lean-crate/criner/commit/2e355f852c8942b54fba64dea04011364b5a2646))
    - Switch to smol 0.3 ([`f600f16`](https://github.com/the-lean-crate/criner/commit/f600f1614838c95ac841562b0e59cb67b2a99766))
    - Revert "Try to replace smol with async-executor - fail" ([`5bdb8da`](https://github.com/the-lean-crate/criner/commit/5bdb8da6dbf764eaf6c686c430d35c8a315d07f1))
    - Try to replace smol with async-executor - fail ([`551e548`](https://github.com/the-lean-crate/criner/commit/551e5481e77b0f10ec552b33bf61a44eefa090b7))
    - Refactor ([`36551ad`](https://github.com/the-lean-crate/criner/commit/36551ad09cd9f51b404063dac9c5f9e5ffee2577))
    - Finally implement threading using 'blocking' crate correctly. ([`1ae0019`](https://github.com/the-lean-crate/criner/commit/1ae00199ae792dbaaa079fb5a5140ae96006e31a))
    - It compiles, but without support for fetching due to git2 ([`666bfd8`](https://github.com/the-lean-crate/criner/commit/666bfd80882e3459226a646d99af9324e5c28db9))
    - Allow for more screenspace via rustfmt config file ([`50dcbac`](https://github.com/the-lean-crate/criner/commit/50dcbac5a4c629dbd292c5b57e222a171299d985))
    - Upgrade to prodash 7.0 ([`83d8029`](https://github.com/the-lean-crate/criner/commit/83d8029d782e7d3a6780f66d7383c83c95df3c26))
    - Update to prodash to 6.0 ([`ad4b11f`](https://github.com/the-lean-crate/criner/commit/ad4b11f0ab063e999f45543246d2ad01b9d59cb9))
    - Manually update dependencies, except for jwalk ([`1ca4485`](https://github.com/the-lean-crate/criner/commit/1ca4485da83cb2afa1a5cd844eb8309058b216d1))
</details>

## v0.1.4 (2020-07-25)

## v0.2.0 (2020-06-16)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 32 commits contributed to the release over the course of 61 calendar days.
 - 64 days passed between releases.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Update dependencies and bump version for re-release ([`b6628a0`](https://github.com/the-lean-crate/criner/commit/b6628a0f6c7ead95130d77eeadfe4ea6be87905b))
    - Update all + cargo diet ([`aa1a31e`](https://github.com/the-lean-crate/criner/commit/aa1a31e0ddea775f1c189645af0bf09ce8fa44b5))
    - Refactor ([`a794d02`](https://github.com/the-lean-crate/criner/commit/a794d020e2d403379edd5956666bd8113266cc1d))
    - Make use of new criner-waste-report crate within criner ([`acc520e`](https://github.com/the-lean-crate/criner/commit/acc520e065f4969024bf0ce4d5d4e5acb5bd8b33))
    - Criner-waste-report is now a standalone crate ([`1033253`](https://github.com/the-lean-crate/criner/commit/1033253a8002c0749c29ba0359cf77a382e55b78))
    - Full decoupling of the waste reporting engine ([`63bbe2b`](https://github.com/the-lean-crate/criner/commit/63bbe2b160fc471e10bc41f534875db2811c97ac))
    - Read TarPackages in unit-tests instead of TaskResult to decouple from criner ([`d0d2a0f`](https://github.com/the-lean-crate/criner/commit/d0d2a0f27712cafcd18fdf8a915ef1646e4e64a3))
    - First refactor to split waste report into own crate ([`700cec1`](https://github.com/the-lean-crate/criner/commit/700cec1eb8a95c82d10d8048e36936dd0469e0bb))
    - Fix build - looks like features don't/do leak somehow (futures::io) ([`946a848`](https://github.com/the-lean-crate/criner/commit/946a848b1a357b67278be324b7dbeea1cbd11a64))
    - The trick is to really use 'write_all()' ([`15e1e7e`](https://github.com/the-lean-crate/criner/commit/15e1e7e0d3e41b2e1fff5bbcfc1a00f52d82e2a2))
    - Avoid using smol::Writer for now to fix issue with partially written files ([`ac43b73`](https://github.com/the-lean-crate/criner/commit/ac43b731db7c455140124fb03c8d94e7c00613e2))
    - Remove smol::Task::blocking(…).detach() workaround thanks to smol fix ([`01a91f9`](https://github.com/the-lean-crate/criner/commit/01a91f95b77746f4993745f0d04b0e4b8d7d2b15))
    - Drop processors sender to allow receiver to abort ([`e31a9c2`](https://github.com/the-lean-crate/criner/commit/e31a9c230de6845b2a4565cf64ec762317eea797))
    - One step closer to the previous implementation. It's still wonky… ([`c920c4e`](https://github.com/the-lean-crate/criner/commit/c920c4e94a706226a0cd55af7a974ff405d9d406))
    - Add interrupt support to allow termination without a broken terminal ([`f414cee`](https://github.com/the-lean-crate/criner/commit/f414ceec755ea1e384d920401daf6412c7e54e99))
    - Temporary fix for blocking cpu processors ([`bd8be26`](https://github.com/the-lean-crate/criner/commit/bd8be2657af73c3deb615c317b876cbadaff4651))
    - Remove 'simple' function processor with a channel ([`94cdeb1`](https://github.com/the-lean-crate/criner/commit/94cdeb14577a2daf1f49bc1010c7a90352c08c4a))
    - This seems to fix the issue of it not respecting the deadline anymor ([`e173e78`](https://github.com/the-lean-crate/criner/commit/e173e78e3d9bd10d365ea3e2a248a3241bc739f6))
    - Fix hanging issue - it seems that something was blocking there ([`4ecdbbd`](https://github.com/the-lean-crate/criner/commit/4ecdbbdd7e7eed629a56764b85eb53357cb8981f))
    - Remove flume dependency, and prefer async channels over blocking ones ([`ced8cf2`](https://github.com/the-lean-crate/criner/commit/ced8cf293ac5e5d68e6553d7f1b6cea2bd08ac70))
    - Remove dependency to futures in favor of futures-util ([`aedead3`](https://github.com/the-lean-crate/criner/commit/aedead3b70a37ed4ec75412d21a45190f4ee60bb))
    - Remove futures-timer dependency in favor of smol ([`e8e559b`](https://github.com/the-lean-crate/criner/commit/e8e559bca96d62c58de54a2af754208af6206d5c))
    - Remove the extra futures threadpool entirely ([`367a27d`](https://github.com/the-lean-crate/criner/commit/367a27dd3c177d7dc73c43a343a37d0514ff3e74))
    - Remove all uses of async-std, yeah! ([`935b8ef`](https://github.com/the-lean-crate/criner/commit/935b8efbececcb20333c08d587d3881abc5ee0b7))
    - Substituting async_std with smol::blocking bring control back and… ([`f44f15f`](https://github.com/the-lean-crate/criner/commit/f44f15f45044cf9a72ca02b7e5585cb622372a59))
    - Use piper wherever an async_std channel was used before ([`8728fa2`](https://github.com/the-lean-crate/criner/commit/8728fa2b5e410d7bc098534f14920aa77dcd428b))
    - Start using piper for channels, instead of async std ([`8258d27`](https://github.com/the-lean-crate/criner/commit/8258d279b29ecf18b80ee7ed1783732c0af1a9b9))
    - Remove explicit use of tokio ([`cd37b43`](https://github.com/the-lean-crate/criner/commit/cd37b43b4e0f9a1e958838e594143b7d4c80fffc))
    - Remove need for tokio from db download ([`dd2f2d3`](https://github.com/the-lean-crate/criner/commit/dd2f2d3865470b0c65504d5c53a5a1c704cd2366))
    - Don't use tokio-fs, in favor of async-fs ([`76e065c`](https://github.com/the-lean-crate/criner/commit/76e065cbf9330bf707bac6dee118d1e8f9608e3b))
    - See if trimming lines for git sideband fixes drawing; dependency update ([`94b3b63`](https://github.com/the-lean-crate/criner/commit/94b3b6392d179a6efb114ea797a77ad854bfcead))
    - Make git message more precise ([`dcb79f7`](https://github.com/the-lean-crate/criner/commit/dcb79f7db86852d294518f53a2a570a113c8aac4))
</details>

## v0.1.3 (2020-05-28)

## v0.1.2 (2020-04-12)

<csr-id-8fcc628243e06527104e0d717a3f1f4e214f3fc3/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 150 commits contributed to the release over the course of 23 calendar days.
 - 23 days passed between releases.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Bump criner patch level; prepare for intermediate release ([`50e1b7a`](https://github.com/the-lean-crate/criner/commit/50e1b7a34849ba463a61569a533f8c9cd6ced66e))
    - Add badges and support for binary releases ([`afd6e14`](https://github.com/the-lean-crate/criner/commit/afd6e14ed55d6e56034a8714f6eaac633ac33d95))
    - Support even more retry-attempts ([`a30b9d0`](https://github.com/the-lean-crate/criner/commit/a30b9d0c35afd869156cf69ab9445f79aa222b25))
    - Remove travis badge, add github actions badge ([`317e121`](https://github.com/the-lean-crate/criner/commit/317e121d367148e89226c64e373141f3da1d334c))
    - Replace travis badge with github actions ([`92890d9`](https://github.com/the-lean-crate/criner/commit/92890d95946ece69867cf81d58b5c23c4bac6755))
    - Assure crates-index-diff doesn't fail when no initial clone exists ([`8fb10f2`](https://github.com/the-lean-crate/criner/commit/8fb10f2d466185e8bd3283a06dc1b23a04b93f36))
    - More efficient drawing on idle, putting CPU usage to half or a third. ([`5b34d88`](https://github.com/the-lean-crate/criner/commit/5b34d88fad62cbf58cecf713374579dcfb047ac3))
    - More aggressive connection timeouts… ([`e11f7e1`](https://github.com/the-lean-crate/criner/commit/e11f7e1a67d72286ebb12d6feb6b23cffe0cfaa7))
    - Update dependencies ([`31facf4`](https://github.com/the-lean-crate/criner/commit/31facf4d23365ca037907f740533261b039b639d))
    - Cargo clippy; allow unneeded field patterns ([`90280ff`](https://github.com/the-lean-crate/criner/commit/90280ff1e0ab6042ba61344603fe5271eb328e0a))
    - Refactor ([`1ce6989`](https://github.com/the-lean-crate/criner/commit/1ce69890129646c754500301b4bbc24d8138d19f))
    - Fix issue with 'empty' keywords and categories by not moving out of the map :D ([`621a20d`](https://github.com/the-lean-crate/criner/commit/621a20de72b2324e058bd45dbad1efc605305c2d))
    - Store the task key verbatim during export instead of assuming a format ([`97f7f54`](https://github.com/the-lean-crate/criner/commit/97f7f54e079dd050e7e90bac405377ccd1fd82e4))
    - Fix crash during export due to task being differently formatted ([`f76b1a7`](https://github.com/the-lean-crate/criner/commit/f76b1a72c0dbf7a2573f4688303c3e8049e5f170))
    - Export everything once again ([`3831bc3`](https://github.com/the-lean-crate/criner/commit/3831bc3319dcb9270cc8f0c897b29fc6e2895d28))
    - Also export crates.io versions in full ([`934d05d`](https://github.com/the-lean-crate/criner/commit/934d05d498b87f5c84027a3e16fb64951843b780))
    - Also export keywords and categories - they seem to be garbage though ([`52ad0a0`](https://github.com/the-lean-crate/criner/commit/52ad0a00ba4976fa27e8abf9ccd91ba9458cdc59))
    - Use the 'json' type whenever we serialize as json ([`bac5ed0`](https://github.com/the-lean-crate/criner/commit/bac5ed0bd66eaa5719b2251323e21a620bd2c9ac))
    - Add owners as json ([`5cf7632`](https://github.com/the-lean-crate/criner/commit/5cf763274f25ca6eeb0ac26ba5d36340a3e709c7))
    - Properly store and link crated_by field of crate ([`8f6aed5`](https://github.com/the-lean-crate/criner/commit/8f6aed5e18f008a797930986f29dcbeb26ed2505))
    - First export of db-dump crates, with deduplicated actors ([`47c0960`](https://github.com/the-lean-crate/criner/commit/47c0960ef203283ec972eea4633b148160ebd7df))
    - First beginning of setting up crates-io crate for export ([`1d75e90`](https://github.com/the-lean-crate/criner/commit/1d75e900ba9415ad7bff69146448546706383d90))
    - Frame for exporting the new dbdump meta-data ([`4451bb7`](https://github.com/the-lean-crate/criner/commit/4451bb7d5d9721a500cdeb3339e4aba3db49bbc5))
    - Clear old database dumps; shorten their name ([`1322776`](https://github.com/the-lean-crate/criner/commit/132277693aa0dcb3d9224201cbd586dd8b88afe8))
    - Adjust progress ([`158205a`](https://github.com/the-lean-crate/criner/commit/158205af6afe74524b7766f19cfb4991b2b4230b))
    - Store unified db-dump crates in database ([`53f26c4`](https://github.com/the-lean-crate/criner/commit/53f26c4a6fd0b2b6b95436492baf558d103d7f5c))
    - Prepare for actually storing crates ([`16ebc8a`](https://github.com/the-lean-crate/criner/commit/16ebc8a2bf9fa6521bc77daac96ad009b3fddb4f))
    - Assign crate owners ([`807c6f6`](https://github.com/the-lean-crate/criner/commit/807c6f6a5105a21b4e3cfc38147ce3350f991162))
    - Add categories to crates ([`15b7abe`](https://github.com/the-lean-crate/criner/commit/15b7abed2df31010a53b06972218772251242936))
    - Merge crate keywords back ([`21de6bb`](https://github.com/the-lean-crate/criner/commit/21de6bbc30ca61a8ccd0791d773a52d88fb08a8f))
    - Assign versions to crates (and sort them) ([`deed372`](https://github.com/the-lean-crate/criner/commit/deed372cad3b19c5a973e04e91a04f00df335bc7))
    - Add crates conversion, the final step, phase 1 ([`9419e51`](https://github.com/the-lean-crate/criner/commit/9419e5154ad7b261fb1a9213b36a8ff9e41b89a0))
    - Now versions seem to be handled correctly ([`edb73fc`](https://github.com/the-lean-crate/criner/commit/edb73fced756590bb5a105c5b2c27690a07e8bfc))
    - Fix Person parsing - persons can actually be empty ([`62e09bd`](https://github.com/the-lean-crate/criner/commit/62e09bdbdb771cf4b6a2336d5d876b88e317c8f9))
    - Parse versions with everything belonging to them ([`abb7338`](https://github.com/the-lean-crate/criner/commit/abb7338fbcacca652c19e13eca43fae94d7ff1d4))
    - Convert versions including actors in published_by field ([`cec3204`](https://github.com/the-lean-crate/criner/commit/cec3204d5008436d09e3051073a36bb002a4a184))
    - Add dta types for version ([`1f2b55f`](https://github.com/the-lean-crate/criner/commit/1f2b55faa03004a9c97f0de8b0bf9a8180b867f6))
    - Compute Actors to be later stored in Crates ([`47a61e3`](https://github.com/the-lean-crate/criner/commit/47a61e379f6a37942bf36a5ca3164fa3c90edcf1))
    - Refactor ([`f69a497`](https://github.com/the-lean-crate/criner/commit/f69a497efa7e762168711b297b36dd6682917fe7))
    - Fix decoding ([`1749fbf`](https://github.com/the-lean-crate/criner/commit/1749fbfcd3064c54085c543b62d66b2a089b6edd))
    - Add decoding for vector-based types ([`2e7219d`](https://github.com/the-lean-crate/criner/commit/2e7219db822579ed80d7f2461e56222d183c91c5))
    - Better progress message ([`d5174fe`](https://github.com/the-lean-crate/criner/commit/d5174fe037016c41244cdb5e805b23d16b0a8cf2))
    - Parse everything without intermediate buffer ([`4e28a41`](https://github.com/the-lean-crate/criner/commit/4e28a411484b99cefae613e050172426a7785d9f))
    - Also decode crates - peak memory is 450MB ([`be33a1b`](https://github.com/the-lean-crate/criner/commit/be33a1b8fb060fd40a9f8ecce34eef28007bf96f))
    - GitHub IDs are -1 one in two cases, so have to accommodate for that ([`23d4400`](https://github.com/the-lean-crate/criner/commit/23d4400d656f3477e83f8c50dde2399aaa8faaeb))
    - Parse users and teams ([`0f0224b`](https://github.com/the-lean-crate/criner/commit/0f0224bf0daac5cd865b87d81dab823010384ecd))
    - More strongly typed version features ([`ef0d2c0`](https://github.com/the-lean-crate/criner/commit/ef0d2c08eb273470916b4578fd3a9390f4b6166e))
    - It can actually parse everything thus far with about 415MB footprint… ([`16ce449`](https://github.com/the-lean-crate/criner/commit/16ce44900e3dd60403f25030f5800489d1e536fb))
    - Probably fix feature deserialization ([`03b5f4a`](https://github.com/the-lean-crate/criner/commit/03b5f4a73e7581863174b7a5308c2c55e8330b78))
    - Parse keywords ([`a2aee4a`](https://github.com/the-lean-crate/criner/commit/a2aee4ab00d42c750522763cb6ef78d8fdb3ed79))
    - Fully decode versions ([`9ab0b6e`](https://github.com/the-lean-crate/criner/commit/9ab0b6e358f49e1aef776f700b87f1b6647a43ea))
    - Release initial memory after parsing ([`fad7b03`](https://github.com/the-lean-crate/criner/commit/fad7b03d2d36715c4630194de70f2dd8662f8472))
    - Refactor ([`0e23eef`](https://github.com/the-lean-crate/criner/commit/0e23eef4249faff9c451ed9affb89becf367eb80))
    - Can't share memory with csv unfortunately, but let's start and see how it goes ([`74be476`](https://github.com/the-lean-crate/criner/commit/74be476720d984b5275c34b00e3d00091bac01df))
    - It looks like csv really wants to be buffered, thus we need to own values ([`58fa452`](https://github.com/the-lean-crate/criner/commit/58fa452dddb8bba5594b5ac8f68ecfcf12413e32))
    - Add data types for aggregated intermediate data ([`9952266`](https://github.com/the-lean-crate/criner/commit/9952266dace930ced0cec90675828014bb7256dc))
    - Update to latest prodash ([`ef98469`](https://github.com/the-lean-crate/criner/commit/ef984699d6888dfce799f85fc66dcea6377f5873))
    - Extract csv files into memory to prepare for processing ([`022eeff`](https://github.com/the-lean-crate/criner/commit/022eeffed2773a2be4ba35d154297b416df13055))
    - Allow the extraction to commence when the download is completed. ([`2d7c0ab`](https://github.com/the-lean-crate/criner/commit/2d7c0abd589a381369baabc35057de63909618e8))
    - Db-dump 'can we start download' now handles InProgress correctly ([`9b9671f`](https://github.com/the-lean-crate/criner/commit/9b9671f2635da3c21ff1a281db7ef6629e71486c))
    - Don't spawn db-dump download tasks unless we can do so ([`d43f580`](https://github.com/the-lean-crate/criner/commit/d43f5800500078724e545700b824f2d70d35ee8d))
    - Bump prodash version for nicer display ([`325bdc8`](https://github.com/the-lean-crate/criner/commit/325bdc81e83886ede4222509eba44b12155cf173))
    - Refactor ([`5e69aba`](https://github.com/the-lean-crate/criner/commit/5e69aba437339bb0f890bf14b20744271207b465))
    - Handle HTTP 416 gracefully in case of double-scheduling… ([`1608ed6`](https://github.com/the-lean-crate/criner/commit/1608ed66c31122805d3f846868f80014204aae3f))
    - Less waiting for SQLITE is probably more… ([`93f0277`](https://github.com/the-lean-crate/criner/commit/93f027734553ac6e153107dd6d36329af56a3557))
    - Update dependencies ([`fe575f8`](https://github.com/the-lean-crate/criner/commit/fe575f894763c10c65c92e59df34667b37c17a7e))
    - Clippy ([`ee36740`](https://github.com/the-lean-crate/criner/commit/ee36740dc0e91b2097ed74b9ec0946a2c372298b))
    - Now db dumps should be downloaded automatically ([`d9140e4`](https://github.com/the-lean-crate/criner/commit/d9140e40209e3235f4f4574498d677bc7e3a637d))
    - Refactor ([`3943553`](https://github.com/the-lean-crate/criner/commit/394355344858e859bcf983cb730d2f843c76939c))
    - Parameterize the return value ([`914d339`](https://github.com/the-lean-crate/criner/commit/914d339e8842ed13e3f817f384787084b5ee4949))
    - First step to generalizing the download agent to be able to trigger any next operation ([`415b749`](https://github.com/the-lean-crate/criner/commit/415b7498b7ddc59159fc3a4deadba1d257f92c4d))
    - Only block for 60 min top when pushing to git… ([`4dfbb97`](https://github.com/the-lean-crate/criner/commit/4dfbb97f3a159e01ea1d51001512ff86ac823440))
    - Push to git with timeout ([`62ea702`](https://github.com/the-lean-crate/criner/commit/62ea70248929971b59f9e8eb09b79f3a6c9bb14b))
    - Revert back to flume; don't use enforce_threaded for git thread ([`4e32b96`](https://github.com/the-lean-crate/criner/commit/4e32b96eaae1e82e1c1f4655006ee3614cde8a3b))
    - Try crossbeam-channel - mpsc channel freezes right away ([`b58cd63`](https://github.com/the-lean-crate/criner/commit/b58cd63370480331f1eb2c6b56ffe519eb342379))
    - Remove 'flume' after somehow it managed to hang when trying to send - back to std::sync::mpsc ([`820d107`](https://github.com/the-lean-crate/criner/commit/820d1077a92a7722472b32f0664a54fc39398c75))
    - Use enforce_threaded for all git invocations - now push also cannot block forever ([`3b27464`](https://github.com/the-lean-crate/criner/commit/3b27464920436c69e8b963b2a9e5e62eb70cd166))
    - Remove debug code: don't push to git when globs are used ([`f0214a4`](https://github.com/the-lean-crate/criner/commit/f0214a42d891bfb703449753c00466b92b1c19d8))
    - Go all in on 'enforce_threaded', to avoid blocking futures threadpool threads ([`665a1f1`](https://github.com/the-lean-crate/criner/commit/665a1f11cece1f79db2f090ae1f43dd63237b3da))
    - First stab at making the futures threadpool impervious to infinitely blocking code ([`39ddaf5`](https://github.com/the-lean-crate/criner/commit/39ddaf5375a57465458ff27114e23192d1572225))
    - Be much more generous with retries on timeout… ([`c302343`](https://github.com/the-lean-crate/criner/commit/c30234398883cea19a62ab5d8293b6665ed24127))
    - Be much more generous with retries on timeout. ([`7a8633d`](https://github.com/the-lean-crate/criner/commit/7a8633d7d92354775a96eab8f8885e900c84cc9b))
    - Make crate name and version optional for download tasks; fix content length handling ([`752434b`](https://github.com/the-lean-crate/criner/commit/752434b8f5aec0c66342ef888ef689799b67df20))
    - Task key is now controlled outside of the io processor ([`e103109`](https://github.com/the-lean-crate/criner/commit/e103109ef5dbfe7a09cb4e74c36c69b0837270d2))
    - Let's not try to over-optimize allocations - code is hard with 'out-params'. ([`380d244`](https://github.com/the-lean-crate/criner/commit/380d244aa59ee263a2e6f2d1167c81a05fd4745a))
    - Iobound processor: Make progress name independent of crate name and version ([`ad8e2d2`](https://github.com/the-lean-crate/criner/commit/ad8e2d2eb0a5a6dfe260b1410ae2ff2177181913))
    - Don't try to download the same things twice… ([`9515b3b`](https://github.com/the-lean-crate/criner/commit/9515b3b0705e3ac7e19679f46d2a8948d0057688))
    - Fix critical bug that would cause 3300 crates with 3 letters to be downloaded to the wrong spot ([`bbfa287`](https://github.com/the-lean-crate/criner/commit/bbfa28734c27b8cd295d7f04b1628cc619c1a403))
    - Getting the open flags right is more tricky than anticipated! ([`c8341e3`](https://github.com/the-lean-crate/criner/commit/c8341e3e9c8d388a3eee8b975a5822f22be9c9b9))
    - First step towards a general download worker ([`c0c1b84`](https://github.com/the-lean-crate/criner/commit/c0c1b849219fc49c7924356669778362954d2aef))
    - Make it clear that a download was resumed when done ([`e3ca44a`](https://github.com/the-lean-crate/criner/commit/e3ca44a373b8085bb862a45ab26be56e60b8c709))
    - Better display of download failures due to status code ([`67bd345`](https://github.com/the-lean-crate/criner/commit/67bd34515c8b84d340c5553b003c9a9f981d22a7))
    - That should be resumable downloads ([`51a4710`](https://github.com/the-lean-crate/criner/commit/51a4710568b36141c153854b0f6fe85c76907bd3))
    - A step towards resumable downloads, before simplification ([`e49ab84`](https://github.com/the-lean-crate/criner/commit/e49ab843104678bd7ed82703496c4b7f4477c05c))
    - Make report generation uninterruptible ([`b466f31`](https://github.com/the-lean-crate/criner/commit/b466f310d4f276288557b63c8477bbcf5811c118))
    - Planning ([`55d5ce9`](https://github.com/the-lean-crate/criner/commit/55d5ce9edb5156620eb071b1ed2353a71af6a0d4))
    - Change GUI interruptible state from the outside, to allow awaiting on futures ([`810db38`](https://github.com/the-lean-crate/criner/commit/810db3895836ce773ed8f92ac33fc9c8518033d7))
    - Don't try to block on a future from within a future - makes sense ([`b2a3060`](https://github.com/the-lean-crate/criner/commit/b2a3060b243b16bb67ca73280cbc298bb0f7ee6c))
    - Revert "Assure we have a mandatory deadlne around all git related tasks" ([`53e7fbb`](https://github.com/the-lean-crate/criner/commit/53e7fbb5e87083450fdba14a26f9a4c3ee667974))
    - Sketch of allowing to control interruptability of GUI ([`9fc66b1`](https://github.com/the-lean-crate/criner/commit/9fc66b1bdfe95007ae7803a12ab7371f5f7ae8f4))
    - Run dailies once right away, and then at the given time ([`9337d94`](https://github.com/the-lean-crate/criner/commit/9337d944103d70fd449a8934adceb5b1bcd6a613))
    - Fix computation of delay after refactoring… ([`f82ce2a`](https://github.com/the-lean-crate/criner/commit/f82ce2acd542d583de4b070ee73595869d37b440))
    - Assure we have a mandatory deadlne around all git related tasks ([`4a1baf4`](https://github.com/the-lean-crate/criner/commit/4a1baf4f9d2f4b01af656ba1bc99a65e134ea9b2))
    - Refactor daily task handling… ([`eb0207e`](https://github.com/the-lean-crate/criner/commit/eb0207e957e2e8190dd2639ee7355383771b3d47))
    - Very first sketch on how to schedule something every 24h ([`6046420`](https://github.com/the-lean-crate/criner/commit/604642096b84ebcb2d7bb600fce054795179aa3e))
    - Handle runs with no available crates ([`c11f931`](https://github.com/the-lean-crate/criner/commit/c11f931ec7fd180c64539e7f5f520067b5fb68c9))
    - Assure we never fail to load the top-level report just because we don't have one… ([`19ec541`](https://github.com/the-lean-crate/criner/commit/19ec541d62d59c5c1463a27d25225aea14ca0f34))
    - Upgrade to latest, fixed prodash ([`a93c93d`](https://github.com/the-lean-crate/criner/commit/a93c93d003e883d8f4a266381fc3c77d9a63c564))
    - Differentiate between interruptible and non-interruptable tasks ([`6a20f70`](https://github.com/the-lean-crate/criner/commit/6a20f7063af9ab85ff03b34c0f1ac82c6bdd486b))
    - More stable gui experience ([`a798b1f`](https://github.com/the-lean-crate/criner/commit/a798b1fb46c3e4d5d32c5207543d42d9f37ca782))
    - Upgrade to latest prodash version for local time support ([`eaff8cd`](https://github.com/the-lean-crate/criner/commit/eaff8cdb185a549a02f0054e14bcf47aa750c3f9))
    - Cleanup ([`ac76b23`](https://github.com/the-lean-crate/criner/commit/ac76b23a8121d7eee0952066290f345efcc082d4))
    - Fix progress name ([`a7bd5ff`](https://github.com/the-lean-crate/criner/commit/a7bd5ff469947722eba60aaa67d70fd0c4518613))
    - Plan next round of work ([`c063c2e`](https://github.com/the-lean-crate/criner/commit/c063c2e7326be4e3287e4bfffa466f19bb06c305))
    - Don't write 'yanked …' message, it's log spamming ([`bc2cff6`](https://github.com/the-lean-crate/criner/commit/bc2cff6f0e5c78c2b383a9bcf79e847224cf0008))
    - Handle the index in bare repostiories correctly (or so I hope) ([`7e0620d`](https://github.com/the-lean-crate/criner/commit/7e0620dd0383fd5be08555d2fe79d703b2b330cd))
    - Create repo-relative directories when adding to git! ([`38fdd5e`](https://github.com/the-lean-crate/criner/commit/38fdd5eb2dccf670fd7ca3e64d30b2a29b88e027))
    - Delay creating a directory until it's clear we are allowed to write the file. ([`eec81d2`](https://github.com/the-lean-crate/criner/commit/eec81d2c2aa4c762ed1c219d44c1d0827fb3ef38))
    - See if this fixes the empty-tree detection… ([`87d8084`](https://github.com/the-lean-crate/criner/commit/87d808485f92ffbcfe02b3ef8ca578912369ca9c))
    - Remove auto-packing. It's too slow… ([`e1c2820`](https://github.com/the-lean-crate/criner/commit/e1c2820062c474159c731cba25da41a672cc4118))
    - For now just use git gc - it's non-failing so it's ok. ([`503afaa`](https://github.com/the-lean-crate/criner/commit/503afaa8ac2c1661e140bdfe5422e3cab6b6b566))
    - Auto-pack loose objects. It seems to work, but… ([`342c421`](https://github.com/the-lean-crate/criner/commit/342c42161776f79610c02eeeaf2b34eddcc63c1d))
    - Don't create commits if there was no change, save unnecessary history ([`d7b9c61`](https://github.com/the-lean-crate/criner/commit/d7b9c61cb2278cc0e866cf152a5c8f1781532adf))
    - Refactor ([`ce7da96`](https://github.com/the-lean-crate/criner/commit/ce7da966370d6a0049eebd11e4c2fcb68035dc5e))
    - Use explicit timeout mechanism, instead of reusing the one for deadline ([`b3455e4`](https://github.com/the-lean-crate/criner/commit/b3455e4e283c38aaf951e6ff314280ec4d039c1c))
    - Now with timeouts for chunks! Need to differentiate timeouts from deadlines though ([`f5e281a`](https://github.com/the-lean-crate/criner/commit/f5e281ae58858a45add367af107cdae5af9aa0a6))
    - Let generic processing worker handle our own deadlines ([`072d3c5`](https://github.com/the-lean-crate/criner/commit/072d3c5631a307f11880b5498b91b965f5bfefd4))
    - Mild cleanup ([`d439ff6`](https://github.com/the-lean-crate/criner/commit/d439ff6852d88abcd3b25c45205896de0684a5b3))
    - Refactor ([`b174f8b`](https://github.com/the-lean-crate/criner/commit/b174f8b6d6a2e29fe7f2256c2bc7353e1ec4c6c2))
    - Refactor ([`3280f60`](https://github.com/the-lean-crate/criner/commit/3280f60f8eafaa76e90962d4d441086946e951d3))
    - Refactor ([`44d054f`](https://github.com/the-lean-crate/criner/commit/44d054f834c3a63747bf6b4c71bc401051067e86))
    - Try to express push options differently to get progress ([`8fcc628`](https://github.com/the-lean-crate/criner/commit/8fcc628243e06527104e0d717a3f1f4e214f3fc3))
    - A crudeversion of push that seems to work ([`b1f4ce2`](https://github.com/the-lean-crate/criner/commit/b1f4ce255afdce698eb6fe44ac09050786479c87))
    - Turns out configuration of credentials isn't really working ([`c7c579d`](https://github.com/the-lean-crate/criner/commit/c7c579df588152d5f6c15a246083a6ec04004ce0))
    - Push code is cumbersome, and maybe it even works ([`ba09a1e`](https://github.com/the-lean-crate/criner/commit/ba09a1e3639e41abc98a270ef6b0d2b3dd7087fc))
    - Writing git right away works, and takes additional 4 minutes… ([`3cabf49`](https://github.com/the-lean-crate/criner/commit/3cabf492331544f63214194f489fd715103552f1))
    - Do everything with git but to push with progress ([`eca8911`](https://github.com/the-lean-crate/criner/commit/eca89118989ee7d39a7edb0ab989aa9026fc3bbb))
    - When globs are used, ignore git ([`f6fdf1f`](https://github.com/the-lean-crate/criner/commit/f6fdf1f5438dd8087089851b9fc71b58d7279bac))
    - Use separte thread to handle git related work ([`5b198e0`](https://github.com/the-lean-crate/criner/commit/5b198e07ee2aaa5fe2576b757b658b8d9de5113c))
    - Senders are implemented, and it's clear now they don't need async channels ([`9a4a545`](https://github.com/the-lean-crate/criner/commit/9a4a5450122ac8b87235ec04b2163c0fc72d5702))
    - Stub handlers for bare and non-bare repositories ([`4d52c24`](https://github.com/the-lean-crate/criner/commit/4d52c2466d13d8d2d38dc89265dacabfa94f80fc))
    - Refactor ([`961d850`](https://github.com/the-lean-crate/criner/commit/961d85085f48195cc9209922bfd7a8a056a2acc7))
    - Ground-work to support streaming output to git right away ([`ffd9a91`](https://github.com/the-lean-crate/criner/commit/ffd9a91775d3b84ba5ae72e7caa1b4358cc9752c))
    - Refactor ([`22b474c`](https://github.com/the-lean-crate/criner/commit/22b474c55633c1361206b19d73725db0c48147a1))
    - Add target to easily clear the waste report state ([`1092f81`](https://github.com/the-lean-crate/criner/commit/1092f8196aefd4877598d48e5c1ce8b85eb990a8))
    - Change all URLs to the-lean-crate ([`053bebd`](https://github.com/the-lean-crate/criner/commit/053bebddd565716e09311c5a68f398d502055b28))
    - Add ripgrep to test suite - odd it doesn't even see 'enriched excludes' ([`e4d9b78`](https://github.com/the-lean-crate/criner/commit/e4d9b78080125453362e6aa9000e32f8a081e74c))
    - Adjust repository to new home location ([`569267d`](https://github.com/the-lean-crate/criner/commit/569267d4277ecc553692b68d40b589e061b1f078))
    - Sort versions properly - string sorting doesn't work for e.g. 1.11.1 vs 1.9.1 ([`2c80e1a`](https://github.com/the-lean-crate/criner/commit/2c80e1a7afeaf22b908147b5bab6971e841b7fbd))
    - Record another limitation ([`3099a53`](https://github.com/the-lean-crate/criner/commit/3099a532a64f3853823b487964594f8e333d8b50))
</details>

## v0.1.2 (2020-04-12)

## v0.1.1 (2020-03-20)

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 1 commit contributed to the release.
 - 0 commits were understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Fix includes! Need cargo-diet! ([`1487a0f`](https://github.com/the-lean-crate/criner/commit/1487a0fd052e4416fffc2e8ff01d24d69499f1ac))
</details>

## v0.1.1 (2020-03-20)

## v0.1.0 (2020-03-20)

<csr-id-cdb225a7d5549e4d84cf1dc2e8c9644fbe4203e9/>

### Commit Statistics

<csr-read-only-do-not-edit/>

 - 407 commits contributed to the release over the course of 26 calendar days.
 - 1 commit was understood as [conventional](https://www.conventionalcommits.org).
 - 0 issues like '(#ID)' were seen in commit messages

### Commit Details

<csr-read-only-do-not-edit/>

<details><summary>view details</summary>

 * **Uncategorized**
    - Add handles for styling ([`fd077de`](https://github.com/the-lean-crate/criner/commit/fd077de8114402839de53bccd7ac4c15c14f7cc0))
    - Fix includes ([`e12ef00`](https://github.com/the-lean-crate/criner/commit/e12ef00a1404fbc61dc4dffae948d7386c524b07))
    - Beef up excludes to actually work for criner :D ([`cba7eb7`](https://github.com/the-lean-crate/criner/commit/cba7eb7f73ae3b103178b198344391803a41fc2b))
    - Improve README ([`0cbd6a1`](https://github.com/the-lean-crate/criner/commit/0cbd6a1a422b683a60c2d887fe808db912773be2))
    - Revert "try mmap for the whole database" ([`dbc8aa1`](https://github.com/the-lean-crate/criner/commit/dbc8aa126dca5eddb272904365b963623b3b50b4))
    - Try mmap for the whole database ([`532010a`](https://github.com/the-lean-crate/criner/commit/532010ae5f909dee23e9f3ad96d013b1a4379875))
    - Fix tests ([`a6842a0`](https://github.com/the-lean-crate/criner/commit/a6842a0d7982c02a4471cb18a617f7a212bb4690))
    - Determine presence of build script by looking at its presence in the archive ([`1eed145`](https://github.com/the-lean-crate/criner/commit/1eed145952d6d4826c073bec6714d13fbf8282df))
    - Adjust feedback URL to include new report template ([`286b84e`](https://github.com/the-lean-crate/criner/commit/286b84ee0f017cebeb7da2815dc9491fa2ff420d))
    - Skip all recently yanked versions when reporting… ([`eab5712`](https://github.com/the-lean-crate/criner/commit/eab5712f93bc11e9ba7ea8d7e0df636fa481b657))
    - Fix handling of build script name ([`a6a3398`](https://github.com/the-lean-crate/criner/commit/a6a3398043cce6d0845d07cde71f17d0c7e2e566))
    - Add new incorrectly processed crate ([`6e88d68`](https://github.com/the-lean-crate/criner/commit/6e88d68c4f1f6e0e685be66d9e91405485f93285))
    - Update readme ([`9e80c83`](https://github.com/the-lean-crate/criner/commit/9e80c839273effd552a09d2357acd2b447c8c892))
    - Make fermium work by making the string filter less greedy. ([`5ddba70`](https://github.com/the-lean-crate/criner/commit/5ddba707a0ba1f6a9acbc779a99600eb07ead135))
    - Add fermium test - needs a fix for sure ([`9f3257c`](https://github.com/the-lean-crate/criner/commit/9f3257cc6ef1c681eb8389f49bb7788534349458))
    - Don't report yanked crates because… ([`75d1fd0`](https://github.com/the-lean-crate/criner/commit/75d1fd0fe056e05213726feba9fc860ce976e4fa))
    - Revert "prettify created html…" ([`ef7118f`](https://github.com/the-lean-crate/criner/commit/ef7118f7a684936cc3a6dc9cc21a580e0b1fdb19))
    - Document failure of prettifying html… ([`e35a56c`](https://github.com/the-lean-crate/criner/commit/e35a56caf527f68b30f7d3ac9b250b9ab275319d))
    - Prettify created html… ([`d82b7dc`](https://github.com/the-lean-crate/criner/commit/d82b7dcbdef72552d176716f75dfdc78402be48a))
    - Sort waste report by waste of latest version only ([`d03da41`](https://github.com/the-lean-crate/criner/commit/d03da419c373d5bcabea2ff945df26c0f709cd48))
    - Refactor ([`2207a66`](https://github.com/the-lean-crate/criner/commit/2207a662594ad25acc3358ad24b130d8b0d4d10b))
    - Don't claim to be crates.io ([`9b8644a`](https://github.com/the-lean-crate/criner/commit/9b8644a465ceac367f67dec5916e0976339d09bc))
    - Less convoluted generation times, down to the second should be good enough :D ([`97be948`](https://github.com/the-lean-crate/criner/commit/97be948fb79a8e7b7c51abdf9ece2c60dc817de8))
    - More information about Criner on landing page ([`c06d239`](https://github.com/the-lean-crate/criner/commit/c06d23989a29c92c68a1959b8a0bfe63f5ab092e))
    - Revert "prevent blocking of the main thread by spwaning reporting" ([`fc500ab`](https://github.com/the-lean-crate/criner/commit/fc500ab18bcfe74222ead4e563519d6d9a392b4e))
    - Prevent blocking of the main thread by spwaning reporting ([`f702e62`](https://github.com/the-lean-crate/criner/commit/f702e629e6b33043beb82f1d9801a7fcd592a69a))
    - Add timestamp to show when the page was generated ([`587b2bd`](https://github.com/the-lean-crate/criner/commit/587b2bdfaf49244e3a17f9c1bbf5f8994ecab336))
    - Fix version URL to work with crates.io (or a proper webserver) ([`37ec540`](https://github.com/the-lean-crate/criner/commit/37ec540ded912e6fdae504e8ea60e99f22b94a99))
    - Update READMEs ([`04369f5`](https://github.com/the-lean-crate/criner/commit/04369f538ddaa5d970e50de16daeed1be1c93033))
    - Properly formatted HTML documents ([`5573296`](https://github.com/the-lean-crate/criner/commit/55732968a91949315d629e651e32bbe6fea1d8a2))
    - Add make target to init repo for running criner ([`6514566`](https://github.com/the-lean-crate/criner/commit/6514566154c13d2bd41ca56b43aa3ea74012a017))
    - Make clear it's an ugly alpha :D ([`32da05a`](https://github.com/the-lean-crate/criner/commit/32da05a966e1c37636d7578f6d9a51e062d8772f))
    - Simple sloc target ([`8ae1228`](https://github.com/the-lean-crate/criner/commit/8ae1228fcc68147ec675e4382b7d79bd10c2bf28))
    - Potential gains as part of each version's info… ([`4ffd877`](https://github.com/the-lean-crate/criner/commit/4ffd877534d173d283551123b6be889333f1e5e3))
    - Be much less greedy with excludes, once more. ([`6aba0d5`](https://github.com/the-lean-crate/criner/commit/6aba0d5e7f57fab21257576d0175264214e74b9a))
    - It's best to just never exclude **/lib/* … ([`f01e5e5`](https://github.com/the-lean-crate/criner/commit/f01e5e5dfcb9ca68adf15e7adacfbb19503abe99))
    - First step towards not excluding **/lib/* if there are build scripts ([`47572b7`](https://github.com/the-lean-crate/criner/commit/47572b7e8fcb1614cf479363be32ef7e1b390d56))
    - Upgrade potential waste for new includes to actual waste… ([`036c08c`](https://github.com/the-lean-crate/criner/commit/036c08c01db1b77f29e09f680c89d6690dcb5985))
    - Pin a crate that was formerly considered 'lean', but now isn't anymore due to fix ([`758ddfb`](https://github.com/the-lean-crate/criner/commit/758ddfb76832ba35e604f5000df5aac4dcd204ce))
    - Properly use 'patterns to avoid' ([`04f3541`](https://github.com/the-lean-crate/criner/commit/04f35417604b96ebc4be2e144e1fe8e4526598d4))
    - Fix problem with greedyness in potential waste computation ([`19eb87f`](https://github.com/the-lean-crate/criner/commit/19eb87f7f8c6b87cabfcc08cf04d5ff13a11587b))
    - Prune even more items obtained from build.rs ([`c222350`](https://github.com/the-lean-crate/criner/commit/c2223504cffbc70f2cb80842379e78dc534ae9a1))
    - Fix many tests by fixing a core function ([`60c2a31`](https://github.com/the-lean-crate/criner/commit/60c2a3151233cc364a94fafcc3074d1166b703fb))
    - Start gathering a little more information about failures ([`4eac343`](https://github.com/the-lean-crate/criner/commit/4eac34363e87012fe820100d21b37f3b6ff79c1f))
    - Make note of crates-io metadata ([`5bed73e`](https://github.com/the-lean-crate/criner/commit/5bed73e6808924218c37988eb7f4b57cf73603e3))
    - An additional test to improve handling of build-script includes further… ([`7f8fdf2`](https://github.com/the-lean-crate/criner/commit/7f8fdf2cad1aa31622b0842956fe9645939081dd))
    - Better build-script include detection. ([`ce7d63d`](https://github.com/the-lean-crate/criner/commit/ce7d63d29b549c0239aeea0cb1e918782a83ebd4))
    - Fix potential savings aggregation on crate level ([`bbbb9a9`](https://github.com/the-lean-crate/criner/commit/bbbb9a92ff4433421ddd845fec9ddbdf1c2e5a70))
    - Incorporate totals for potential savings into the report on all levels ([`d5ddbae`](https://github.com/the-lean-crate/criner/commit/d5ddbae933ed7d1d317eebd88bbed4300502f07b))
    - Count potential gains separately, instead of considering them waste… ([`befbbd2`](https://github.com/the-lean-crate/criner/commit/befbbd2511d344da3ab98b14470cee66ecb6bc96))
    - Count potentially wasted files towards wasted files, for now… ([`e61238a`](https://github.com/the-lean-crate/criner/commit/e61238a1d2456e32274ae8ad1ee5eaf12873085b))
    - Rather have some false positives in special cases than miss that opportunity… ([`4d25f36`](https://github.com/the-lean-crate/criner/commit/4d25f3648b37378673267df3d207c54466a5e9c6))
    - Don't suggest a fix if we found nothing to spare ([`5776033`](https://github.com/the-lean-crate/criner/commit/577603379a934ae0db78f792a33c8cd10f109cb3))
    - Try much harder to find patterns to include from build.rs… ([`0ebab14`](https://github.com/the-lean-crate/criner/commit/0ebab1489364daca1b326741f5786a794033f29b))
    - Also keep Cargo.lock files in full, who doesn't like dependency graphs? ([`fdc7c37`](https://github.com/the-lean-crate/criner/commit/fdc7c3761e228703f8118ea9d0905fce24689b6c))
    - Add issue reference ([`bc19fa1`](https://github.com/the-lean-crate/criner/commit/bc19fa153a0f02558340e40070d3ea059b53102f))
    - Limit the amount of bytes stored when extracting archives ([`72513c2`](https://github.com/the-lean-crate/criner/commit/72513c231a990b2a35f5180118b802e4004c7f31))
    - Less greedy potential excludes for NewInclude cases ([`5b0c479`](https://github.com/the-lean-crate/criner/commit/5b0c4795c73f8a5d9c772f27d2d33abe9ec5f66f))
    - Don't declare potential waste what's already declared as waste ([`2ea15d5`](https://github.com/the-lean-crate/criner/commit/2ea15d562d794bea5df9664bacf9995d4b14025e))
    - One more test case with big binaries - now it's fixing potential excludes ([`3f8bde4`](https://github.com/the-lean-crate/criner/commit/3f8bde4575af12cc1d8a57aa0cdd60f62f686a61))
    - Inform about lack of optimization for certain cases ([`4b49147`](https://github.com/the-lean-crate/criner/commit/4b491474aae9b76ecae9ae26decc18050074b97b))
    - Don't even look at implicit includes ([`1ce58eb`](https://github.com/the-lean-crate/criner/commit/1ce58eb7bffd00526074fa5a199ba034999640bc))
    - Now it's just the default includes which distort the result a little ([`9215b46`](https://github.com/the-lean-crate/criner/commit/9215b465193b741416c41f1db47c9ed07ab4cebd))
    - Ignore Cargo.toml.orig ([`c18db0c`](https://github.com/the-lean-crate/criner/commit/c18db0cc07e8cf38022ca7633cd18096892d3ea7))
    - First step towards handling new includes more properly ([`3cc64d2`](https://github.com/the-lean-crate/criner/commit/3cc64d27ce04d3190e458ec3ffcd8746d240722e))
    - Don't forget to have a default for 'src/main.rs' ([`c543ad2`](https://github.com/the-lean-crate/criner/commit/c543ad2dccd985f05b6f76e3e893e70bff727a3b))
    - Prepare for using more information from cargo.toml ([`533a76a`](https://github.com/the-lean-crate/criner/commit/533a76a7e02382968ae1a12731ec7c4198079c15))
    - Turns out that indeed, not all Cargo.toml files are well-formed ([`955bd5e`](https://github.com/the-lean-crate/criner/commit/955bd5e003a7f8dd194e86b495055227f6ee41c6))
    - Extract all and potentially renamed libs/bins from Cargo.toml on extraction ([`a97656b`](https://github.com/the-lean-crate/criner/commit/a97656bd5fd9a038f4dce6c65caa232f411df791))
    - Precompute all statically known patterns ([`984b2d9`](https://github.com/the-lean-crate/criner/commit/984b2d9d5cff5bb58ae80ea3e13643e57bc79753))
    - Fix skipping the waste-by-extension aggregation ([`6b564fe`](https://github.com/the-lean-crate/criner/commit/6b564fe6fafa00c8d090fd38cd3c5876377ba8a5))
    - Rewrite report chunk iteration to allow spawning, maybe fix deadlock… ([`8be8928`](https://github.com/the-lean-crate/criner/commit/8be8928b89a234cbf428e9e0eb0c67616ee4eab3))
    - Finish 'lazy-static' everything ([`91988e1`](https://github.com/the-lean-crate/criner/commit/91988e16135c8b9820b5d3b1e89ff239259b4912))
    - Lazy-static for low-hanging fruit ([`6239047`](https://github.com/the-lean-crate/criner/commit/6239047c398c5df5b4686ccb06811d905ac46745))
    - Lazy-static for everything - regex compile times start to be visible ([`ac33c4e`](https://github.com/the-lean-crate/criner/commit/ac33c4e9682b6c7a5ab0a687ca8a5a769e886321))
    - Make waste-by-extension a top-20 list for now ([`c9d5eae`](https://github.com/the-lean-crate/criner/commit/c9d5eaeea283c2ec68ed06f57bef9a3fcdb17137))
    - Parse 'rerun if changed' parts of build scripts ([`c82eb9a`](https://github.com/the-lean-crate/criner/commit/c82eb9a514a6dd437ce7f4780d365ac0e481112c))
    - Negated potential includes for all include fixes; fix tests ([`cfa4396`](https://github.com/the-lean-crate/criner/commit/cfa4396d2466211f832a85743d55b680e729642c))
    - Make report cache directory more unique to avoid clashes ([`59a6705`](https://github.com/the-lean-crate/criner/commit/59a6705bdefd1db87af967faee41528051505d06))
    - Add the notion of potential waste, something we are not sure about… ([`c569d81`](https://github.com/the-lean-crate/criner/commit/c569d8133af125c2dbbba5b0b950adf07f21f1ef))
    - Simplify EnrichIncludes ([`a645333`](https://github.com/the-lean-crate/criner/commit/a6453332ea502d2c337fe729f1ab82fb2b63a1b0))
    - Refactor ([`c68a974`](https://github.com/the-lean-crate/criner/commit/c68a9742991cfcf3de68d44c79db4cfa16676aa3))
    - Handle compile time includes for standard includes ([`44886d5`](https://github.com/the-lean-crate/criner/commit/44886d5b1ba83a96e39a16b8f6f1963b14a988fb))
    - And we are back to were we were a few commits ago, but… ([`ae7233d`](https://github.com/the-lean-crate/criner/commit/ae7233da1c7be1bc2fff9314fc1c1a3d4a47ac4a))
    - It compiles again but yields wrong results ([`b1a7d43`](https://github.com/the-lean-crate/criner/commit/b1a7d43ea523084f96bea671f85ca4e6f3f30e97))
    - First round of refactoring to enrich package includes with those parsed from files… ([`da0a7cd`](https://github.com/the-lean-crate/criner/commit/da0a7cd17bc3b5b43c5f99c785bca98170edb37b))
    - Also consider what's in main and lib rs ([`c2a86d8`](https://github.com/the-lean-crate/criner/commit/c2a86d8f25e757b8cd4b8869f2142714f70dffd3))
    - A version of the algorithm which works for deno, but… ([`5eeac07`](https://github.com/the-lean-crate/criner/commit/5eeac07f42b5234e113f1ee2049134b0c2d5f73b))
    - An nice version using exclude patterns, but it doesn't work for 'exclude' directives ([`57d944c`](https://github.com/the-lean-crate/criner/commit/57d944cd57f17b9686074d229b13eac40281d5cb))
    - Refactor ([`15699fe`](https://github.com/the-lean-crate/criner/commit/15699fe6beea7d6fb4225f5fa48377e6e78e651b))
    - Refactor ([`f5237a4`](https://github.com/the-lean-crate/criner/commit/f5237a480e42877aa051cb4a923ec4de639420bf))
    - Extract and interpret includes from lib files… ([`8f5d6c8`](https://github.com/the-lean-crate/criner/commit/8f5d6c867095fec60a0360b780d3aee1d3f0ebb9))
    - First version of include_str/bytes handling, which takes away too much maybe ([`4f2728d`](https://github.com/the-lean-crate/criner/commit/4f2728de367bb55d27c10a7cdb797964d0b3a1a5))
    - Wait for processing and fetch to finish, as well ([`a56037f`](https://github.com/the-lean-crate/criner/commit/a56037fee3e3695efac6633869efea27a23c0d53))
    - Don't capture data we don't use - it's simple to re-run only extraction tasks… ([`bdd486f`](https://github.com/the-lean-crate/criner/commit/bdd486f14f3e76c0580b8d40fc8940419483b0b6))
    - Always initialize an env-logger for non-gui subcommands ([`0898d52`](https://github.com/the-lean-crate/criner/commit/0898d52affcf470807df7d86110d5f030f46b46a))
    - Separate processing and reporting stage, which works due to avoiding… ([`e871dfb`](https://github.com/the-lean-crate/criner/commit/e871dfbbf8326a71b1cebcd51db63db2c81073a5))
    - Proper checkpointing implementation for processing… ([`349d3de`](https://github.com/the-lean-crate/criner/commit/349d3de396b76ecdd935211296be5765029220e8))
    - Try to enforce checkpointing during processing… ([`6a360f4`](https://github.com/the-lean-crate/criner/commit/6a360f487c23411ea20d9996afb2cccb1086d471))
    - Use Globset for finding files to keep in full; keep main and lib as well ([`1b7a7b9`](https://github.com/the-lean-crate/criner/commit/1b7a7b9e3cd5e3f55073c0498dfeb4c8dadd06fe))
    - Add test for Deno - no build.rs, but lib.rs with includes… ([`9d83d11`](https://github.com/the-lean-crate/criner/commit/9d83d112a98037b733b42dcd2a8b7762078d6e5a))
    - Don't show the NO_EXT marker ([`fb21901`](https://github.com/the-lean-crate/criner/commit/fb21901938f551bb3ecc9f6ca4388e576aa0a42c))
    - Since we cannot spawn futures with statements, bundle… ([`c40aa25`](https://github.com/the-lean-crate/criner/commit/c40aa25dab665188094dac24a5b645191d0d9be5))
    - Sort versions and cratenames differently ([`04c5643`](https://github.com/the-lean-crate/criner/commit/04c5643fd32d082c3cb98014645e17e136a02de4))
    - Adjust chunksize based on actual amount of crates processed… ([`4752672`](https://github.com/the-lean-crate/criner/commit/475267280e9707a78ef2873865d9d623a916c0d5))
    - Recreate reports every time if glob mode is active (dev mode) ([`c189432`](https://github.com/the-lean-crate/criner/commit/c189432fb98c050c7f57360fb9c41561f7eeac2a))
    - Place caches into its own subdirectory ([`f344846`](https://github.com/the-lean-crate/criner/commit/f344846d711eeab71d47e8426ecbe07f291b092c))
    - Add support for globbing to limit runtime of reporting ([`79bd2e3`](https://github.com/the-lean-crate/criner/commit/79bd2e31d0e01d67943b6e71253cbe89411ec789))
    - Allow to run the reporting stage separately, to allow turning it off ([`0841822`](https://github.com/the-lean-crate/criner/commit/0841822d6e3e405e96b5a1a47dcc687191ee8e8b))
    - Fix version links ([`94716c2`](https://github.com/the-lean-crate/criner/commit/94716c21d82ab024eafcb6e4d620e4d35b77db07))
    - Make links to version work ([`74c038f`](https://github.com/the-lean-crate/criner/commit/74c038ffe50dda945a2a4390d485cebe7834e708))
    - Add total waste to global report ([`160aad3`](https://github.com/the-lean-crate/criner/commit/160aad3bfc0306c9cea46c5b80cbcdceb336c698))
    - Fix new issues discovered by Rustc 1.42… ([`b38be6e`](https://github.com/the-lean-crate/criner/commit/b38be6e8c4f3fa38eb4f38f32c06c863086bbf96))
    - Reoprt merging with exact progress ([`ed343ea`](https://github.com/the-lean-crate/criner/commit/ed343ea793612d1dfa8e5ae055c9709a2c015871))
    - Add some more titles ([`3568802`](https://github.com/the-lean-crate/criner/commit/3568802e09a3818c02117bd1d82bc4d1967f49a0))
    - Generate reports on all levels ([`3da59df`](https://github.com/the-lean-crate/criner/commit/3da59dfd8f52456b178c187cf23846a4d2d98d36))
    - Put versions as blank files to aid local hosting and deployment ([`c7f6b01`](https://github.com/the-lean-crate/criner/commit/c7f6b0190713b5afb1a150f16217d4182069867b))
    - Sort everything by size ([`29dfbf9`](https://github.com/the-lean-crate/criner/commit/29dfbf91ed31137319dc5c781dfd8a412713ffc0))
    - Complete serialization of all information ([`7b93ec4`](https://github.com/the-lean-crate/criner/commit/7b93ec47012360c76344e145baed67875012e92d))
    - Add info section ([`e15c312`](https://github.com/the-lean-crate/criner/commit/e15c312033518ff2afa8124f3bd38f26892aeea4))
    - Base for crate-level page; refactor ([`0ccf871`](https://github.com/the-lean-crate/criner/commit/0ccf87191cd91ba465e7794de350a82017802f85))
    - Put fix before a potentially long list of files ([`af937a0`](https://github.com/the-lean-crate/criner/commit/af937a03ebc848e45af484baf61bd6d7366056cd))
    - Don't pretend there is a fix if there is no change at all ([`d6273e8`](https://github.com/the-lean-crate/criner/commit/d6273e801c98196482076c40491e8ce0e41ba38a))
    - Include adjustments based on Horrorshow ([`f3460e0`](https://github.com/the-lean-crate/criner/commit/f3460e09439fa86612b8b9054495ce9fcfba3bab))
    - Ignore the special vcs include file Cargo puts into packages ([`30bf42f`](https://github.com/the-lean-crate/criner/commit/30bf42fa84d5021b45f8cd625d818e65f968ecba))
    - Most importantly, use human sizes for wasted files ([`92be5a5`](https://github.com/the-lean-crate/criner/commit/92be5a53cbc331949c77e0c65d07f5a38a08efcf))
    - Html for version improvements ([`b7a8d94`](https://github.com/the-lean-crate/criner/commit/b7a8d9490e4d42c01a7ad5ff233e8702d96ddbe2))
    - First sketch of html generation, creation version html only ([`7f3ea99`](https://github.com/the-lean-crate/criner/commit/7f3ea99e9cc012c78ef1320b65e971134e699d1d))
    - Cache files are actually rediculously small…no need to optimize anything ([`619d87b`](https://github.com/the-lean-crate/criner/commit/619d87bee4268dcfdfe73593e4d0d936d27c0bb7))
    - Handle initialization and merging correctly :D… ([`9d703ac`](https://github.com/the-lean-crate/criner/commit/9d703ac44e7c8581bcd019221c5aa988263d5af7))
    - Use async_std instead of tokio for async file IO (which works for downloads) ([`de6cbe2`](https://github.com/the-lean-crate/criner/commit/de6cbe2ba9feeaca92d412d582734c3a5a58048a))
    - Put report caches into the right spot ([`fcb3dc5`](https://github.com/the-lean-crate/criner/commit/fcb3dc54e7b56b7ff3b353df289fd1a4958ec33d))
    - Cover all possible combinations of merges, as they actually can occour… ([`8f57b28`](https://github.com/the-lean-crate/criner/commit/8f57b28f03aa6914cb93c1cd6ce39ddfe2576bfb))
    - Load and store previous state when merging ([`f7e62b5`](https://github.com/the-lean-crate/criner/commit/f7e62b5f99514a6305715e0e555e391ac1b2e724))
    - Now writing and reading cached results of fully merged reports ([`180b552`](https://github.com/the-lean-crate/criner/commit/180b552a1c7be63a1e85b5ed47d4ea14363907e5))
    - Ground works for storing previous values of crate reports ([`0e04e94`](https://github.com/the-lean-crate/criner/commit/0e04e944f01861ca6adcb4966c336d0e444dfb8c))
    - Differentiate between crate and chunk reports ([`1dfe784`](https://github.com/the-lean-crate/criner/commit/1dfe7846e3b1a279000eccb275cc2cab5f54ee31))
    - Use a single method to complete Reports of different types ([`c68634a`](https://github.com/the-lean-crate/criner/commit/c68634ad76a7fd256e3a5439bdf9326d001799c1))
    - Merge crate collection with another collection ([`4bff398`](https://github.com/the-lean-crate/criner/commit/4bff39876ca927a27a2e791ac106d936b5cd9d4d))
    - Test for collection with collection, but need to rethink the merge behaviour… ([`746c9d1`](https://github.com/the-lean-crate/criner/commit/746c9d16c1171fdd917ccc531d74048ab586b026))
    - Crate collection merged with crate ([`91a6871`](https://github.com/the-lean-crate/criner/commit/91a68711949f13436eb35aeaf06c1cfc0a227153))
    - Refactor ([`dfe7b56`](https://github.com/the-lean-crate/criner/commit/dfe7b566ed557c5529d59f09dbc40ef950713a34))
    - Refactor ([`3a29991`](https://github.com/the-lean-crate/criner/commit/3a2999106b2309938d188d2d42849a36766f1afa))
    - Refactor ([`bf86f06`](https://github.com/the-lean-crate/criner/commit/bf86f06a686806417a8d11c7a378a2cb8e62d335))
    - Refactor ([`3252e7c`](https://github.com/the-lean-crate/criner/commit/3252e7cb18cee21c7c43514375bd4415dffd3ef4))
    - Refactor ([`de203d7`](https://github.com/the-lean-crate/criner/commit/de203d797e0e10b5d82da91f21c8c4910a2f11a2))
    - Refactor ([`f38942b`](https://github.com/the-lean-crate/criner/commit/f38942b8144c2ec0b5509e5b1c7f1d5e8e33f6f2))
    - Refactor ([`bd8936e`](https://github.com/the-lean-crate/criner/commit/bd8936eb2ffa9a570d978d9679026d25af700cd6))
    - Refactor - last transformation step is still missing ([`cc1729d`](https://github.com/the-lean-crate/criner/commit/cc1729de452d9eceeabd307922cb8a3d34edd145))
    - Closer to the final 'shape' of the mergable report structure ([`d69d9da`](https://github.com/the-lean-crate/criner/commit/d69d9da0f6cf37c98bbe7831d7d6ecdf6733e67a))
    - Initial implementation of merge, needs proper crate-crate merge though ([`20edd0f`](https://github.com/the-lean-crate/criner/commit/20edd0f98c02b182a650a05d28a88c673b558e23))
    - Basic layout for merge operations on Reports ([`8b6b9de`](https://github.com/the-lean-crate/criner/commit/8b6b9de429c80ec97ca08032923b64357a9811e5))
    - Some Cargo.toml files are oddly formed; now report runs through ([`53d15e3`](https://github.com/the-lean-crate/criner/commit/53d15e38e34079caab7cf006cd9b0b30edb3f57e))
    - Allow configuring how long stages run ([`33004eb`](https://github.com/the-lean-crate/criner/commit/33004eb95e0536aab9fe8b9bb4891795ba478089))
    - Now includes can be enriched - not a great test-case, but more will come… ([`67b66ee`](https://github.com/the-lean-crate/criner/commit/67b66ee4763416521805125e1441704aabaf34a4))
    - Refactor ([`e970edb`](https://github.com/the-lean-crate/criner/commit/e970edb3ce02a793e003e8ea4426d50450cf47ab))
    - Refactor ([`1e1b5a2`](https://github.com/the-lean-crate/criner/commit/1e1b5a2e0c8af438618c003f7f47f94d8c27b4b3))
    - Exclude test files - I love the '!' negation in includes… ([`f697a65`](https://github.com/the-lean-crate/criner/commit/f697a65cafc60d84ca5d971c1d0d7c5303ad27a4))
    - Refactor ([`502d9f5`](https://github.com/the-lean-crate/criner/commit/502d9f5d514e14e60c465428345c5d38905ec78e))
    - And it's working! Nice - this shaves of quite a bit from mozjs ([`fb29d81`](https://github.com/the-lean-crate/criner/commit/fb29d8181e6e8bd5323b4c0475d69b1d85fc129c))
    - Enrich excludes with minor build script support ([`41d3113`](https://github.com/the-lean-crate/criner/commit/41d31138deb0e84725ac63bbf88aba3521d86483))
    - Initial version of report handling enriching excludes ([`49cdd12`](https://github.com/the-lean-crate/criner/commit/49cdd12c0cd2f8970f988119a396aa90317daf46))
    - Refactor ([`8e0dede`](https://github.com/the-lean-crate/criner/commit/8e0dede032c082e88ff6b023ec416220318c0e1c))
    - Properly cleaned includes with support for build scripts ([`65dca39`](https://github.com/the-lean-crate/criner/commit/65dca3907ae3fd193841a4d74d49448d7578df5a))
    - Refactor ([`9d35a0c`](https://github.com/the-lean-crate/criner/commit/9d35a0c911dd44c14c03528681ac7633836c8b84))
    - Handle standard includes, without build scripts ([`a64c1d6`](https://github.com/the-lean-crate/criner/commit/a64c1d62732367cfd9beee238bb9fa974704d9d8))
    - Don't degenerate list of wasted files, but pass it on for processing/use ([`61936cb`](https://github.com/the-lean-crate/criner/commit/61936cbe2e8b11a7d6a3b431655b5fe852d4ae28))
    - Filter for implicit includes ([`fed8105`](https://github.com/the-lean-crate/criner/commit/fed8105d0eb108df1234997dd15b3340a1b04d72))
    - Unwire reports for now so criner can run without panic (by unimplemented!()) ([`473d6e4`](https://github.com/the-lean-crate/criner/commit/473d6e4a4394bc556596b735e92c1abc08df65e2))
    - A better way of storing crate downloads - less folders, less files per folder ([`110bf6c`](https://github.com/the-lean-crate/criner/commit/110bf6c83c645b173a84134e312384c989fbacee))
    - Intermediate, not worth committing, but after Finder just killed my database… ([`3a02fd8`](https://github.com/the-lean-crate/criner/commit/3a02fd8907ba1f4bf4ffcae6c6a2ce29a47168d0))
    - Now it's clear what was removed and what was added ([`16e8e65`](https://github.com/the-lean-crate/criner/commit/16e8e65ec6135f6feb9cccca30b95d527039c2a5))
    - First of 4 branches works well enough! ([`7898ff8`](https://github.com/the-lean-crate/criner/commit/7898ff8bdd4b8700ddd14a46f3b7c3cdb7831d86))
    - Face the fact that Report's have no default, and may not be present. ([`84dbfe6`](https://github.com/the-lean-crate/criner/commit/84dbfe6c1313d84b6b73975f99f44c1fb2912c61))
    - Refactor ([`d3f3ed2`](https://github.com/the-lean-crate/criner/commit/d3f3ed28d65fec401978914833a375e66afd680a))
    - The first of many cases, half covered :D ([`f367657`](https://github.com/the-lean-crate/criner/commit/f3676579fd4739b14fe116b7588b8ea8997c4fd0))
    - A step closer, prior refactoring ([`68e9301`](https://github.com/the-lean-crate/criner/commit/68e93017b23174654bed9e5d43524ed0464c9d4c))
    - Getting there, but need to be more flexible with ownership ([`c383cc5`](https://github.com/the-lean-crate/criner/commit/c383cc539aff975520938c7d2d7d068d9c3e90c4))
    - First stab at getting actually improved include declarations… ([`88aec05`](https://github.com/the-lean-crate/criner/commit/88aec056f57dd1ffec507acd6b7def5fcc6dbd47))
    - Refactor - note that it's not worth to split it off into a crate… ([`93e4546`](https://github.com/the-lean-crate/criner/commit/93e4546447286ea866379b8b4b6b1bbfbf42a43a))
    - First investigation on what there is to optimize; sqlite is a huge help… ([`556d980`](https://github.com/the-lean-crate/criner/commit/556d98084d53cb21c1f510ed893db5a72290ab9e))
    - Calls for crate completion; first step to testing report generation ([`6218ef0`](https://github.com/the-lean-crate/criner/commit/6218ef09bd787234fbff1268125e2661edc5c45b))
    - Know about the crate and version when generating the report page ([`65b8857`](https://github.com/the-lean-crate/criner/commit/65b885773d85c630278cdb024760af04faf30fe6))
    - Make ReportTree::is_done() actually work ([`98dffaa`](https://github.com/the-lean-crate/criner/commit/98dffaa2d438bf3c7157a40f29c091a93c35d5a4))
    - Now compound generator is supported ([`75bc407`](https://github.com/the-lean-crate/criner/commit/75bc4072c0af64ba20874ac1e9b9f06ae1d122cd))
    - First step towards supporting a compound generator ([`ae2e3fb`](https://github.com/the-lean-crate/criner/commit/ae2e3fb9cf326b4038d1ddf09c6483687d484572))
    - Report completion has progress, too ([`961ef01`](https://github.com/the-lean-crate/criner/commit/961ef0192ef0dc460c22e3cdf5678ce5b2968695))
    - Reports can be completed ([`c4089cd`](https://github.com/the-lean-crate/criner/commit/c4089cdd9a8a506ae68b924d950c8d4ab9169a8f))
    - Allow state sharing per chunk when writing files. ([`edfc40f`](https://github.com/the-lean-crate/criner/commit/edfc40f3edde3a79b1548ce4176f45e32f252a6c))
    - Refactor ([`fab4df8`](https://github.com/the-lean-crate/criner/commit/fab4df8cf69fa8b1a2d3bcca0bec190ede55442b))
    - First sketch of waste-generator, generalized ([`c5444f7`](https://github.com/the-lean-crate/criner/commit/c5444f7385dd45fb329f1d6fc395d5c62095c385))
    - Prepare for further generalization of report generators ([`b6f8c31`](https://github.com/the-lean-crate/criner/commit/b6f8c31261f48945ab300904269dd9ecab43343e))
    - Fix computation of total wait time ([`88c55a3`](https://github.com/the-lean-crate/criner/commit/88c55a3c129622557fccd72964ffd28ee37d30da))
    - Enforce full-request timeout for downloads… ([`a9438c7`](https://github.com/the-lean-crate/criner/commit/a9438c75c783c17877861a92ff68c72f1cc1a26e))
    - Rename 'tree' to 'table' ([`c36b108`](https://github.com/the-lean-crate/criner/commit/c36b108c763270a3e5b3adc9c562e0a12646a00d))
    - Seems a query needs to get something from the row to be something ([`78d0cd8`](https://github.com/the-lean-crate/criner/commit/78d0cd84834662b8353a59d7f9fcef4d0f129adc))
    - First take on DB based markers to avoid regenerating reports… ([`14191a9`](https://github.com/the-lean-crate/criner/commit/14191a925eb041267838f75ad3c7fa0105a1b9a5))
    - Fix export sub-comman ([`e970749`](https://github.com/the-lean-crate/criner/commit/e97074920bbd4872c9380046e412321464fc72e0))
    - Fix keyname for task results (remove trailing colon) ([`e4d5aca`](https://github.com/the-lean-crate/criner/commit/e4d5acaf1b4f81b532b9b329f16e19c6cc575446))
    - Update to latest prodash ([`787c09b`](https://github.com/the-lean-crate/criner/commit/787c09b1a68d4869c7663de7cad47ef1b5d3aecd))
    - Better blocking indication and progress for change fetching ([`c2531ec`](https://github.com/the-lean-crate/criner/commit/c2531ec5a4ad1e68131795e81a0ed9e5284db029))
    - Visualize blocked connections for async access ([`a196b7d`](https://github.com/the-lean-crate/criner/commit/a196b7d72a996e92579a98addbaf1bdb497ffe1a))
    - In WAL mode, readers never fail with db-busy ([`b2dd4f6`](https://github.com/the-lean-crate/criner/commit/b2dd4f676de8482392edf2f8cacbda8fe624df65))
    - Automated busy handling only for non-async/free connections ([`264f84b`](https://github.com/the-lean-crate/criner/commit/264f84ba4118de5a5934fbd96883c07058cf8b7f))
    - Refactor ([`83faee3`](https://github.com/the-lean-crate/criner/commit/83faee39fe77f8a1304c0fea55a26b72520e5018))
    - Revert "Don't retry ourselves anymore" - let's retry ourselves ([`dc470c9`](https://github.com/the-lean-crate/criner/commit/dc470c9adeb6ec154fa559f1f4494b3dd408ccd5))
    - Don't retry ourselves anymore ([`ee33938`](https://github.com/the-lean-crate/criner/commit/ee33938835afcffcaf9f46a19d54eea2caabcbb8))
    - Fix last 'sqlite busy forever' issue ([`ad2aaa1`](https://github.com/the-lean-crate/criner/commit/ad2aaa1cf44f41f97d5eff5c9b9e356c64faaf5c))
    - Not using savepoints but transactions is the solution to WAL never resetting itself ([`ba6135f`](https://github.com/the-lean-crate/criner/commit/ba6135f1a6ecaf54be9a1967557a0aadf22ed47b))
    - Safer transaction commits thanks to retry ([`85f9a96`](https://github.com/the-lean-crate/criner/commit/85f9a96ec2f4446feea48659534bc129a3293e84))
    - Try to resolve the permanent database locked issue… ([`cdb225a`](https://github.com/the-lean-crate/criner/commit/cdb225a7d5549e4d84cf1dc2e8c9644fbe4203e9))
    - More elaborate busy handling - more wait time, exp. backoff ([`8a5d1c0`](https://github.com/the-lean-crate/criner/commit/8a5d1c09ccfc8b703cbada4e8518fe9a700d9e12))
    - Crash-save context query ([`f723422`](https://github.com/the-lean-crate/criner/commit/f723422f31d05dd0cb2151d71dc385d16b0fd1c0))
    - Finish re-implementation of fast transaction based fetch of changes ([`f68c69e`](https://github.com/the-lean-crate/criner/commit/f68c69eea144f38184b0581ba8403b54b2f95ae3))
    - Insert crate versions as part of a transaction ([`bf49aa4`](https://github.com/the-lean-crate/criner/commit/bf49aa4eb200abc76acc51e03eabf5614c4ba119))
    - Query for keys and values ([`c4dd947`](https://github.com/the-lean-crate/criner/commit/c4dd947f2547924c9a5b27794c09f3db59ceb177))
    - Simplified iterator ([`d10497b`](https://github.com/the-lean-crate/criner/commit/d10497b9c333a29ca1fd17b35d02d0e5f695a5ed))
    - Failed attempt for nicer iterator - lifetime impossible for me to express ([`a707553`](https://github.com/the-lean-crate/criner/commit/a707553e0edbe63f900c07d02417efd008c871c2))
    - Refactor ([`3a6b2d6`](https://github.com/the-lean-crate/criner/commit/3a6b2d6b30936e8f7b189deaea8eea00f3814740))
    - First use of cumbersome iterator ([`a40b22f`](https://github.com/the-lean-crate/criner/commit/a40b22f4bcc7bcc100e43ea1210b87aa5e9ed608))
    - A cumbersome iterator that could actually work… ([`ff80e1b`](https://github.com/the-lean-crate/criner/commit/ff80e1b12fc652b039cba237baeb32abd9ade916))
    - Iterator without discarding results ([`c75e2bb`](https://github.com/the-lean-crate/criner/commit/c75e2bbba750805c2983c33a0cd18295c018d301))
    - Sketch of iterator ([`33d4804`](https://github.com/the-lean-crate/criner/commit/33d48043896534b2b8429fca60b8cde856aa3c8e))
    - Refactor ([`a7f34a1`](https://github.com/the-lean-crate/criner/commit/a7f34a1aee5574343bbad0238eda7c888a4b89be))
    - Refactor ([`34695aa`](https://github.com/the-lean-crate/criner/commit/34695aa4329b1aca1b283234dac22eca0ee77ddb))
    - Refactor ([`d235bc8`](https://github.com/the-lean-crate/criner/commit/d235bc8b1fbd499510ff8764e45e2f0021cba981))
    - Refactor ([`eb7d308`](https://github.com/the-lean-crate/criner/commit/eb7d3086cb7a3263ce526b5a59e8e50c9a5f75f3))
    - Use Merge::merge in Tree::merge ([`b660529`](https://github.com/the-lean-crate/criner/commit/b66052904f714faa517883602c5f2ea23b578739))
    - Put all merge implementations to own module ([`13eeb16`](https://github.com/the-lean-crate/criner/commit/13eeb16972bbf01066e5308071cf3f4442b9e6a8))
    - Make 'merge' repeatable (and pass by reference) ([`756de4b`](https://github.com/the-lean-crate/criner/commit/756de4b6ea1c502ef1d5c2e0fb4078b3edb969b7))
    - Initial sketch for making 'merge' more available ([`b30099d`](https://github.com/the-lean-crate/criner/commit/b30099dc9259eaa99fefb8abca586874043c0d1d))
    - Make sure we don't loose changes in case of a DB failure ([`37b2b35`](https://github.com/the-lean-crate/criner/commit/37b2b3568aa167c55263b442ca63056d5a708cdd))
    - Move context update to the end of the hot loop for less stress… ([`7490045`](https://github.com/the-lean-crate/criner/commit/749004551776b3c8711f1d8a930cd08e98ce4814))
    - Let 'changes' share the same connection for less contention ([`0dd9dee`](https://github.com/the-lean-crate/criner/commit/0dd9dee9ce097a37d76260eb5966f7a64a90f688))
    - Refactor ([`618fd1b`](https://github.com/the-lean-crate/criner/commit/618fd1b17a03a08dd9b9f0f38bed96ab4e44e65b))
    - Bring down scheduling CPU time from 60s to 5s ([`2d4779f`](https://github.com/the-lean-crate/criner/commit/2d4779fb410f3a2a21c474a5ba86abbbbd85cfb4))
    - Wrap everything into retry_on_lock(…)… ([`3895a9a`](https://github.com/the-lean-crate/criner/commit/3895a9a4fee202991605a5c96088106747fa2771))
    - Notes… ([`a979bbf`](https://github.com/the-lean-crate/criner/commit/a979bbfbe013bc3fa4bfa81c35713ba45b41d5a1))
    - Handle sqlite write failures 'gracefully' with short waits ([`f93a1d0`](https://github.com/the-lean-crate/criner/commit/f93a1d0dfe2ccf6f05a3215701c6edfe3e0d8c2f))
    - Chain CPU tasks after download tasks, but… ([`19739f0`](https://github.com/the-lean-crate/criner/commit/19739f08d792ae946ae36ea9be2e0681f73872ed))
    - Cleanup ([`afef36a`](https://github.com/the-lean-crate/criner/commit/afef36aa63e446a484b810e03fd9ab54265fa5ba))
    - Use generic CPU bound agent ([`69e217e`](https://github.com/the-lean-crate/criner/commit/69e217e8e387cf206c9bd4b3c5043208e5733b91))
    - Implement Processor trait impl for Cpu bound tasks ([`4f2a0e4`](https://github.com/the-lean-crate/criner/commit/4f2a0e4790c8aa08d2e95b2a966e08047790a7f8))
    - Use generic processor for IO bound tasks - nice ([`b421fb9`](https://github.com/the-lean-crate/criner/commit/b421fb970971ad5fcd3fb93553f6fac169c5b03e))
    - Fix bug that would cause unprocessed default values to sneak in to the db ([`4ace5be`](https://github.com/the-lean-crate/criner/commit/4ace5bed151f31dea7f8df9b9e957e169a712328))
    - Migrate iobound code to 'agent' trait ([`cd3a074`](https://github.com/the-lean-crate/criner/commit/cd3a074e11d6f5bfe409bb74faef4c0cb9b00074))
    - Generalize task handling with trait ([`23be1f3`](https://github.com/the-lean-crate/criner/commit/23be1f3adc36fc2f626a7187f9a58b6cbb40b1e7))
    - Refactor ([`19a1a21`](https://github.com/the-lean-crate/criner/commit/19a1a21ab1e33cccdb89e86fa9daa7d5b57f7f0c))
    - Refactor ([`d44126e`](https://github.com/the-lean-crate/criner/commit/d44126ef111e2dc059b1e3637eb5403a6d9f9229))
    - Assure interval-futures don't ever abort… ([`3f503be`](https://github.com/the-lean-crate/criner/commit/3f503be700fa6c3e7d58c4ec43669e55b78570fc))
    - New things are at the end now, so let's process them first ([`e18f10a`](https://github.com/the-lean-crate/criner/commit/e18f10a6ea1f7ca56a30208cbdf22bdcccb8acc1))
    - Fix deadlock - haing a statement makes other calls on tree deadlock… ([`9928098`](https://github.com/the-lean-crate/criner/commit/9928098048653584d9346f89bc31ab0c31b805fe))
    - Use fully qualified task names ([`369ceff`](https://github.com/the-lean-crate/criner/commit/369ceff6d3f6e54ab0938d6644064aa7a14ceb33))
    - Starve out (and remove) all methods that didn't take a key ([`80db664`](https://github.com/the-lean-crate/criner/commit/80db664ebef501b722ec919750d30cb833ee4e24))
    - Refactor ([`f48ec7f`](https://github.com/the-lean-crate/criner/commit/f48ec7f2b6129a7b9ac8ef2c0c24c4ccdf3928d9))
    - Make all upserts more accessible ([`93bb637`](https://github.com/the-lean-crate/criner/commit/93bb6376c171a9880fd19c9e036e06e733cf3eca))
    - Use str keys where already possible ([`96c8be5`](https://github.com/the-lean-crate/criner/commit/96c8be5c1d5eb80f196c7f875f9f4cb83aaa8765))
    - Move all keying activity into keyed.rs… ([`8cfbb10`](https://github.com/the-lean-crate/criner/commit/8cfbb10146643dbd30442b0cf0fc42bf7ddc880c))
    - Refactor ([`0d9cde3`](https://github.com/the-lean-crate/criner/commit/0d9cde32559ad44057dcec51014690e6c0b9eebd))
    - Remove special case mapping from tree… ([`bf44a13`](https://github.com/the-lean-crate/criner/commit/bf44a13616b3c32fd7fbd1a7c8f51b211cba99f8))
    - Use String as backing for keys - we use them like this, always ([`d9aefe1`](https://github.com/the-lean-crate/criner/commit/d9aefe1cb30043be7ecbb823c4a41ec8761b90fa))
    - Finally it compiles again; terrible copy-mania; needs fixing ([`4b203ec`](https://github.com/the-lean-crate/criner/commit/4b203ecb492275ae6663315f9e803a08f6eef491))
    - Half way through removing all zero-copy ([`c11986d`](https://github.com/the-lean-crate/criner/commit/c11986d4bbb9169756640d551db4db1d053d1d29))
    - Experience dump ([`022a882`](https://github.com/the-lean-crate/criner/commit/022a882b57b52b13d25b30c27eed98e5f3e8ae11))
    - It nearly compiles without error, but has a weird new liftime error… ([`c411457`](https://github.com/the-lean-crate/criner/commit/c4114579959f6a24d3e005afc1c6e2f35726f7c9))
    - Tmp-  remove sled ([`e3a7b43`](https://github.com/the-lean-crate/criner/commit/e3a7b4371e5f3456a25b7e1340d52f9b803b7bdc))
    - Full database migration ([`300cc9c`](https://github.com/the-lean-crate/criner/commit/300cc9cfe531d0f2c6f9789609ba7b897de26f08))
    - Obtain length from sqlite as well, only iteration is missing ([`0a21856`](https://github.com/the-lean-crate/criner/commit/0a218562facd7abbaa1216b5eb9a4ec6a11fee99))
    - For completeness, use sqlite for currently unused reports tree ([`b8d5417`](https://github.com/the-lean-crate/criner/commit/b8d5417b4cb5f06f6f5a186cd671cdbba4c98d18))
    - Implement 'get()' ([`de40581`](https://github.com/the-lean-crate/criner/commit/de40581db3a799ea582ad306833b81f21a185993))
    - Support for upsert - turns out we never delete things… ([`b3d4cf2`](https://github.com/the-lean-crate/criner/commit/b3d4cf265ef70d959391d40510b236dbbe53ac31))
    - Don't swallow errors that silently ([`8c18e4c`](https://github.com/the-lean-crate/criner/commit/8c18e4c92445ba4638d396eef085e97b99e96ba3))
    - Fix database-locked issue - default behaviour is rollback, we want commit ([`bbccd9b`](https://github.com/the-lean-crate/criner/commit/bbccd9b1a5e64575565c1fae00232e19102a2076))
    - Add progress for crates.io fetches ([`012e305`](https://github.com/the-lean-crate/criner/commit/012e3059af58d23db6f006aeb1d2a2d403bb61b0))
    - Some more thoughts on raciness ([`39c5712`](https://github.com/the-lean-crate/criner/commit/39c57122080de5f92df6f773e85b3fc6b408ddc4))
    - Make read+write transactional (possibly nested) ([`88d09f8`](https://github.com/the-lean-crate/criner/commit/88d09f8bf540d0fb80bef3bde7e11dca134e2b70))
    - Implement update in sqlite ([`3cd3e05`](https://github.com/the-lean-crate/criner/commit/3cd3e050564bee1580bf5b035ce8f93edbdff737))
    - As there can be only one sqlite write, wait until nunlock… ([`234ca7d`](https://github.com/the-lean-crate/criner/commit/234ca7db7636a8abbcedd607e1372449dcec85f1))
    - Note about busy loop ([`008e726`](https://github.com/the-lean-crate/criner/commit/008e726bc65fae7c27610a845abb7a11d4ea95e1))
    - Implement a slow insert for sqlite (on top of sled) ([`f3d48ff`](https://github.com/the-lean-crate/criner/commit/f3d48ffe21f612b33d5c5e5f9e6394b8deddbbb2))
    - Refactor ([`faf4ff7`](https://github.com/the-lean-crate/criner/commit/faf4ff737283361028eaa0b52046d6aefe1980ea))
    - Also provide access to sqlite from each tree ([`9062795`](https://github.com/the-lean-crate/criner/commit/9062795ae574731cb08bf1ac9293b626470693ad))
    - Initialize and configure an sqlite database as well ([`9c08959`](https://github.com/the-lean-crate/criner/commit/9c08959e4facc34639dc695bdcb23f0e9952c702))
    - Refactor ([`735d56a`](https://github.com/the-lean-crate/criner/commit/735d56afed994edee452d405aa325cc90b4fab24))
    - Refactor ([`b83139b`](https://github.com/the-lean-crate/criner/commit/b83139b396623dceab680505da3cadfb2c605269))
    - Refactor ([`cf89293`](https://github.com/the-lean-crate/criner/commit/cf892934e474fd2a497eca89d801b23c06e28e2e))
    - Migration to 'forget' previous extraction tasks ([`f630cc7`](https://github.com/the-lean-crate/criner/commit/f630cc7e6fd1e5cde7da35e373656d0525c49b6a))
    - Finish writing of tar exraction results ([`321b5f3`](https://github.com/the-lean-crate/criner/commit/321b5f30d97288108472dc498f7e552bbb1b640a))
    - Frame for exporting download result ([`8f7c294`](https://github.com/the-lean-crate/criner/commit/8f7c294379a05e889f03a26da19888efff2867ba))
    - Also store dependencies of crate versions ([`fa3f8bf`](https://github.com/the-lean-crate/criner/commit/fa3f8bfefc9b8d2f52be86bb9417b8b35e5abc8c))
    - First part of exporting crate versions ([`ee2dfa5`](https://github.com/the-lean-crate/criner/commit/ee2dfa5539ee455a1fce43a4ca4f0fa84004005c))
    - Export runtime statistics ([`e606b75`](https://github.com/the-lean-crate/criner/commit/e606b759abc459b7ccce8dd13465f065e7b4ac2a))
    - Refactor ([`cbbf542`](https://github.com/the-lean-crate/criner/commit/cbbf542e12d08f955381e8167e5725873b7c580f))
    - Store errors as child objects ([`cf339bf`](https://github.com/the-lean-crate/criner/commit/cf339bf32fbde0eb2a85d0b35b265d2377febded))
    - More foreign key experimentation ([`472eef0`](https://github.com/the-lean-crate/criner/commit/472eef0c9c819605c72fdbaf1ad82c531679091b))
    - Refactor ([`dc8c63b`](https://github.com/the-lean-crate/criner/commit/dc8c63be5e156ed627a3be1f7636432a1986037c))
    - Prepare for first dependent table/subobject ([`491fb95`](https://github.com/the-lean-crate/criner/commit/491fb95fae4bb5ec6c52c52d90ad9b42e578d74a))
    - Store all non-enum fields of Task ([`351463f`](https://github.com/the-lean-crate/criner/commit/351463f79ea46c99b982afcb0dcd023a8309ae05))
    - Fix trait bound lifetime thanks to stackoverflow. ([`d53d040`](https://github.com/the-lean-crate/criner/commit/d53d040dd0dbd50bb96105e314c3a924c11ea0c3))
    - Plan work ([`852d0bc`](https://github.com/the-lean-crate/criner/commit/852d0bc19c22b8231fec46d85487a999f1da3afe))
    - First draft of Task conversion ([`e1768af`](https://github.com/the-lean-crate/criner/commit/e1768af1bf6941c8076a3214c1f2daf3fe8ac028))
    - Refactor ([`90b86e1`](https://github.com/the-lean-crate/criner/commit/90b86e12d6225c1666e7ee47c24ce6b8ea37b36a))
    - Successful insertion of the first data type ([`2b20a9a`](https://github.com/the-lean-crate/criner/commit/2b20a9a953e491cf7695172c997a7b5a8fcaee9e))
    - Frame for exporting an sqlite database into a clearer form ([`0394e86`](https://github.com/the-lean-crate/criner/commit/0394e86193904018ef082d7e06e895607c6b7c1f))
    - Keep row-ids ([`3a15b62`](https://github.com/the-lean-crate/criner/commit/3a15b62f0365a22a384e8c3e183c91588ddfebfa))
    - WITH_ROWID is actually bigger ([`57324f9`](https://github.com/the-lean-crate/criner/commit/57324f91f7fef58ba7ca14fefe5b5c425a1eb3f9))
    - Try one big transaction ([`92a0a73`](https://github.com/the-lean-crate/criner/commit/92a0a73d539a1e63f1e653052cf6039202cc0763))
    - First trial to see how fast sqlite can store blobs without transactions ([`d5ce7d7`](https://github.com/the-lean-crate/criner/commit/d5ce7d731483a3a9d2c46e133ae3eda00bd8e25e))
    - Remove task ([`a3a7243`](https://github.com/the-lean-crate/criner/commit/a3a7243c769bb6c8183946327b362fa3a561800f))
    - Refactor ([`a7fdfcf`](https://github.com/the-lean-crate/criner/commit/a7fdfcf4bdcfb57a7128fef4aeff821a37d2597f))
    - Add InProgress state change, to avoid duplicate scheduling ([`73515d9`](https://github.com/the-lean-crate/criner/commit/73515d9654d9ed77d77d7c7d9e77c6c1fea9be0b))
    - Fix performance regression due to debug code executed in all the cases ([`dc17ff8`](https://github.com/the-lean-crate/criner/commit/dc17ff8613e4b51d151bcaab7f982c12e7b0fa96))
    - Migration for fixing storage type in 'results' tree. ([`ab21832`](https://github.com/the-lean-crate/criner/commit/ab21832b49fc1043375bcd01eba1dc693d36f565))
    - Fix critical bug that caused insertion items to be written to DB… ([`f73cb40`](https://github.com/the-lean-crate/criner/commit/f73cb40cdd5f43dba0ff067caae37a0ae69c4751))
    - Better debugging when migration fails ([`f08362a`](https://github.com/the-lean-crate/criner/commit/f08362a21c988d9fa23e9cd796ea7d0776156dea))
    - Cleanup ([`2132716`](https://github.com/the-lean-crate/criner/commit/2132716e14f3a5d94eeea9fc9d278051d4daabde))
    - Try rmp-serde roundtrips - works ([`d8eb8c7`](https://github.com/the-lean-crate/criner/commit/d8eb8c7c66542eb8c87ceef899504fa2255c69ae))
    - Fix migrations for latest acid-store version ([`c2f5cba`](https://github.com/the-lean-crate/criner/commit/c2f5cbabdab0514a79cd6fdaf631c2ddde6c6ca1))
    - Update dependencies ([`ec0ebe9`](https://github.com/the-lean-crate/criner/commit/ec0ebe955decf6c7fd3c6b8546a447963df6ef2d))
    - Failed migration panics now reveal the type that failed ([`de0e3a9`](https://github.com/the-lean-crate/criner/commit/de0e3a905bfe6951eec08d235c4709070ca56729))
    - Transfer multiple trees in parallel (sled -> sqlite) ([`befa6eb`](https://github.com/the-lean-crate/criner/commit/befa6ebbadd6b7ded7c82b6fb702b4d29e229d90))
    - First step towards handling in-progress…merging of failures needs… ([`694d59f`](https://github.com/the-lean-crate/criner/commit/694d59f70d057b9ba27e0c16d2376cd688b4bcda))
    - Lower sled cache to see if that is noticable ([`7f42a67`](https://github.com/the-lean-crate/criner/commit/7f42a673c76e196fd0785cefd3adbea2eff69ad1))
    - Upgade sled to version with more efficient memory handling ([`6e4c803`](https://github.com/the-lean-crate/criner/commit/6e4c803f837a0b249138db7ef81039622c3ca27c))
    - Nicer size dislpay ([`3bd6a60`](https://github.com/the-lean-crate/criner/commit/3bd6a601401a46ef16bfaee04ad89e599adaf639))
    - Refact ([`6ed1297`](https://github.com/the-lean-crate/criner/commit/6ed1297750f5992ae2696d69041e8031a171e260))
    - Committing every 100 objects is even better ([`fa5be91`](https://github.com/the-lean-crate/criner/commit/fa5be917dc46d1f1bd56a78de9a78031f46c27c0))
    - Try committing every 1000 objects; try re-opening existing DBs ([`c9b79b6`](https://github.com/the-lean-crate/criner/commit/c9b79b6a116a1b42ded9e5060dc13376c8d92f2e))
    - Try sqlite store for acid-store, directory is too slow for our workload ([`e293818`](https://github.com/the-lean-crate/criner/commit/e293818b6a06a16ee6d9aac9cb052cbc165ab9bb))
    - Show additional files/databases ([`8b382be`](https://github.com/the-lean-crate/criner/commit/8b382be4f5418bee19bd005a1835e70f091ead4e))
    - Prepare trying out acid-store ([`77cd479`](https://github.com/the-lean-crate/criner/commit/77cd47944c287ae7c1ab2f56cc105a1d179f66a5))
    - Actually allow ourselves to use the Ref version of Cow's ([`7537784`](https://github.com/the-lean-crate/criner/commit/7537784a2c4cfef028a6f0c38e7504d163e86cdb))
    - Enable gzip; enable (for now) hardcoded timeout ([`74f4442`](https://github.com/the-lean-crate/criner/commit/74f444258ae83200dd9fee776d967043d035b0b9))
    - Refactor ([`f8101c4`](https://github.com/the-lean-crate/criner/commit/f8101c4ab1a6849eae70fafe0a44b1a801a3e653))
    - Cleanup ([`8e7d8a1`](https://github.com/the-lean-crate/criner/commit/8e7d8a14254af7462524cd7e38d1ddb448520d33))
    - Extract previously processed results from DB - not easy; plus alleged… ([`856e584`](https://github.com/the-lean-crate/criner/commit/856e5842e9d9eca316b6b7d435e15fdbc6706814))
    - Remove emojies - they don't seem to draw well in prodash ([`1523873`](https://github.com/the-lean-crate/criner/commit/1523873acbaa55a7f7f6ee621efaa2573b271da8))
    - Don't open up the reports try while it is not used ([`6b3d399`](https://github.com/the-lean-crate/criner/commit/6b3d3999a7985ccaee2abcc30c7cde93fe54d0e4))
    - Refactor ([`293e540`](https://github.com/the-lean-crate/criner/commit/293e5401850716fac13c6a6ddc8914336d65ba10))
    - Control intervals from the command-line ([`d478bc5`](https://github.com/the-lean-crate/criner/commit/d478bc5f539a19632aaccee6d1218e4e653fe10c))
    - Document grave bug that shouldn't be forgotten ([`2270261`](https://github.com/the-lean-crate/criner/commit/2270261117c3d994c1fef19869a16f40c5599b79))
    - Cleanup ([`d47906f`](https://github.com/the-lean-crate/criner/commit/d47906f4153f5f17ea5132e32509034fc4fcde0c))
    - Refactor ([`d0ddd48`](https://github.com/the-lean-crate/criner/commit/d0ddd4884dec54197c91cce36e708062e4af35c4))
    - Fix progress looks ([`4166189`](https://github.com/the-lean-crate/criner/commit/4166189d7d94b908020180189a78be4e1818faf6))
    - Bring back facilities to store skiplist in Sled (without using it) ([`731aa14`](https://github.com/the-lean-crate/criner/commit/731aa14a8c6a05152e762ce049a1e9913c690643))
    - Fix performance issue - no need to create the directory ahead of time ([`5732915`](https://github.com/the-lean-crate/criner/commit/5732915a856806060f343d194e4a6eada60c70ef))
    - Revert "Avoid work more quickly, not using symlinks" ([`9437443`](https://github.com/the-lean-crate/criner/commit/94374435f45ce43a34170072c2b61ac8e10d6c10))
    - Revert "cleanup" ([`f1e0bbb`](https://github.com/the-lean-crate/criner/commit/f1e0bbbe07fa70ea67f0e0516fc9d3ef6247f2b4))
    - Revert "Fix performance issue - it did too much work without needing it" ([`7ef9b1d`](https://github.com/the-lean-crate/criner/commit/7ef9b1da40497d83a7541f570a721629944744b3))
    - Fix performance issue - it did too much work without needing it ([`d440e3a`](https://github.com/the-lean-crate/criner/commit/d440e3a88bb96b70afc3ddab2e3104b829aa1768))
    - Cleanup ([`95c0116`](https://github.com/the-lean-crate/criner/commit/95c01160ba607f94955f0dcc61d20cd93ee12487))
    - Avoid work more quickly, not using symlinks ([`af09264`](https://github.com/the-lean-crate/criner/commit/af0926447a62a62f245d33a82a7790a312c0ff3b))
    - Don't fail on missing simlinks ([`9de68fe`](https://github.com/the-lean-crate/criner/commit/9de68fe742dbfd1566c60cac4b4ebd732c2488d8))
    - Refactor - it's not worth just for progress… ([`5e7476c`](https://github.com/the-lean-crate/criner/commit/5e7476cad0ee05c7639dd8c866dffd3c5ea6f465))
    - All this just to pass a custom progress… ([`b346c24`](https://github.com/the-lean-crate/criner/commit/b346c248f7a51a08ce9ec5c1c999d55c9e2b8576))
    - Use the futures threadpool for cpu-o bound processors ([`d427073`](https://github.com/the-lean-crate/criner/commit/d427073bf372a025f8f6c756b7f41c77a67d15b9))
    - Use async-std for all IO (as we have a bigger threadpool there) ([`518c32d`](https://github.com/the-lean-crate/criner/commit/518c32dec21690c3bb0659c3549af5ffbac3a43f))
    - Now the channel handling should prevent anyone from blocking ([`0076678`](https://github.com/the-lean-crate/criner/commit/00766784092ee73198c35f662b26c5367847fc5e))
    - Need to run on tokio-rt to use tokio fs ([`b71fbc0`](https://github.com/the-lean-crate/criner/commit/b71fbc03e23b6106e026dd907941959af396e18a))
    - Multi-threading for report generation and non-blocking io ([`7f1a2be`](https://github.com/the-lean-crate/criner/commit/7f1a2befb77d387f7e4a77de0002a0f6e21910ec))
    - Spawn cpu+output  bound processors (for now dummy ones) ([`896de2b`](https://github.com/the-lean-crate/criner/commit/896de2b1e52de55beaf73107b92dbea509715d78))
    - Cleanup running of processing code; make it more useful and efficient ([`4110ca0`](https://github.com/the-lean-crate/criner/commit/4110ca0f31338a8f749885c820a326144f8a1e91))
    - Merge branch 'what_I_need' ([`ff3ba51`](https://github.com/the-lean-crate/criner/commit/ff3ba513ef5bf06a705ea930b7f9ced78aca5169))
    - Actually it does make progress, but only one can iterate at a time ([`c1614fb`](https://github.com/the-lean-crate/criner/commit/c1614fb50a155a2a2631c57d3caa0f3bd22b92a3))
    - A version that doesn't spawn processors, but can't make progress ([`c4419f3`](https://github.com/the-lean-crate/criner/commit/c4419f32ac0752b57a1dd2af92c0bec9ba450253))
    - I would like to use sled across awaits, which needs Send with Spawn ([`30daa56`](https://github.com/the-lean-crate/criner/commit/30daa56f1f19213bce59a0599986eab675021493))
    - Cleanup ([`4da0b4c`](https://github.com/the-lean-crate/criner/commit/4da0b4c5e67395e48362ce0ab0826d05da12a2ec))
    - Place reports outside of assets ([`e3cd2d1`](https://github.com/the-lean-crate/criner/commit/e3cd2d12afb38a514f3a341fd1009c8fe9b06121))
    - Careful when creating files ([`e6396d0`](https://github.com/the-lean-crate/criner/commit/e6396d00321c6c7771495ae937f92b0b22f4fa1c))
    - First report hello world - just that alone weighs 850MB on disk ([`4e31f90`](https://github.com/the-lean-crate/criner/commit/4e31f902d547d4bb4dd01aaca3390f8b42bd8712))
    - Frame for the reporting stage - humble beginnings ([`73573aa`](https://github.com/the-lean-crate/criner/commit/73573aab8cbce2c89fd3f0213348716fe344c792))
    - Fancy emojies break the GUI ([`568cff1`](https://github.com/the-lean-crate/criner/commit/568cff168336160c8f11fa70cff40df66ee1229f))
    - Don't change the name for quick tasks… ([`a0209b8`](https://github.com/the-lean-crate/criner/commit/a0209b8d61df75d52e840d1e4ac0b607ff92f8b6))
    - And now extract tar processing is armed and ready ([`000254f`](https://github.com/the-lean-crate/criner/commit/000254f243d3ba73441906cf828caef3e472f427))
    - Some more progress information ([`db30c9e`](https://github.com/the-lean-crate/criner/commit/db30c9ed93aacc2216aca8f5bee557db866a9a77))
    - Keep interesesting files in whole ([`72df693`](https://github.com/the-lean-crate/criner/commit/72df693fc24f7da3bbe1ae0401f6d784e1ccc241))
    - Store more entry information ([`959ecae`](https://github.com/the-lean-crate/criner/commit/959ecaec47db6bc4b5fddf4490bde72eeb446c56))
    - Now we store results with minimal data, too ([`c17b87b`](https://github.com/the-lean-crate/criner/commit/c17b87bbab5f7df5fb4fa515a0671a9032f65cd9))
    - Save successful io processes ([`6ae64e8`](https://github.com/the-lean-crate/criner/commit/6ae64e8f168f3a674847ddf2cc2eb011c22fa199))
    - Right before the CPU processor actually does something ([`69ca5a1`](https://github.com/the-lean-crate/criner/commit/69ca5a12fa0405dabf9942941d29c5f26f9d4b37))
    - Migration to do something with assets ([`95f9bca`](https://github.com/the-lean-crate/criner/commit/95f9bcaa25866e745f5c27b07bce0b23ee27a126))
    - Provide cpu-bound processor with all information it needs ([`3c75719`](https://github.com/the-lean-crate/criner/commit/3c75719b18af4e54c54fe6eead132282b2340f26))
    - Forgot to write the actual task result for download tasks! ([`5303bde`](https://github.com/the-lean-crate/criner/commit/5303bde124a5397cccbb9d05f04a49e8aecaa28c))
    - Now task scheduling would do something with CPU queues ([`fa90b52`](https://github.com/the-lean-crate/criner/commit/fa90b52d0c61e23d79bcf82ff31356e8d23c5037))
    - First step towards scheduling CPU bound tasks ([`f3fb97e`](https://github.com/the-lean-crate/criner/commit/f3fb97e4a60bd7995112e4f8045ecc6aa9fdbcb9))
    - Prepare for CPU bound processors ([`a928d27`](https://github.com/the-lean-crate/criner/commit/a928d274eeb72003de43daf5cf54b041ab438ecd))
    - Retry failed tasks within limits ([`bb817f5`](https://github.com/the-lean-crate/criner/commit/bb817f5f85611b2c6acb93d4fb12a72f76aaf692))
    - Use nicer looking version of prodash ([`a1eaa41`](https://github.com/the-lean-crate/criner/commit/a1eaa4119457b9e5d50f3386bf5105424c3caea3))
    - Tune the stage to be less wasteful… ([`29e31a2`](https://github.com/the-lean-crate/criner/commit/29e31a2265832e4b5a7826734e83c154cb8c708b))
    - Let processing stage handle its own workers ([`d8d640d`](https://github.com/the-lean-crate/criner/commit/d8d640ddd3ebf6cd264f86d5fd3d2b8ac4ad944d))
    - Don't buffer when downloading, but write chunks ([`2137254`](https://github.com/the-lean-crate/criner/commit/21372546cf4eadb9ad725f98bfcde67286277f54))
    - Make stages clear in structure ([`32fafc0`](https://github.com/the-lean-crate/criner/commit/32fafc00a53188d06a9bf5aee0e48d64bb771337))
    - Extract engine runner ([`cdd2c0e`](https://github.com/the-lean-crate/criner/commit/cdd2c0ee03d81e6e09c52ffe191b59bd8ba33c79))
    - Refactor work processors ([`0f8d479`](https://github.com/the-lean-crate/criner/commit/0f8d4797ec278cc0485a49ffd1946f0f28f80fa0))
    - Always replace existing versions - there might be yank updates ([`fc062a7`](https://github.com/the-lean-crate/criner/commit/fc062a7cb58682a9a0732eb165f3e83a8bbcac28))
    - Be sure to set the workers progress back to idle, or it appears stuck ([`65a5658`](https://github.com/the-lean-crate/criner/commit/65a5658bed423aa4c0af9c272baee8df2b2232f6))
    - Minor cleanup ([`8857886`](https://github.com/the-lean-crate/criner/commit/88578862f39d9fc03de3caf2f226003ca3ff72ce))
    - Fix crash - by-ref doesn't always work ([`3ce0302`](https://github.com/the-lean-crate/criner/commit/3ce0302b42669a6202fc72aa7b27bc86d40a45a0))
    - Switch to new sled version (master) ([`89187bb`](https://github.com/the-lean-crate/criner/commit/89187bba26f6f860749107b63984d92be759fd99))
    - Store assets in a more structured form ([`a1b43a0`](https://github.com/the-lean-crate/criner/commit/a1b43a00ae1ddf976d6ddc8429bc9785122a12b4))
    - First migration ([`fd30e97`](https://github.com/the-lean-crate/criner/commit/fd30e97e55dd37b7e8e6e9ae979d56ac6cbfadbd))
    - Initial version of migration command ([`b149866`](https://github.com/the-lean-crate/criner/commit/b1498662841844b451c3240f340224d35116d9f9))
    - Use bleeding edge sled to check improvements ([`0642fe4`](https://github.com/the-lean-crate/criner/commit/0642fe4bc590360972e1e4ed84617e9f56c2a470))
    - Keep track only of download meta-data, not the data itself ([`e240423`](https://github.com/the-lean-crate/criner/commit/e240423422578c42d6f16cf2d0f73c436ea3bfd8))
    - Store downloads only in assets directory, now part of the DB ([`dc4d7aa`](https://github.com/the-lean-crate/criner/commit/dc4d7aa59539d4c0c23cfa80624061685916f392))
    - Add CI badges ([`7e2feb5`](https://github.com/the-lean-crate/criner/commit/7e2feb574411cae64a7b48158e3ad277a6eebb38))
    - Prepare criner-only CLI ([`4d5a235`](https://github.com/the-lean-crate/criner/commit/4d5a2354b90ea9f243cae8a248f2ca8fcc36dc44))
</details>

## v0.1.0 (2020-03-20)

