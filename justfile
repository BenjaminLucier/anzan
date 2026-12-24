# List the recipes.
default:
    @just --list

# Everything CI checks: format, lint, tests, the MSRV build, dependencies and workflows.
check: lint test
    cargo fmt --all --check
    cargo +1.88 check --locked
    cargo deny --locked check
    zizmor .github/workflows

# Format the code.
fmt:
    cargo fmt --all

# Lint and type-check.
lint:
    cargo clippy --all-targets --locked -- -D warnings

# Run every test, doc tests included.
test:
    cargo nextest run --locked
    cargo test --doc --locked

# Record the README's screenshots and demo (needs vhs and ffmpeg).
demo:
    demo/record.sh
