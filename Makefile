.PHONY: build run editor examples fmt lint test check go clean

# What runs games: target/release/lumen.
build:
	cargo build --release -p lumen

# make run EXAMPLE=60_rpg
EXAMPLE ?= 60_rpg

run: build
	./target/release/lumen examples/$(EXAMPLE)

editor:
	cargo run --release -p studio -- examples/$(EXAMPLE)

# Runs every example for a few seconds without a window. One that is still running
# then has not failed, and is stopped, which `timeout` answers with 124.
examples: build
	@ls -d examples/*/ | xargs -P 4 -I {} sh -c '\
		output=$$(LUMEN_HEADLESS=1 timeout 3 ./target/release/lumen {} 2>&1); status=$$?; \
		if [ $$status = 124 ] || [ $$status = 0 ]; then echo "ok    {}"; \
		else echo "FAIL  {}"; echo "$$output"; exit 1; fi'

fmt:
	cargo fmt --all --check

lint:
	cargo clippy --workspace --all-targets -- -D warnings

# The engine on its own: its tests start `lumen`, and the editor's program may not take its place.
test:
	cargo test --release -p lumen
	cargo test --release -p studio -p studio-core

check: fmt lint test examples

# The Go version, which needs SDL2, and Ghost in ../ghost.
go:
	cd go && go build -o ../dist/lumen ./cmd

clean:
	rm -rf target dist
