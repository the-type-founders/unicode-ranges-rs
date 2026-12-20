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
	wasm-pack build --scope the-type-founders --target web --out-name unicode_ranges wasm
	# The package is named after the crate it is for, not after the one that makes it.
	cd wasm/pkg && npm pkg set name=@the-type-founders/unicode-ranges

.PHONY: wasm-test
wasm-test:
	wasm-pack test --headless --chrome wasm
