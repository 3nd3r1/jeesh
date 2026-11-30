.PHONY: help check lint fmt test

help: ## Show available targets
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

check: lint test ## Run linters and unit tests

lint: ## Run clippy and rustfmt check
	@command -v cargo >/dev/null || { echo "cargo not found; run inside nix-shell"; exit 1; }
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings

fmt: ## Format Rust files
	@command -v cargo >/dev/null || { echo "cargo not found; run inside nix-shell"; exit 1; }
	cargo fmt --all

test: ## Run Rust tests
	@command -v cargo >/dev/null || { echo "cargo not found; run inside nix-shell"; exit 1; }
	cargo test
