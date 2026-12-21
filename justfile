# Cross-platform task shortcuts for Taxus (Windows, Linux, macOS).
#
# Run `just` (with no arguments) to list every recipe.
# All recipes invoke Cargo / `cargo xtask` directly and use separate lines
# instead of shell-specific operators (`&&`, pipes, bashisms), so they work
# identically under PowerShell on Windows and POSIX shells on Linux/macOS.

set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

# List all available recipes
default:
    @just --list

# ---------------------------------------------------------------------------
# Dependencies & Maintenance
# ---------------------------------------------------------------------------

# Usage: `just update`
# Tip: Follow up with `just ci`, `just check-ts`, and `just audit` to verify nothing broke.
# Update workspace Cargo dependencies (respects MSRV via .cargo/config.toml)
update:
    cargo update

# Usage: `just audit`
# Run security and yanked-crate audit (requires `cargo-audit` installed)
audit:
    cargo xtask audit

# Usage: `just clean`
# Remove build artifacts (target/ etc.)
clean:
    cargo xtask clean

# ---------------------------------------------------------------------------
# Everyday Development
# ---------------------------------------------------------------------------

# Usage: `just fmt`
# Check code formatting without modifying files
fmt:
    cargo xtask fmt --check

# Usage: `just fmt-fix`
# Format all workspace Rust code in place
fmt-fix:
    cargo xtask fmt

# Usage: `just check`
# Fast compile check across the workspace (no codegen)
check:
    cargo xtask check

# Usage: `just lint`
# Run Clippy linter across the workspace
lint:
    cargo xtask lint

# Usage: `just test`
# Run unit and integration tests across the workspace
test:
    cargo xtask test

# Usage: `just build`
# Build the workspace in debug mode
build:
    cargo xtask build

# Usage: `just build-release` (default) or `just build-release typescript`
# Build the `taxus` CLI binary in release mode
build-release features="":
    cargo build --release -p taxus-cli {{ if features == "" { "" } else { "--features " + features } }}

# ---------------------------------------------------------------------------
# Verification & CI
# ---------------------------------------------------------------------------

# Usage: `just ci`
# Run the full local CI pipeline (fmt, lint, build, test, WASM check, site build)
ci:
    cargo xtask ci

# Usage: `just check-lib`
# Verify library-only `taxus-ssg` builds and passes unit tests without defaults
check-lib:
    cargo check -p taxus-ssg --no-default-features
    cargo test -p taxus-ssg --no-default-features --lib

# Usage: `just check-wasm`
# Prerequisite: `rustup target add wasm32-unknown-unknown`
# Check that `taxus-common` and `taxus-client` compile for `wasm32-unknown-unknown`
check-wasm:
    cargo check --package taxus-common --target wasm32-unknown-unknown
    cargo check --package taxus-client --target wasm32-unknown-unknown

# Usage: `just golden`
# Verify product golden output manifests (never sets GOLDEN_UPDATE=1)
golden:
    cargo test -p taxus-ssg --features embedded-wasm --test golden_output

# Usage: `just check-ts`
# Run Clippy and tests with the opt-in bundled TypeScript compiler feature
check-ts:
    cargo clippy --all-targets --features typescript -- -D warnings
    cargo test --features typescript

# ---------------------------------------------------------------------------
# Docs & Local Site
# ---------------------------------------------------------------------------

# Usage: `just doc`
# Build Rust API docs for the workspace without dependencies
doc:
    cargo xtask doc

# Usage: `just book`
# Prerequisite: mdbook 0.5.4 and mdbook-mermaid 0.17.1
# Build the mdBook documentation in docs/
book:
    cargo xtask book

# Usage: `just book-serve`
# Prerequisite: mdbook 0.5.4 and mdbook-mermaid 0.17.1
# Serve the mdBook documentation locally with live reload
book-serve:
    cargo xtask book --serve

# Usage: `just serve` (serves get-taxus-org) or `just serve path/to/site`
# Run the Taxus dev server with live reload and open it in a browser
serve dir="get-taxus-org":
    cargo run -p taxus-cli -- serve --dir {{ dir }} --open
