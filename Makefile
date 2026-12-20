.PHONY: all
all: check test

.PHONY: check
check:
	cargo clippy --no-default-features -- -D warnings
	cargo clippy --no-default-features --features base64 -- -D warnings
	cargo clippy --no-default-features --features languages -- -D warnings
	cargo clippy --no-default-features --features scripts -- -D warnings
	cargo clippy --all-features -- -D warnings
	cargo clippy --package unicode-ranges-wasm -- -D warnings
	cargo fmt --all -- --check

.PHONY: test
test:
	cargo test --no-default-features
	cargo test --no-default-features --features base64
	cargo test --no-default-features --features languages
	cargo test --no-default-features --features scripts
	cargo test --all-features

.PHONY: wasm-build
wasm-build:
	./wasm-build.sh

.PHONY: wasm-test
wasm-test:
	wasm-pack test --headless --chrome wasm
