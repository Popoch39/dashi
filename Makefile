# Cargo jobs, such as `make check JOBS=4` on a machine with little memory.
CARGO_JOBS := $(if $(JOBS),-j $(JOBS))
UMAMI := docker compose -f dev/umami/compose.yml

.PHONY: check fmt typecheck lint test run umami umami-stop screenshots release

## Everything a change has to pass.
check: fmt typecheck lint test

fmt:
	cargo fmt --check

typecheck:
	cargo check --all-targets --locked $(CARGO_JOBS)

lint:
	cargo clippy --all-targets --locked $(CARGO_JOBS) -- -D warnings

test:
	cargo test --workspace --locked $(CARGO_JOBS)

run:
	cargo run --locked $(CARGO_JOBS)

## Starts a local Umami with sample data, or refreshes its data, and prints how to connect to it.
umami:
	$(UMAMI) run --rm seed

## Stops it and deletes its data.
umami-stop:
	$(UMAMI) --profile seed down --volumes

## Draws every screen in both themes to target/screenshots, without opening a window. Needs a GPU.
screenshots:
	SCREENSHOTS=$(CURDIR)/target/screenshots cargo test --locked $(CARGO_JOBS) -p dashi --test app -- --ignored screenshots

## Releases what main has, such as make release VERSION=minor, or patch, major or 0.2.0.
release:
	script/release $(VERSION)
