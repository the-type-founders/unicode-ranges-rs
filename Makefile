.PHONY: all
all: check test

.PHONY: check
check:
	cargo clippy -- -D warnings
	cargo clippy --all-features -- -D warnings
	cargo fmt --all -- --check

.PHONY: test
test:
	cargo test
	cargo test --all-features
