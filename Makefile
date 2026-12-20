.PHONY: all
all: check test

.PHONY: check
check:
	cargo clippy --no-default-features -- -D warnings
	cargo clippy --no-default-features --features base64 -- -D warnings
	cargo clippy --no-default-features --features languages -- -D warnings
	cargo clippy --no-default-features --features scripts -- -D warnings
	cargo clippy --no-default-features --features wasm -- -D warnings
	cargo clippy --all-features -- -D warnings
	cargo fmt --all -- --check

.PHONY: test
test:
	cargo test --no-default-features
	cargo test --no-default-features --features base64
	cargo test --no-default-features --features languages
	cargo test --no-default-features --features scripts
	cargo test --no-default-features --features wasm
	cargo test --all-features

.PHONY: wasm-build
wasm-build:
	wasm-pack build --scope the-type-founders --target web -- --no-default-features --features wasm

.PHONY: wasm-test
wasm-test:
	wasm-pack test --headless --chrome -- --no-default-features --features wasm
