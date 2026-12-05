.SILENT:
MISE ?= $(shell which mise)

.PHONY: help rust-build rust-lint rust-test-unit rust-test-doc rust-test-api rust-test-exhaustive rust-test-proofs rust-test-all rust-test-coverage rust-gates gates local-gate rust-bench rust-bench-summary docs docs-serve docs-clean rust-charts rust-run-example-income-tax rust-run-example-explain-tax rust-test-conformance rust-conformance-cases rust-package-check release

help: ## Show available targets
	@grep -E '^[a-zA-Z_-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*## "} {name[NR] = $$1; desc[NR] = $$2; if (length($$1) > width) width = length($$1)} END {fmt = "  %-" width "s %s\n"; for (i = 1; i <= NR; i++) printf fmt, name[i], desc[i]}'

rust-build: ## Build the Rust library, examples, tests and benches (packages/rust)
	$(MISE) run rust-build

rust-lint: ## Format check, clippy and rustdoc with warnings denied, cargo-deny (packages/rust)
	$(MISE) run rust-lint

rust-test-unit: ## Unit and property tests in packages/rust/src/
	$(MISE) run rust-test-unit

rust-test-doc: ## Doc tests on public items
	$(MISE) run rust-test-doc

rust-test-api: ## Black-box tests of the public API in packages/rust/scripts/tests/
	$(MISE) run rust-test-api

rust-test-exhaustive: ## Every whole euro from 0 to 2 000 000, every year and filing, in release mode
	$(MISE) run rust-test-exhaustive

rust-test-proofs: ## Kani proof harnesses
	$(MISE) run rust-test-proofs

rust-test-all: ## Every Rust test category, except coverage
	$(MISE) run rust-test-all

rust-test-coverage: ## Line coverage, fails below 90% (writes packages/rust/target/llvm-cov/lcov.info)
	$(MISE) run rust-test-coverage

rust-gates: ## Every Rust gate CI runs: lint, test-all, test-coverage, package-check
	$(MISE) run rust-gates

gates: ## Every gate CI runs: rust-gates and docs
	$(MISE) run gates

local-gate: ## Every gate except Kani proofs, for local runs
	$(MISE) run local-gate

rust-bench: ## Criterion benchmarks in packages/rust/scripts/bench (writes packages/rust/target/criterion). Measures, does not gate
	$(MISE) run rust-bench

rust-bench-summary: ## Summarize Criterion throughput from packages/rust/target/criterion into a markdown table
	$(MISE) run rust-bench-summary

docs: ## Build the docs book into target/book
	$(MISE) run docs

docs-serve: ## Serve the docs book locally with live reload
	$(MISE) run docs-serve

docs-clean: ## Remove the docs book
	$(MISE) run docs-clean

rust-charts: ## Regenerate the guide charts and the generated tariff tables
	$(MISE) run rust-charts

rust-run-example-income-tax: ## Run packages/rust/examples/income_tax.rs
	$(MISE) run rust-run-example-income-tax

rust-run-example-explain-tax: ## Run packages/rust/examples/explain_tax.rs
	$(MISE) run rust-run-example-explain-tax

rust-test-conformance: ## Conformance tests and scoreboard. Year options: make rust-test-conformance YEARS=2010,2026 (default: all)
	CONFORMANCE_YEARS="$(YEARS)" $(MISE) run rust-test-conformance

rust-conformance-cases: ## Fetch BMF results for generated cases: make rust-conformance-cases YEAR=2026 KIND=kinks|samples [COUNT=50] [DRY_RUN=1]
	YEAR=$(YEAR) KIND=$(KIND) COUNT=$(COUNT) DRY_RUN=$(DRY_RUN) $(MISE) run rust-conformance-cases

rust-package-check: ## Check the packaged Rust crate
	$(MISE) run rust-package-check

release: ## Prepare a release (requires VERSION=x.y.z)
	@if [ -z "$(VERSION)" ]; then echo "VERSION is required"; exit 1; fi
	@scripts/release/release.sh "$(VERSION)"
