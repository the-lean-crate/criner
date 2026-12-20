.PHONY : tests build

help:  ## Display this help
	@awk 'BEGIN {FS = ":.*##"; printf "\nUsage:\n  make \033[36m<target>\033[0m\n"} /^[a-zA-Z_-]+:.*?##/ { printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2 } /^##@/ { printf "\n\033[1m%s\033[0m\n", substr($$0, 5) } ' $(MAKEFILE_LIST)


EXECUTABLE = target/debug/criner
RELEASE_EXECUTABLE = target/release/criner
RUST_SRC_FILES = $(shell find src criner/src -name "*.rs") Cargo.lock
bare_index_path = index-bare

DB = criner.db

$(bare_index_path):
	mkdir -p $(dir $@)
	git clone --bare https://github.com/rust-lang/crates.io-index $@

$(EXECUTABLE): $(RUST_SRC_FILES)
	cargo build

$(RELEASE_EXECUTABLE): $(RUST_SRC_FILES)
	cargo build --release

##@ Meta

nix-shell-macos: ## Enter a nix-shell able to build on macos
	nix-shell -p pkg-config openssl libiconv darwin.apple_sdk.frameworks.Security darwin.apple_sdk.frameworks.SystemConfiguration zlib

sloc: ## Count lines of code, without tests
	tokei -e '*_test*'

##@ Running Criner

fetch-only: $(RELEASE_EXECUTABLE) $(bare_index_path) ## Run the fetch stage once
		$(RELEASE_EXECUTABLE) mine -c $(bare_index_path) -F 1 -P 0 $(DB)
process-only: $(RELEASE_EXECUTABLE) $(bare_index_path) ## Run the processing stage once
		$(RELEASE_EXECUTABLE) mine -c $(bare_index_path) --io 10 --cpu 2  -F 0 -P 1 $(DB)
process-only-nonstop: $(RELEASE_EXECUTABLE) $(bare_index_path) ## Run the processing stage continuously
		$(RELEASE_EXECUTABLE) mine -c $(bare_index_path) --io 10 --cpu 2  -F 0 -p 5min $(DB)
mine-nonstop: $(RELEASE_EXECUTABLE) $(bare_index_path) ## Run all operations continuously, fully automated
		ulimit -n 512; $(RELEASE_EXECUTABLE) mine -c $(bare_index_path) --io 10 --cpu 1 -d 3:00 $(DB)
mine-nonstop-logonly: $(RELEASE_EXECUTABLE) $(bare_index_path) ## Run all operations continuously, fully automated, without gui
		ulimit -n 512; $(RELEASE_EXECUTABLE) mine --no-gui -c $(bare_index_path) --io 10 --cpu 1 $(DB)
mine-2min-logonly: $(RELEASE_EXECUTABLE) $(bare_index_path) ## Run all operations continuously, painfully often, and for two minutes only
		ulimit -n 512; $(RELEASE_EXECUTABLE) mine --time-limit 2min --no-gui -c $(bare_index_path) --io 10 --cpu 1 -f 10s -p 10s $(DB)

##@ Testing

clippy: ## Run cargo clippy
	cargo clippy

fmt: ## Run cargo fmt in check mode
	cargo fmt --all -- --check

shear: ## Check for unused dependencies
	cargo shear

tests: fmt clippy shear ## Run all tests we have
	cargo check --all --tests
	cd criner-waste-report && cargo check --tests
	cargo test --all

##@ Dataset

crates-io-db-dump.tar.gz:
	curl --progress https://static.crates.io/db-dump.tar.gz > $@

update-crate-db: crates-io-db-dump.tar.gz ## Pull all DB data from crates.io - updated every 24h

