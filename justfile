set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]

python := if os() == "windows" { "python" } else { "python3" }

default:
    @just --list

architecture:
    {{python}} tools/test_architecture.py

lint:
    cargo fmt --all -- --check
    # The library takes frame time from its caller. Tests and benchmarks may use host APIs.
    cargo clippy --locked --workspace --lib -- -D warnings
    cargo clippy --locked --workspace --all-targets -- -D warnings -A clippy::disallowed_methods -A clippy::disallowed_types
    cargo fallow check --locked --fail-on-issues
    cargo deny --locked check --hide-inclusion-graph
    actionlint
    zizmor --offline --min-severity high .
    typos

test:
    cargo nextest run --locked --workspace
    cargo test --locked --workspace --doc

coverage:
    cargo llvm-cov --locked --workspace --fail-under-lines 95

docs:
    cargo doc --locked --workspace --no-deps

check: architecture lint test coverage docs
