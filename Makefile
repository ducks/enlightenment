SHELL := /bin/sh
UV ?= uv
BRIDGE := bridge/autonomous/.venv/bin/python bridge/autonomous/bridge.py
CHROME ?= $(shell command -v chromium)
export CHROME
TARGETS = help setup doctor dev run demo build release test test-unit test-integration test-browser lint format check simulator-setup simulator simulator-stop simulator-status bridge migrate clean embodiments capabilities experiment-browser experiment-terminal experiment-simulator experiment-native hardware-doctor experiment-hardware bridge-test test-embodiments test-protocol test-replay test-sdk compare export test-prefix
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
	EMBODIMENT=browser PRESENTATION_MIRROR=none MIND_URL= MIND_MODEL= MIRROR=no BIND=127.0.0.1:3210 cargo run --locked
build:
	@cargo build --locked
release:
	cargo build --release --locked
	tar czf target/enlightenment.tar.gz assets experiments README.md LICENSE -C target/release enlightenment
test: test-unit test-integration test-embodiments test-protocol test-replay bridge-test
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
check: lint test test-browser test-prefix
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
	EMBODIMENT=browser MIRROR=yes cargo run --locked
migrate:
	cargo run --locked -- --migrate
clean:
	cargo clean

CLI = target/debug/enlightenment
FORMAT ?= json
embodiments capabilities: build
	$(CLI) $@
experiment-terminal: build
	$(CLI) run
experiment-browser: build
	$(CLI) run --embodiment browser
experiment-simulator: build
	$(CLI) run --embodiment autonomous-sdk-simulator
experiment-native: build
	$(CLI) run --embodiment autonomous-native-simulator
hardware-doctor:
	$(BRIDGE) hardware-doctor
experiment-hardware: build hardware-doctor
	$(CLI) run --embodiment autonomous-physical
bridge-test:
	python3 bridge/autonomous/test_bridge.py
test-embodiments: build
	python3 tests/apparatus.py boundary public
test-protocol: build
	python3 tests/apparatus.py protocol
test-replay: build
	python3 tests/apparatus.py replay
test-sdk: build simulator-status
	TEST_SDK=1 python3 tests/integration.py
	python3 tests/apparatus.py sdk
test-prefix: build
	TEST_PREFIX=/enlightenment node tests/browser.mjs
compare: build
	@$(CLI) compare $(IDS) --format $(FORMAT)
export: build
	@$(CLI) export $(ID)
