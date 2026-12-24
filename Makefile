.PHONY: all
all: check test

.PHONY: check
check:
	cargo clippy --no-default-features -- -D warnings
	cargo clippy --no-default-features --features base64 -- -D warnings
	cargo clippy --no-default-features --features languages -- -D warnings
	cargo clippy --no-default-features --features scripts -- -D warnings
	cargo clippy --no-default-features --features slices -- -D warnings
	cargo clippy --all-features -- -D warnings
	cargo fmt --all -- --check

.PHONY: test
test:
	cargo test --no-default-features
	cargo test --no-default-features --features base64
	cargo test --no-default-features --features languages
	cargo test --no-default-features --features scripts
	cargo test --no-default-features --features slices
	cargo test --all-features
