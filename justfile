[private]
default:
    @just --list

# Count lines of code
sloc:
    tokei

# Run cargo fmt in check mode
fmt:
    cargo fmt --all -- --check

# Run clippy
clippy:
    cargo clippy

# Check for unused dependencies
shear:
    cargo shear

# Run the tests
test:
    cargo test --all

# Formatting, lints, unused dependencies and package sizes, needs cargo-shear and cargo-diet
lint: fmt clippy shear diet

# Everything CI runs
tests: lint test

# Check that the packages stay small
diet:
    cargo diet -n --package-size-limit 15KB
    cd criner && cargo diet -n --package-size-limit 27KB
    cd criner-waste-report && cargo diet -n --package-size-limit 20KB

# Check every library crate's API against its last published version, needs cargo-semver-checks
semver-check:
    cargo semver-checks check-release --workspace

# Pull the crates.io db-dump, which is updated every 24h, continuing a partial download
update-crate-db:
    curl -fL -C - --progress-bar -o crates-io-db-dump.tar.gz https://static.crates.io/db-dump.tar.gz
