[private]
default:
    @just --list

# Count lines of code
sloc:
    tokei

# Run cargo fmt in check mode
fmt:
    cargo fmt --all -- --check

# Lint
clippy:
    cargo clippy

# Check for unused dependencies
shear:
    cargo shear

# Run the tests
test:
    cargo test --all

# Everything CI runs, except the package size
tests: fmt clippy shear test

# Check that the packages stay small, needs cargo-diet
diet:
    cargo diet -n --package-size-limit 15KB
    cd criner && cargo diet -n --package-size-limit 20KB
    cd criner-waste-report && cargo diet -n --package-size-limit 20KB

# Pull the crates.io db-dump, which is updated every 24h, continuing a partial download
update-crate-db:
    curl -fL -C - --progress-bar -o crates-io-db-dump.tar.gz https://static.crates.io/db-dump.tar.gz
