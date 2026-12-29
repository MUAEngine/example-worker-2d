# SPDX-License-Identifier: MIT
# Copyright (c) 2026 Maifee Ul Asad
#
# Author: Maifee Ul Asad
#
# Worker 2D — an example game built on MUA Engine.

include ../build/mk/common.mk
.DEFAULT_GOAL := help

.PHONY: help
help: mua-help ## Show available targets

.PHONY: build
build: ## Debug build
	$(CARGO) build $(CARGO_PROFILE_FLAG)

.PHONY: release
release: ## Optimized build
	$(CARGO) build --release

.PHONY: run
run: release ## Play it
	./target/release/worker2d

.PHONY: demo
demo: release ## Run a fixed number of frames, for a screenshot or a check
	MUA_WORKER_FRAMES=$${FRAMES:-600} ./target/release/worker2d

.PHONY: test
test: ## The rules of the game, tested without a window
	$(CARGO) test --all-features

.PHONY: fmt
fmt: ## Format
	$(CARGO) fmt --all

.PHONY: fmt-check
fmt-check: ## Fail on unformatted code
	$(CARGO) fmt --all -- --check

.PHONY: lint
lint: ## Clippy, warnings denied
	$(CARGO) clippy --all-targets --all-features -- -D warnings

.PHONY: ci
ci: fmt-check lint build test check-headers ## The gate — run before pushing
	@$(MAKE) --no-print-directory scan-secrets
