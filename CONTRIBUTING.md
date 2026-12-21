# Contributing to Taxus

Thank you for contributing to Taxus! This guide covers the basic workflow for both human developers and coding agents.

For deeper context, see [Architecture](docs/src/architecture.md), [Theory](docs/src/theory/overview.md), and the full [Development](docs/src/development.md) guide.

## Prerequisites

- **Rust** — MSRV `1.90` (edition `2024`) via [rustup](https://rustup.rs/)
- **WASM target** — `rustup target add wasm32-unknown-unknown` (needed for islands / `taxus-client` checks)
- **Docs (optional)** — `mdbook` `0.5.4` and `mdbook-mermaid` `0.17.1` (pinned to match CI in `.github/workflows/doc.yml`)

## Workspace Map

| Crate | Purpose |
|---|---|
| `taxus-domain` | Pure data model (Site Tree, identity types, frontmatter, derivations). **No I/O.** |
| `taxus-generator` (`taxus-ssg`) | Publishable SSG library (`taxus`): 15-stage build pipeline |
| `taxus-cli` (`taxus`) | Product CLI binary (`build`, `clean`, `init`, `routes`, `serve`) |
| `taxus-common` | Shared Yew island components and TF-IDF search index |
| `taxus-client` | Browser WASM hydration client |
| `taxus-typescript-*` | Target-specific bundled TypeScript compiler archives (opt-in `--features typescript`) |
| `xtask` | Workspace task runner (`cargo xtask`) |

## Basic Workflow

1. **Branch from `trunk`**
   Create a focused feature or fix branch off `trunk`.

2. **Make minimal, well-scoped changes**
   - Respect crate boundaries: keep `taxus-domain` free of I/O, template engines, and Markdown parsing.
   - Keep `taxus-ssg` library defaults free of product-only tooling (e.g., `wasm-bindgen-cli-support` must stay behind `embedded-wasm`).
   - Add or update tests alongside behavior changes.
   - Add a hand-written entry under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md) using [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) headings (`Added`, `Changed`, `Removed`, `Fixed`).

3. **Verify locally**
   Run the standard checks before opening a PR (see [Verification](#verification) below).

4. **Commit and open a pull request**
   - Use [Conventional Commits](https://www.conventionalcommits.org/) style prefixes (e.g., `feat(...)`, `fix(...)`, `refactor(...)`, `docs(...)`, `chore(...)`).
   - Target `trunk` with your pull request and summarize what changed, why, and how it was verified.
   - Never commit generated output (`dist/`).

## Verification

The workspace provides a `cargo xtask` runner (aliased in `.cargo/config.toml`).

### Quick Checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Or run the full local CI pipeline:

```bash
cargo xtask ci
```

### Targeted Checks (Matching CI)

Run the relevant subset based on what you touched:

```bash
# Library-only build and unit tests (no product WASM / default features)
cargo check -p taxus-ssg --no-default-features
cargo test -p taxus-ssg --no-default-features --lib

# Product golden outputs (set GOLDEN_UPDATE=1 only when intentionally re-baselining)
cargo test -p taxus-ssg --features embedded-wasm --test golden_output

# WASM compilation checks
cargo check --package taxus-common --target wasm32-unknown-unknown
cargo check --package taxus-client --target wasm32-unknown-unknown

# TypeScript-enabled checks (when touching TypeScript asset or compiler code)
cargo clippy --all-targets --features typescript -- -D warnings
cargo test --features typescript
python3 scripts/check-typescript-vendor.py

# Documentation
cargo doc --workspace --no-deps
cargo xtask book
```

> **Note on golden tests:** `GOLDEN_UPDATE` only re-baselines when set to `1`. Leave it unset (or `0`) to verify against the committed manifests in `taxus-generator/tests/golden/`.

## Documentation Conventions

- Domain terms follow the [Glossary](docs/src/theory/glossary.md); add new terms there first.
- `taxus-domain` sets `#![warn(missing_docs)]` — document all public items.
- Public modules in `taxus-generator` should state their compiler phase (`parse`, `analyse`, or `emit`) and link the relevant theory page.

## Notes for Coding Agents

- Read the relevant crate docs or `docs/src/architecture.md` before making structural edits.
- Keep diffs focused on the task; do not refactor unrelated code or re-baseline golden manifests unless requested.
- Avoid running `cargo release` or pushing tags; maintainers handle releases (see [Releasing](docs/src/development.md#releasing)).
- Report the exact verification commands you ran and any checks you could not run.

## License

Contributions are dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), matching the project license.
