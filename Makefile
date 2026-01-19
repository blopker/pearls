.PHONY: build release test check clean install uninstall fmt lint run help

# Default target
all: build

# Build debug version
build:
	cargo build

# Build release version
release:
	cargo build --release

# Run tests
test: check
	cargo test

# Run clippy and check
check:
	cargo check
	cargo clippy -- -D warnings

# Format code
fmt:
	cargo fmt

# Format check (CI)
fmt-check:
	cargo fmt -- --check

# Clean build artifacts
clean:
	cargo clean

# Install to ~/.cargo/bin
install: release
	cargo install --path .

# Uninstall
uninstall:
	cargo uninstall pearls

# Run debug build with arguments (usage: make run ARGS="list --status open")
run:
	cargo run -- $(ARGS)

# Show issue stats
stats:
	./target/debug/pearl stats

# List open issues
issues:
	./target/debug/pearl list --status open

# Show ready work
ready:
	./target/debug/pearl ready

# Help
help:
	@echo "Pearls Makefile"
	@echo ""
	@echo "Build targets:"
	@echo "  build     - Build debug version"
	@echo "  release   - Build release version"
	@echo "  install   - Install to ~/.cargo/bin"
	@echo "  uninstall - Uninstall from ~/.cargo/bin"
	@echo "  clean     - Remove build artifacts"
	@echo ""
	@echo "Development targets:"
	@echo "  test      - Run tests"
	@echo "  check     - Run cargo check and clippy"
	@echo "  fmt       - Format code"
	@echo "  fmt-check - Check formatting (CI)"
	@echo "  run       - Run with args (make run ARGS='create \"Test\"')"
	@echo ""
	@echo "Issue tracking:"
	@echo "  stats     - Show issue statistics"
	@echo "  issues    - List open issues"
	@echo "  ready     - Show ready work"
