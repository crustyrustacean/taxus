+++
title = "Taxus — A Rust Static Site Generator with WASM Islands"
template = "home.html"
+++

## Static Site Generation for 2026 and beyond

Building for the web has become unnecessarily difficult. Taxus is an opinionated take on making it easier. It takes in assets and markdown and outputs a fully complete website, ready for deployment.

## Pillars

Taxus stands on the following pillars:

- **Install in one line** — prebuilt binaries for macOS, Linux and Windows. [Install taxus →](/install/)

- **Author with power** — write with CommonMark-compliant markdown, via [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark). [Learn more →](/authoring/)

- **Structure is easy and familiar** — HTML templates with [Tera](https://keats.github.io/tera). [Learn more →](/structure/)

- **Appearance is yours to determine** — flexible SCSS compilation with [grass](https://github.com/connorskees/grass). [Learn more →](/appearance/)

- **Built for agents...and people** — every scaffold includes an `AGENTS.md` describing the site layout, build loop, and rules. Combine that with a clear Site Tree model, build-time link and shortcode checks, `taxus routes`, and `--dry-run` builds for a predictable workflow coding agents and humans share.

- **Interactivity is simple, performant, or both** — type-checked browser modules with TypeScript, or WebAssembly via the "islands" architecture with [Yew](https://yew.rs) components. [Learn more →](/interactivity/)

## Documentation

Comprehensive documentation is available at [crustyrustacean.github.io/taxus](https://crustyrustacean.github.io/taxus):

- [Introduction](https://crustyrustacean.github.io/taxus/introduction.html)
- [Getting Started](https://crustyrustacean.github.io/taxus/getting-started.html)
- [Theory](https://crustyrustacean.github.io/taxus/theory/overview.html)
- [Architecture](https://crustyrustacean.github.io/taxus/architecture.html)
- [Configuration](https://crustyrustacean.github.io/taxus/configuration.html)
- [Content](https://crustyrustacean.github.io/taxus/content.html)
- [Templates](https://crustyrustacean.github.io/taxus/templates.html)
- [TypeScript Assets](https://crustyrustacean.github.io/taxus/typescript.html)
- [Islands Architecture](https://crustyrustacean.github.io/taxus/islands.html)
- [CLI Reference](https://crustyrustacean.github.io/taxus/cli.html)

## Foundations

Taxus stands on several foundational crates from the Rust ecosystem, including [Tokio](https://tokio.rs/), [Axum](https://github.com/tokio-rs/axum) and many others.

## License

Taxus is dual-licensed under the [MIT](https://github.com/crustyrustacean/taxus/blob/trunk/LICENSE-MIT) and [Apache-2.0](https://github.com/crustyrustacean/taxus/blob/trunk/LICENSE-APACHE) licenses. Choose whichever works best for your project.