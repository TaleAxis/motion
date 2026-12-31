set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]

python := if os() == "windows" { "python" } else { "python3" }

default:
    @just --list

architecture:
    {{python}} tools/test_architecture.py

lint:
    cargo fmt --all -- --check
    cargo clippy --locked --workspace --all-targets -- -D warnings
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
