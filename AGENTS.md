# AGENTS.md

Repository guidance for coding agents working on Taxus. This file parallels [CONTRIBUTING.md](CONTRIBUTING.md).

For deeper context, see [Architecture](docs/src/architecture.md), [Theory](docs/src/theory/overview.md), and [Development](docs/src/development.md). Note that [taxus-cli/src/init/AGENTS.md](taxus-cli/src/init/AGENTS.md) is the template scaffolded into *new user sites* by `taxus init`, not instructions for this repository.

## Prerequisites

- **Rust** — MSRV `1.90`, edition `2024`
- **WASM target** — `wasm32-unknown-unknown` (for `taxus-common` and `taxus-client`)
- **Docs (optional)** — `mdbook` `0.5.4` and `mdbook-mermaid` `0.17.1` (pinned in `.github/workflows/doc.yml`)

## Workspace Map

| Crate | Role |
|---|---|
| `taxus-domain` | Pure data model (Site Tree, identity types, frontmatter, derivations). **No I/O.** |
| `taxus-generator` (`taxus-ssg`) | Publishable SSG library (`taxus`): 15-stage build pipeline |
| `taxus-cli` (`taxus`) | Product CLI binary (`build`, `clean`, `init`, `routes`, `serve`) |
| `taxus-common` | Shared Yew island components and TF-IDF search index |
| `taxus-client` | Browser WASM hydration client |
| `taxus-typescript-*` | Target-specific bundled TypeScript compiler archives (opt-in `--features typescript`) |
| `xtask` | Workspace task runner (`cargo xtask`) |

## Workflow

1. Work on a branch off `trunk` (do not push directly to `trunk`, run `cargo release`, or push version tags).
2. Keep changes minimal and scoped to the task:
   - Do not add I/O, template engines, or Markdown parsing to `taxus-domain`.
   - Keep `taxus-ssg` library defaults free of product-only tooling (`wasm-bindgen-cli-support` must stay behind `embedded-wasm`).
   - Do not refactor unrelated code or commit generated output (`dist/`).
   - Add or update tests alongside behavior changes.
   - Add an entry under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md) using Keep a Changelog headings (`Added`, `Changed`, `Removed`, `Fixed`).
3. Verify your changes with the relevant commands below.
4. Use Conventional Commits prefixes (`feat(...)`, `fix(...)`, `refactor(...)`, `docs(...)`, `chore(...)`).
5. In your final response, report the exact verification commands you ran and any checks you could not run.

## Verification

### Quick Checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Full local CI pipeline:

```bash
cargo xtask ci
```

### Targeted Checks (Matching CI)

```bash
# Library-only build and unit tests (no product WASM / default features)
cargo check -p taxus-ssg --no-default-features
cargo test -p taxus-ssg --no-default-features --lib

# Product golden outputs (NEVER set GOLDEN_UPDATE=1 unless explicitly asked)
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

> **Golden tests:** `GOLDEN_UPDATE` only re-baselines when set to `1`. Do not re-baseline manifests in `taxus-generator/tests/golden/` unless the task explicitly asks for it.

## Documentation Conventions

- Domain vocabulary is fixed by the [Glossary](docs/src/theory/glossary.md); add new domain terms there first.
- `taxus-domain` enforces `#![warn(missing_docs)]` — document all public items.
- Public modules in `taxus-generator` should state their compiler phase (`parse`, `analyse`, or `emit`) and link the relevant theory page.

## License

All contributions are dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
