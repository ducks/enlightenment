SHELL := /bin/sh
UV ?= uv
BRIDGE := bridge/autonomous/.venv/bin/python bridge/autonomous/bridge.py
CHROME ?= $(shell command -v chromium)
export CHROME
TARGETS = help setup doctor dev run demo build release test test-unit test-integration test-browser lint format check simulator-setup simulator simulator-stop simulator-status bridge migrate clean
.PHONY: $(TARGETS)
help:
	@echo 'Enlightenment | make setup && make demo | http://127.0.0.1:3210'
	@echo $(TARGETS)
setup:
	cargo fetch --locked
	npm ci --ignore-scripts
doctor:
	@for t in cargo rustc cc cmake node npm; do command -v $$t || exit 1; done
	@command -v $(UV) || echo 'uv missing (optional SDK)'
	@test -x "$(CHROME)" || echo 'Set CHROME for browser automation'
	@cargo tree --locked --depth 1
dev run:
	cargo run --locked
demo:
	MIND_URL= MIND_MODEL= MIRROR=no BIND=127.0.0.1:3210 cargo run --locked
build:
	cargo build --locked
release:
	cargo build --release --locked
	tar czf target/enlightenment.tar.gz assets experiments README.md LICENSE -C target/release enlightenment
test: test-unit test-integration
test-unit:
	cargo test --locked --bin enlightenment
test-integration: build
	python3 tests/integration.py
test-browser: build
	node tests/browser.mjs
lint:
	cargo clippy --locked --all-targets -- -D warnings
	node --check assets/app.js
format:
	cargo fmt
	npx --no-install prettier --write assets/style.css assets/app.js templates/index.html tests/browser.mjs
check: lint test test-browser
	cargo fmt --check
simulator-setup:
	cd bridge/autonomous && $(UV) sync --locked
simulator:
	$(BRIDGE) start
simulator-stop:
	$(BRIDGE) stop
simulator-status:
	$(BRIDGE) status
bridge: simulator-status
	MIRROR=yes cargo run --locked
migrate:
	cargo run --locked -- --migrate
clean:
	cargo clean
