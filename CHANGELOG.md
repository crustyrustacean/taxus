# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- **xtask**: `cargo xtask ci` builds `get-taxus-org` with `cargo run -p taxus-cli --features typescript`. It passed `-p taxus`, a package that has not existed since the v1.4.5 package split, so the final step always failed; the `typescript` feature is required because the site sets `[typescript] enabled = true`
- **docs**: pipeline stage numbers in the rustdoc headers match the build log again: `build/pipeline/taxonomy.rs` is stage 9 (was labelled 10) and `build/pipeline/not_found.rs` is stage 8 (was labelled 9)
- **docs**: the README and Architecture feature-flag sections list `embedded-wasm` and `typescript` and state their defaults for the binary and for `taxus-ssg` separately. Both said islands were "always compiled in" with "no feature flag", which is true of the `taxus` binary only: as a library the hydration client is opt-in, and a site with `[build] islands = true` fails the build without it
- **docs**: correct 21 stale line-1 file-path comments left behind by the package split and earlier moves (`taxus-cli`, `taxus-common`, `taxus-generator`)
- **docs**: the `[resolver]` comment in `.cargo/config.toml` no longer hard-codes an MSRV of 1.89 (the declared `rust-version` has been 1.90 since 2026-09-25) and points at `[workspace.package]` instead
- **security**: update `tests/downstream-consumer/Cargo.lock` (`serde_json` 1.0.157, `serde`/`serde_core`/`serde_derive` 1.0.230, `pin-project-lite` 0.2.19) to match the workspace lockfile updated in v2.0.4

## [2.1.1] - 2026-12-28

### Fixed

- **build**: use `native-tls` (Windows SChannel) for `reqwest` on Windows targets in `taxus-cli` while keeping `rustls-tls` on Unix, fixing `aarch64-pc-windows-msvc` release cross-compilation under `cargo-xwin`

## [2.1.0] - 2026-12-28

### Added

- **docs**: publish `get-taxus-org/content/llms.txt` (served at `/llms.txt`), copy raw Markdown book sources into `docs/book/` during doc builds, and add the "Driving Taxus with an Agent" chapter (`docs/src/agents.md`) (#118)
- **check**: add `taxus check` subcommand (and `taxus::check::check_site` library API) to validate frontmatter, routes, shortcodes, templates, and membership-based internal/external links (`--links`, `--links=all`, `--output json`) without writing to the output directory (#116)
- **build**: add `--report json` and `--report-file <PATH>` to `taxus build` for machine-readable build reports with per-stage timings, counts, warnings, and serde round-trip support on `BuildReport` (#117)
- **init**: add `--no-agents` flag to `taxus init` to opt out of scaffolding `AGENTS.md` (#115)

### Changed

- **init**: adapt scaffolded `AGENTS.md` to `--no-islands` (omitting islands and search guidance) and `--typescript` (documenting `scripts/` and `tsconfig.json`), and include `taxus check --links` and `taxus build --report json` in its workflow loop (#115, #118)

## [2.0.4] - 2026-12-21

### Added

- **docs**: add root `CONTRIBUTING.md` and `AGENTS.md` outlining developer and coding-agent workflows, crate boundaries, and verification commands
- **tooling**: add cross-platform `justfile` with documented task shortcuts for Windows, Linux, and macOS (`update`, `fmt`, `lint`, `check`, `test`, `ci`, `check-lib`, `check-wasm`, `golden`, `check-ts`, `doc`, `book`, `serve`, and more)

### Changed

- **deps**: update 59 workspace dependencies in `Cargo.lock` to the latest Rust 1.90-compatible versions (including `jiff` 1.1.1, `tokio` 1.55.0, `serde` 1.0.230, `serde_json` 1.0.157, `http` 1.6.0, `hyper` 1.13.1, `tracing` 0.1.45, and `tracing-subscriber` 0.3.24)

## [2.0.3] - 2026-11-29

### Changed

- **build**: decompose `SiteBuilder::build_inner` into stage-group methods, extract `SiteTreeBuilder::build` assembly helpers in `taxus-domain`, and split `RouteDiscovery::discover_tree_from_source` (#106, #108, #113)
- **shortcodes**: consolidate quote-aware scanners, extract `ShortcodePageContext` from `expand_shortcodes_in_page`, and decompose shortcode argument parsing (#109)
- **templates**: split Tera comment and `{% raw %}` block blanking passes in `blank_non_source_regions` (#112)
- **typescript**: decompose `TypeScriptProcessor::process`, bundled compiler cache installation, and cache manifest verification, plus the TypeScript vendor and browser smoke Python scripts (#169, #170)
- **cli**: split `main` tracing and subcommand dispatch, flatten `run_init`, deduplicate the six taxonomy starter templates onto shared parameterized templates, and render `site.toml` and `content/_index.md` from manifest templates (#107, #110, #119, #120)

### Fixed

- **tests**: close the temporary template handle before building and direct output into `dist/` in `tests/internal_links.rs` so Windows test runs do not hit file locks or delete sibling source inputs

## [2.0.2] - 2026-11-26

### Fixed

- **security**: update `url` to 2.5.9 (`RUSTSEC-2026-0592`)
- **serve**: canonicalize the temporary root in `typescript_source_and_config_are_in_watch_scope` so watcher path assertions match on Windows (#145)

## [2.0.1] - 2026-11-19

### Fixed

- **security**: disable `postcard` default features in `taxus-common` to remove unused `heapless 0.7.17` (`RUSTSEC-2026-0574` through `RUSTSEC-2026-0582`)

## [2.0.0] - 2026-11-19

### Changed

- **dates**: replace `chrono` with `jiff` 1.0 across `taxus-domain`, `taxus-ssg`, and `taxus-cli` (**breaking** for library consumers: `Frontmatter::date`, `Frontmatter::updated`, and `split_date_prefix` now use `jiff::civil::Date`; `FeedEntry::date`, `FeedEntry::updated`, and `ReloadEvent::timestamp` now use `jiff::Timestamp`)
- **docs**: update API reference signatures for `jiff` date and timestamp types

## [1.4.7] - 2026-11-17

### Added

- **init**: include Modern Web Guidance in the scaffolded `AGENTS.md` and documentation

### Fixed

- **typescript**: validate the complete extracted compiler cache via a manifest and safely replace incomplete caches instead of invoking a broken `tsc`

## [1.4.6] - 2026-11-08

### Fixed

- **serve**: watch configured `[build]` source directories instead of assuming the default layout
- **build**: replace generated output transactionally so deleted pages, removed aliases, and newly drafted pages cannot remain in `dist/`

## [1.4.5] - 2026-11-07

### Added

- **crates.io**: publish the reusable `taxus-ssg` library under the `taxus` Rust crate name
- **cli**: split the product command into the `taxus-cli` package while preserving the `taxus` binary
- **typescript**: package bundled compiler archives in target-specific support crates
- **packaging**: add downstream consumer and packaged-artifact validation

### Changed

- **wasm**: keep embedded WASM out of library defaults while retaining it in product defaults
- **library**: remove CLI-only initialization, serving, telemetry, and error APIs

## [1.4.4] - 2026-11-05

### Fixed

- **markdown**: render pipe-table headers as semantic `<th>` cells and wrap the first body row correctly

## [1.4.3] - 2026-11-04

### Added

- **typescript**: the TypeScript scaffold now includes a browser-resolvable
  multi-file module example and source maps by default

### Changed

- **cli**: `taxus --version` reports when the binary includes TypeScript support
- **typescript**: generated `tsconfig.json` accurately declares emit behavior
  and enables source maps for new sites

## [1.4.2] - 2026-11-03

### Added

- **assets**: opt-in TypeScript compilation from `scripts/` to browser ES
  modules, with `taxus init --typescript`, TypeScript configuration, serve-mode
  watching, atomic output replacement and a bundled native compiler for each
  published macOS, Linux and Windows target
- **testing**: archive validation and headless-browser smoke coverage for the
  TypeScript build path

### Changed

- **docs**: document TypeScript module boundaries, compiler feature flags and
  native compiler maintenance

### Fixed

- **security**: update `pulldown-cmark` to 0.13.6

### Fixed

- **tests**: `GOLDEN_UPDATE` re-baselines only on `=1`. It was read with
  `var_os(..).is_some()`, which matches `"0"`, so `GOLDEN_UPDATE=0` rewrote
  the manifests and reported success without comparing anything — a green
  run that proves nothing about the committed baseline. `0` and unset now
  verify; any other value fails with a message naming the accepted ones
- **site**: code blocks show a scrollbar track, so a long command that
  scrolls horizontally reads as truncated by design rather than broken. The
  Windows installer one-liner is 1352px of content in a 718px box and the
  default overlay scrollbar is invisible until hover
- **docs**: pipeline stage numbers now match the build log everywhere —
  `robots.txt` is stage 7, `404.html` stage 8, taxonomy pages stage 9,
  `sitemap.xml` stage 10 (was inconsistent in the CLI reference, the
  theory chapters and the architecture key-types table)
- **docs**: the frontmatter example in Content no longer puts `tags`
  under `[extra]`, where the build would ignore them
- **docs**: the Content Model worked example draws `about/_index.md` as
  a `SectionNode` (it was drawn as a `PageNode`) and fetches it with
  `get_section`
- **docs**: the API reference's `config::FeedConfig` matches `site.toml`:
  `limit` is `Option<usize>` (unset = no limit, `0` rejected) with the
  `title`/`rss_path`/`atom_path`/`sections` fields
- **docs**: syntax highlighting lists all four default languages
  (Rust, JavaScript, CSS, HTML) consistently in the introduction,
  feature-flag table and API reference
- **docs**: the SearchBox `max_results` prop documents the index's hard
  cap of 10 results per query, which bounds the prop's effect
- **docs**: the GitHub Pages branch recipe no longer claims relative
  links; it explains the scaffold's root-absolute asset paths on
  project sites and how to prefix them
- **docs**: the styling page recommends `taxus serve` instead of an
  external `sass --watch` writing into `dist/`

### Changed

- **docs**: Getting Started installs the released binary first and
  demotes building from source to a final section; user-facing pages
  (`getting-started`, `islands`, `search`) use the `taxus` command
  instead of `cargo run --`
- **docs**: the Content Model's four-names table uses the glossary
  vocabulary (content file, node path); the glossary records
  "storage path" and "section path" as older synonyms
- **docs**: the Development Server option table lists `--dir` and
  `--include-drafts`
- **docs**: Getting Started mentions the scaffold's Counter island demo
  and how to remove it
- **docs**: The documentation book is built with mdBook 0.5.4 in CI, up
  from 0.4.40, matching the version used locally. No book configuration
  changed. The one visible difference is that 0.5 turns on smart
  punctuation by default, so straight quotes, apostrophes and `--`/`---`
  render as curly quotes and en/em dashes. Text inside code is unchanged
- **docs**: The three flow diagrams in the book (the build phases in
  Theory, the crate dependencies in Architecture, and the content file to
  output file chain in Identity) are Mermaid diagrams instead of
  box-drawing text. Building the book now needs `mdbook-mermaid` 0.17.x;
  `cargo xtask book` says so if it is missing

### Fixed

- **docs**: The API reference link to `ProcessedPage` pointed at an
  anchor that does not exist; it now goes to the
  "`ProcessedPage` and `RenderedPage`" section

## [1.4.0] - 2026-10-18

### Added

- **content**: `[build] flatten = ["blog/*"]` in `site.toml` marks content
  directories as storage only. A flattened directory is not a section and
  adds no URL segment, and its pages join the nearest ancestor section that
  is not flattened: `content/blog/2026/2026-04-07-post.md` is served at
  `/blog/post/`. Listings, `get_section`, pagination, feeds, the sitemap,
  search, taxonomies and aliases all follow from the Site Tree. Patterns
  are content-relative, `/`-separated and case-sensitive, matched against
  the on-disk path. `*` matches one segment and there is no `**`. Invalid
  patterns fail config loading, naming the pattern. Storage identity does
  not change: `@/` links and hero images use the real path, and co-located
  assets keep their storage path (`/blog/2026/diagram.png`). An
  `_index.md` inside a flattened directory, or two files that map to the
  same URL, fails the build. The default `[]` changes nothing. An older
  taxus rejects the key (``unknown field `flatten` ``) instead of silently
  publishing the year-folder URLs.

### Changed

- **routes**: a duplicate-URL build error now names both content files
  that produce the URL, not just the URL.

## [1.3.1] - 2026-10-01

### Fixed

- **serve**: hot reload works again. `taxus serve` passes its `-d`
  directory straight through, so the common invocations (`taxus serve`
  in a site root, or `-d mysite`) gave the watcher a *relative* site
  directory — but `notify` reports absolute paths, so the site-prefix
  strip silently failed, every event classified as an unknown file
  type, and every rebuild was dropped without a word. The site
  directory is now canonicalized once when the watcher is created, and
  the strip falls back to locating the site directory by name. Editing
  a post, adding one, or touching a template all rebuild again.
  (Found by dogfooding; every watcher test had passed an absolute
  path, which is the only thing the CLI does not do.)

## [1.3.0] - 2026-09-30

### Added

- **highlighting**: HTML, CSS and JavaScript grammars ship enabled by
  default (`lang-html`, `lang-css`, `lang-javascript`; each optional
  for trimmed builds). An `html` code block now highlights embedded
  languages as themselves: a `<script>` body as JavaScript, a
  `<style>` body and a `style="…"` attribute as CSS. Queries use the
  existing highlight vocabulary, so both shipped themes style the new
  languages with no CSS changes.

## [1.2.2] - 2026-09-26

### Changed

- **init**: the scaffolded files are described in one manifest
  (`init/manifest.rs`) rather than by the strings in `scaffold.rs`. The 10 Tera
  templates and `static/scripts.js` are now real files under `init/`, read with
  `include_str!`, so they are lintable and syntax-highlighted instead of `format!`
  strings with every literal brace doubled. `taxus init --help` renders its file
  table from the same manifest, so the help and the scaffolder cannot disagree
  — the old hardcoded list named 8 of the 17 files written and none of the six
  taxonomy templates (#111). Scaffolded output is byte-for-byte unchanged.
- **msrv**: raised the declared MSRV from 1.89 to 1.90, letting
  tree-sitter-language float back to 0.1.8. Release CI now installs the
  current stable toolchain explicitly in every dist build job
  (`.github/build-setup.yml`) instead of trusting each runner image's
  preinstalled rustc, which had drifted (windows-aarch64 shipped 1.89
  while the other five targets shipped 1.90+ and broke the v1.2.1
  build).

- **deps (dev)**: dropped the unused `reqwest` dev-dependency, which
  dragged `aws-lc-sys` (system CMake, and NASM on Windows) into every
  contributor's `cargo test` build. The shipped binary never depended
  on it — `cargo install` / `cargo build` never compiled aws-lc — but
  the test graph did, so a bare Rust toolchain now suffices for
  running the suite.

### Fixed

- **init**: `taxus init` wrote an unparseable `site.toml` when the site name
  contained a `"` or `\`, and the same for a `"` in `--base-url`. The name is
  interpolated unescaped into `site.toml` and into the `+++` front matter of
  `content/_index.md`, both TOML, so a quote terminated the string early.
  Windows permits both characters in directory names and `derive_site_name`
  copies a directory name in verbatim, so `taxus init "My \"Cool\" Site"`
  reproduced it with no `--name` at all. `InitOptions::validate` now rejects
  them, with a message that says why.

## [1.2.1] - 2026-09-25

### Changed

- **deps**: full `cargo update` refresh (67 crates), the notable ones
  being tera 2.1.1 → 2.4.0, syn 3.0.3 → 3.0.6, rustls 0.23.43 → 0.23.45,
  aws-lc-sys 0.44.0 → 0.45.0, hyper 1.11.0 → 1.11.1, quinn-proto
  0.11.16 → 0.11.18, and reqwest 0.13.4 → 0.13.5. The golden fixtures
  verify that rendered output is byte-identical across the jump.

## [1.2.0] - 2026-09-13

### Added

- **shortcodes**: content-time macros in Markdown, rendered between
  internal-link resolution and Markdown rendering. Hugo-shaped syntax:
  `{{ name(arg="value") }}` inline and `{{% name %}}…{{% /name %}}`
  blocks (bodies render as Markdown). Built-ins: `image` (`@/` refs
  resolve to co-located asset paths), `youtube` (nocookie lazy
  embed), and `island` — the same islands templates place, now
  placeable from content through one shared dispatch. Custom
  shortcodes are Tera templates in `shortcodes/*.html` (the
  filesystem is the registry; `taxus init` deliberately does not
  scaffold the directory). Code constructs are structurally immune
  (the #6 parser-range machinery, shared). Shortcode spans never
  reach summaries, word counts, reading times, or the search index.
  Unknown names, malformed args, and built-in collisions fail the
  build naming the file. No nesting in v1. Documented in a new book
  chapter; pinned byte-for-byte by a golden fixture.

## [1.1.1] - 2026-09-13

### Fixed

- **markdown**: ordered lists close with `</ol>` instead of `</ul>`.
  The renderer's `TagEnd::List` arm discarded pulldown-cmark's
  `is_ordered` flag and always emitted the unordered closing tag, so
  `1. first` / `2. second` produced `<ol>…</ul>` — invalid HTML that
  browsers recover from but that fails validation, degrades the
  accessibility tree, and mis-nests ordered lists inside unordered
  ones. The same defect existed in the fallback `end_tag_to_html`
  helper and is fixed there too. Golden manifests re-baselined for
  `get-taxus-org` (its two ordered-list posts; the diff is exactly
  `</ul>` → `</ol>`, three lines across two files).

## [1.1.0] - 2026-09-13

### Fixed

- **islands**: island `data-props` JSON is HTML-entity-escaped inside
  the single-quoted attribute (#39). A prop value containing `'` —
  `placeholder="What's new?"` — previously terminated the attribute
  early, producing malformed markup and a client-side JSON parse
  failure that silently fell back to default props. The browser's
  `dataset` accessor un-escapes the entities, so hydration receives
  the original JSON and `taxus-client` needs no change. Golden
  manifests re-baselined for `get-taxus-org` (every page embeds the
  SearchBox island; the only diff is the escaped attribute).

### Changed

- **templates**: render errors are classified structurally, not by
  substring-matching the Tera message (#53). A template that is not
  registered is the only case reported as `NotFound`; every failure out
  of `tera.render` is a `Render` error carrying Tera's own message.
  Previously any error whose message happened to contain "not found" —
  a missing variable, a missing macro — was misreported as a missing
  template and the CLI printed the "check your templates/ directory"
  hint, sending users to the wrong place (and it would have broken
  silently on a Tera message rewording). Unknown filters fail even
  earlier: at registration, as `Syntax` errors naming the template and
  position.
- **templates**: the template dependency ordering recognises
  whitespace-control tags (`{%- extends "base.html" -%}`) and
  `{% import %}` (#41), and no longer treats `{# comments #}` or
  `{% raw %}` contents as references. Editing an imported macro or a
  whitespace-controlled parent now triggers correct ordering and dev
  server rebuilds.
- **islands**: island names live in one registry shared by the
  generator and the WASM client (#50). The `island()` function
  consults `taxus_common::islands::ISLANDS` before SSR; the client
  hydrates against the same list and logs (rather than silently
  skipping) unknown names. An unknown component name in the SSR
  fallback comment can no longer break out of the comment.
  `SearchBox`'s `max_results` template prop — documented but
  previously ignored — is now read (default 5, clamped 1–50).

- **links**: `@/` internal-link resolution is immune to code constructs
  structurally (#6). The resolver now asks the Markdown parser for the
  byte ranges of every code construct — fenced (backtick or tilde, any
  fence length), indented, and inline spans — and skips matches inside
  them. The old `split("```")` heuristic misclassified indented code
  blocks, tilde fences, four-backtick fences containing triple-backtick
  bodies, and inline backtick mentions (which could toggle the fence
  state and swallow later real links).
- **content**: summaries and word counts come from a parsed-document
  walk instead of a hand-rolled stripper (#10). Tables, footnotes, task
  lists, strikethrough, nested emphasis, and horizontal rules now
  contribute exactly their visible words. Block HTML is opaque to the
  parser, so prose hidden inside raw HTML blocks contributes nothing.
  Inline code now counts toward word counts and survives in summaries
  (previously dropped); the search index gains the same text.
- **content**: a frontmatter datetime with a non-midnight time or an
  offset is truncated to its date part with a build-log warning (#32) —
  previously silent. Dates stay day-granular (`NaiveDate`) by design:
  feeds sort by date and templates display at day granularity.
- **config**: unknown keys are rejected in every `site.toml` section
  (#46). A typo like `ouput_dir` in `[build]` or `qality` in `[images]`
  previously parsed fine and silently left the real key at its default;
  now the build fails naming the unknown field and the expected set.
  `site.base_url` must start with `http://` or `https://` — `taxus init`
  already enforced this at creation; the loader now enforces it too.
- **build**: the generator's embedded WASM client rebuilds when
  `taxus-common` changes (#45). `build.rs` declared rerun-if-changed
  only for `taxus-client` sources, so editing an island component in
  taxus-common recompiled the SSR code while the embedded
  `client.js`/`client_bg.wasm` stayed stale. The nested cargo invocation
  now uses `$CARGO` (respecting rustup overrides and CI matrices), and
  `taxus-client`'s `wasm-bindgen` is pinned to `=0.2.126`, matching the
  generator's `wasm-bindgen-cli-support`, so `cargo update` can no
  longer skew them into a schema-version mismatch. A build-script
  staleness test (opt-in via `TAXUS_TEST_BUILD_SCRIPT=1`, as it shells
  out to cargo) proves a taxus-common touch recompiles the generator.
- **images**: hero variants deduplicate after clamping (#51). A width at
  or beyond the original ships the original pixels, and several such
  widths now produce one variant instead of encoding and writing the
  same file repeatedly and listing its URL twice in the srcset. A source
  smaller than every breakpoint short-circuits to a single variant.
  `images.widths` must list at least one breakpoint — an empty list is
  now a configuration error instead of a panic deep in the fallback-src
  path — and `ProcessedImage::fallback_src` returns `Option<String>`,
  `None` only for hand-built images with no variants. The processor
  reads source dimensions once per image, not once per configured width.
- **images**: `RenderedPage` carries `hero_image` metadata from
  `ProcessedPage` (#17), so downstream consumers can inspect or
  transform hero data after rendering without re-parsing HTML. The data
  behind `page.hero` in templates is unchanged.
- **serve**: `taxus serve` accepts `--include-drafts`, and `--verbose`
  now reaches the rebuilds instead of only initialising tracing (#40) —
  previously drafts could never be previewed in the dev server, which is
  the main reason to run one.
- **serve**: the watcher watches only the source directories plus
  `site.toml`, never the site directory recursively (#48). The old
  recursive watch included the output directory, so any site with a
  section named like a source directory (`content/templates/`) rebuilt
  in an infinite loop, and `.git` churn generated event noise.
  Classification is now strictly site-relative: `dist/templates/x` is
  not a template change even if it is ever seen.
- **serve**: static-file changes rebuild (#42) — editing anything under
  `static/` previously did nothing until some other file changed — and
  watch events are debounced in a 150 ms window, so an editor's burst
  of events per save coalesces into one rebuild instead of N. The old
  `with_poll_interval(100ms)` only configured the polling backend and
  was never a debounce.
- **serve**: a failure collecting a response body (client disconnect,
  I/O error) returns a clean 500 with a warning instead of panicking
  inside the handler and dropping the connection (#49).
- **build**: `render_pages` and `write_output` no longer take a `verbose`
  parameter that was never read, and the image stage no longer builds a
  registry it immediately discards (#54). `SiteBuilder::verbose` is a
  documented no-op kept for source compatibility; verbosity is tracing
  `debug` level.
- **sitemap**: `sitemap.xml` now lists taxonomy list and term pages
  (`/tags/`, `/tags/rust/`, …) and pagination pages (`/blog/page/2/`),
  which were never generated early enough to appear (#47). The sitemap
  stage moved from 8 to 10 — after rendering and taxonomy — and builds
  its URL set from the final outputs (every `RenderedPage`, including
  pagination, plus every `RenderedTaxonomy`) instead of re-deriving from
  the tree. Alias redirects remain excluded deliberately: a redirect is
  not content. `<loc>` is now XML-escaped, so a base URL or path
  containing `&` no longer produces invalid XML.
- **search**: The index is built from a page's Markdown text — not its
  rendered HTML, whose tags, attributes and highlighter classes polluted
  the term space (`div`, `href`, `hl-keyword` → matches for "string" or
  "class" on every page with a code block) — plus its title and
  tags/categories, each repeated as a field boost so a query matching
  only the title now finds the page (#43)
- **search**: `SearchIndex::search` returns at most 10 results in
  descending score order (`search_with_limit` for a caller-chosen cap).
  A cap, not a score threshold: TF-IDF has no corpus-independent floor,
  and a threshold that suppresses noise on a large site hides valid hits
  on a small one (#22)
- **build**: New `[build] islands` and `[build] search` config (both
  default `true`). `taxus init --no-islands` writes `islands = false`;
  a plain Tera/Markdown site no longer ships several hundred KB of
  `dist/wasm/` and `dist/search_index.bin` it never loads (#56)

### Fixed

- **search**: the English stemmer is constructed once per thread instead
  of once per document and once per query; result sorting uses
  `f32::total_cmp`, which cannot panic on NaN scores (#57)

- **build**: The Site Tree is the whole model: stage 3 no longer re-reads
  and re-parses every content file from disk — it walks the tree's
  documents in canonical order and builds `ProcessedPage`s from the node
  data discovery already parsed. `Page` shrinks to exactly the node's
  document shape (`frontmatter`, `raw_content`): the misleading
  root-slug `path`, the `source` duplicate of the route's
  `content_file`, the never-set `content` temporary, `slug()`, and
  `from_file_in` are gone. Golden output for every fixture and
  `get-taxus-org` is byte-identical
- **build**: `drafts_skipped` is counted where documents are skipped,
  not inferred by subtracting processed pages from route count (#55)

### Fixed

- **templates**: Taxonomy term links built with the `slugify` filter (ASCII,
  tera-contrib) disagreed with term page URLs (non-ASCII preserved): a
  `Café` tag rendered links to `/tags/cafe/` while its term page lived at
  `/tags/café/`. A new `term_slug` filter applies the term algorithm, and
  the scaffold's tag/category/series links use it; term page and link can
  no longer disagree
- **feeds**: Feed entries carry the page's *effective* URL (section path
  + frontmatter slug), not the filename-derived path; the pipeline no
  longer overwrites `Page::path` in place to compensate, and
  `FeedEntry::from_page` takes the served URL from the caller instead of
  re-deriving it (#19)
- **feeds**: `feed.xml` declares `xmlns:content` when `<content:encoded>`
  is used; all URLs (`<link>`, `<guid>`, `<atom:link>`, Atom `<link>`/`<id>`)
  are XML-escaped; `]]>` inside full content no longer terminates the
  CDATA section early; `lastBuildDate` / Atom `<updated>` come from the
  newest entry, not the build time, so unchanged content builds an
  unchanged feed (#38)
- **feeds**: `limit = 0` is rejected at config validation with a message
  pointing at `rss_enabled`/`atom_enabled`; an unset `limit` now means
  *no limit* (previously 0 and unset both silently meant 20) (#58)

### Changed

- **templates**: The private taxonomy slug rule is public as
  `routes::slugify::slugify_term`, beside `slugify_segment` (node paths);
  the two-algorithm contract is documented in the Identity chapter
- **api**: `Page::url_path()` removed — its last production caller (the
  feed stage) derives served URLs from `ProcessedPage::effective_url_path`
  since the feed fix above
- **feeds**: `FeedConfig::limit` (both the site `[feed]` key and the
  `feed::FeedConfig` field) is `Option<usize>`: unset = no limit. Sites
  with more than 20 dated pages will see larger feeds unless they set an
  explicit `limit`

### Documentation

- **book**: A Theory section (overview, the Site Tree, identity,
  derivations, a worked example traced through a real build, a glossary,
  and design decisions) explains how a build works, before the
  Architecture chapter
- **book**: Architecture rewritten around the Site Tree: every one of the
  fifteen build stages is labelled parse, analyse or emit and says what it
  reads and produces; the API reference now covers `taxus-domain` and
  matches the current signatures; islands, search, CLI, development and
  README pages corrected against the code
- **rustdoc**: `taxus-domain` is fully documented and warns on any
  undocumented public item (`#![warn(missing_docs)]`); every public
  `taxus-generator` module states its build phase and links the theory
  chapter that explains it

## [1.0.1] - 2026-09-12

### Fixed

- **serve**: Every dev-server response carries `Cache-Control: no-store`, so
  the browser never reuses a stale script, stylesheet or fetched data file
  from a previous `taxus serve` run

## [1.0.0] - 2026-09-12

Taxus 1.0 makes the Site Tree (`taxus-domain`) the source of truth for the
whole build: every URL, listing, feed entry, sitemap entry and search document
is derived from it, and a golden output test pins every byte the generator
produces. A site upgrading from 0.7 should read the **Changed** entries:
section listings, feed contents, the order of undated pages and mixed-case
titles, custom-slug URLs and hero image filenames all changed deliberately,
each with a one-line migration.

### Added

- **ci**: The CI workflow and `cargo xtask ci` build `get-taxus-org/` with
  the real `taxus build` command, the same one the deploy workflow runs, so
  a change that breaks the product site fails before it reaches a deploy
- **templates**: `get_section(path="blog")` and `get_page(path="about")`
  fetch any section or page of the Site Tree from a template, and
  `section.subsections` lists a section's direct child sections — so a home
  page can list recent posts it does not own. A `get_section` result has the
  section's `pages` sorted by its `sort_by` (with `pages_from`), never
  pagination; a path that names nothing is a render error (#69)
- **config**: `[feed] sections = ["blog"]` scopes the feeds to pages under
  the named sections; empty (the default) means the whole site (#44)
- **content**: `pages_from` frontmatter on a section's `_index.md` — a list
  of content-relative section paths (`["blog", "blog/2026"]`) whose direct
  pages the section also lists. This is how an index page shows pages it does
  not own, now that listings are direct children only (#70)
- **domain**: `derivation::documents(tree)` (every rendered document in
  tree order) and `derivation::group_by_terms(tree, include_drafts, terms_of)`
  (the index behind taxonomies)
- **build**: A `SiteTree` (from `taxus-domain`) is built during route
  discovery (`RouteDiscovery::discover_tree`) and is the source of truth for
  page and section lookups and section listings. It is immutable after
  `build()` starts; stages query it
- **templates**: `page.weight` is available in templates (the frontmatter
  `weight`, `0` when unset)
- **build**: `SiteBuilder::output_dir()` overrides the output directory from
  `site.toml`
- **tests**: A golden output test (`tests/golden_output.rs`) compares every
  buildable fixture site and `get-taxus-org/` against committed manifests of
  `(path, sha256)` so refactors that must not change output can prove it

### Changed

- **xtask**: `cargo xtask release --bump <level>` promotes this file's
  `[Unreleased]` section to the next version, and `cargo release` runs the
  same step through its `cargo xtask changelog` hook. The old command
  generated a section from commit messages with git-cliff, ran `cargo cliff`
  (which does not exist) and tagged the section `vmajor`
- **images**: The hero image cache key is a digest of the source file's
  bytes and the encoding quality, not its absolute path and mtime. Variant
  filenames are now identical on every machine and checkout, so unchanged
  images keep stable URLs across deployments and the golden output test
  records them as is
- **build**: A page with a frontmatter `slug` is served at *section path +
  slug*, as documented (`content/blog/e.md` with `slug = "renamed-entry"` is
  `/blog/renamed-entry/`). It was served at the root (`/renamed-entry/`)
  regardless of its directory. Served URLs now come from the Site Tree for
  every page; nothing downstream reinterprets `slug`. A site that relied on
  the old address can keep it with `aliases = ["/renamed-entry/"]`
- **build**: Section listings use the domain's ordering for every
  `sort_by`. `"date"` puts undated pages **last** (they were listed first),
  and `"title"` compares **case-insensitively** (it was byte order, so
  `Banana` sorted before `apple`). Ties keep tree order
- **build**: Feeds syndicate dated pages only. Entries come from
  `derivation::recent` — every non-draft page with a `date`, newest first —
  so section index pages (the home page, `/blog/`) and undated pages
  (`/about/`) no longer appear, and an undated page is no longer stamped
  with the build time and re-announced on every build (#44). Ties on date
  keep tree order, so feed output is deterministic
- **build**: A section's `section.pages` are its **direct children only**.
  Previously every page whose URL started with the section's URL was listed,
  so the root page listed the entire site and `blog/` listed pages of any
  section nested under it (#70). Sites that relied on the root listing posts
  from a subsection should add `pages_from = ["blog"]` to the root
  `_index.md`
- **domain**: `derivation::aggregate` returns membership only (receiver's
  pages, then each donor's, in tree order); ordering is the caller's
- **build** (internal): Taxonomies, feeds and the sitemap take their
  membership from the tree (`group_by_terms`, `documents`) and join the
  rendered page by content file. `build_taxonomy_map`, `generate_feeds` and
  `generate_sitemap` take the `SiteTree`. `RouteRegistry` iterates in
  registration (tree) order
- **routes** (internal): `RouteRegistry` is derived from the tree with
  `RouteRegistry::from_tree`, and `pipeline::discover_routes` (which the
  `routes` command uses) returns it, so every listed path is the served URL.
  A page with a frontmatter `slug` is keyed by section path + slug
  (`/blog/renamed-entry/`), the documented model; `RouteDiscovery::discover`,
  the legacy file walk keyed by filename, remains only as a cross-check in
  tests
- **domain**: `Slug` accepts any non-empty URL path segment without `/`,
  `.`/`..` or control characters — slugification is the generator's job, and
  frontmatter slugs are used verbatim. `PageNode`/`SectionNode` carry
  `content_file` (relative to the content directory). `SiteTree::recent()`
  moved to `derivation::recent(tree, include_drafts)`

### Removed

- **content**: `content::Section` and its private frontmatter parser, which
  rejected empty `+++\n+++\n` frontmatter that `Page` accepted (#8). Sections
  are `taxus_domain::SectionNode`s in the `SiteTree`; nothing in the build
  used `Section` since the tree was wired in. The `Paginator`,
  `PaginatedSlice`, `PaginationConfig` and `PaginationInfo` types that only
  `Section` used go with it; section pagination is `render_paginated_section`
  in the pages stage
- **content**: `TaxonomyMap::from_pages`, dead code keyed by URL path while
  the build keys terms by content file (#7)
- **tooling**: git-cliff and `cliff.toml`. The changelog is written by hand,
  one entry per change, under `[Unreleased]`; generating it from commit
  messages skipped every commit not in conventional format and pasted the
  file's header in again on each release
### Fixed

- **routes**: On Windows a nested content directory (`content/blog/2026/`)
  produced the URL `/blog-2026/` instead of `/blog/2026/`: the directory
  path reached the slugifier with a backslash, which is not a segment
  separator there. Directory segments are now joined with `/` before
  slugifying on every platform
- **tests**: The golden output test hashes text outputs with CRLF folded to
  LF, so a `core.autocrlf=true` checkout (the Windows default) matches the
  committed manifests; a test builds a CRLF copy of a fixture to pin this
- **content**: `Page::source` keeps the directory. `Page::from_file` stores
  the path it was given instead of the bare file name, and the new
  `Page::from_file_in(content_dir, relative)` — which the build now uses —
  stores the content-relative path (`blog/post-1.md`), so frontmatter errors
  name the file the way the author knows it (#23)
- **build**: `sort_by = "weight"` on a section now orders its pages by
  `weight` (lowest first). It silently fell back to a title sort (#5)
- **build**: Generated output is deterministic. Feed entries, taxonomy term
  listings, section listings with tied dates and the search index ordered
  tied sort keys by `HashMap` iteration order and could differ between two
  builds of the same site; documents are now visited in tree order

## [0.7.0] - 2026-09-07

### Added

- **images**: Lossy WebP encoding via libwebp (the `webp` crate), behind the
  new `webp-lossy` cargo feature, enabled by default. Without the feature
  (`--no-default-features`) WebP output falls back to the `image` crate's
  lossless encoder and a warning is logged once per build that
  `images.quality` is ignored for WebP (#34)
- **config**: `images.quality` is validated (1–100) and `images.format` must
  be `"webp"`, `"jpeg"`, `"jpg"` or `"png"`; `"jpg"` is normalised to
  `"jpeg"`. `SiteConfig::from_file` now calls `validate()` (#34)
- **init**: The scaffolded `site.toml` includes a commented `[images]` section

### Documentation

- Document `--host`, `slugify`, and `[markdown]`; sync api-reference
- Fix corrupted pipeline diagram and feed limit docs

### Fixed

- **images**: `images.quality` was never applied. Every format was written
  with the `image` crate's default encoder settings, and because the default
  format is WebP, for which that encoder is lossless-only, every hero image
  variant shipped at full lossless size regardless of `quality`. JPEG now
  uses `quality` via `JpegEncoder::new_with_quality`, WebP is lossy at
  `quality` (see Added), and PNG ignores it by design. The variant filename
  hash now includes the effective quality, so changing `quality` in
  `site.toml` invalidates the cache (#34)

### Note

- Existing sites will see their hero image variants re-encoded once on the
  next build, because the cache key now includes `quality`; the new WebP
  variants are substantially smaller than the previous lossless ones. Stale
  variants with the old hash are not removed automatically; run
  `taxus clean` to drop them

## [0.6.1] - 2026-09-06

### Fixed

- **build**: `SiteBuilder::build()` no longer panics when a template calls
  `island()` and the caller is not on a multi-thread tokio runtime. Island SSR
  used `block_in_place` + `Handle::current().block_on`, which requires an
  ambient *multi-thread* runtime: the documented library usage from a plain
  `fn main` panicked with "there is no reactor running", and any
  `#[tokio::test]` or other `current_thread` runtime panicked in
  `block_in_place`. Only the `#[tokio::main]` CLI path worked. The earlier
  per-call `current_thread` runtime (0.1.18) panicked in the opposite case,
  "Cannot start a runtime from within a runtime". Island futures are now driven
  on a dedicated scoped thread by a process-wide `current_thread` runtime
  (`build/ssr.rs`), so island SSR works from sync code, from `current_thread`
  and `multi_thread` runtimes, and from `spawn_blocking`, with identical HTML
  output (#37)

## [0.6.0] - 2026-09-06

### Added

- **serve**: `--host <ADDR>` flag (and `DevServerConfig::with_host`) to choose
  the address the dev server listens on. Use `taxus serve --host 0.0.0.0` to
  expose the server on your local network, e.g. to test on a phone (#35)

### Changed

- **serve**: The dev server now binds to `127.0.0.1` by default instead of
  `0.0.0.0`. Previously `taxus serve` exposed the site and its live-reload
  WebSocket to every device on the network without asking. **This is a
  behaviour change**: if you relied on reaching the dev server from another
  machine, pass `--host 0.0.0.0` to restore the old behaviour (#35)
- **serve**: The "listening on" log line and the `--open` URL now reflect the
  address actually bound, substituting `127.0.0.1` / `[::1]` for the
  non-browsable wildcard addresses and bracketing IPv6 hosts

## [0.5.2] - 2026-09-05

### Documentation

- Note yanked-crate audit failures in the release procedure

### Fixed

- **serve**: Serialize and coalesce dev-server rebuilds. The initial build and
  watcher-triggered rebuilds now share one lock so two builds can never write
  to the output directory at once, and change events that arrive while a build
  is running are drained into a single follow-up rebuild instead of one per
  event (#36)

### Miscellaneous

- **deps**: Bump chacha20 to 0.10.2 (yanked 0.10.1)

## [0.5.1] - 2026-08-29

### Changed

- Phase 4 Batch A — hygiene fixes (#4, #11, #15, #16, #21, #24)
- Fix fmt indentation in test fixtures

### Fixed

- **docs**: Repair stale doc example for SectionContext::with_section

## [0.5.0] - 2026-08-26

### Added

- **scaffold**: Section meta/OG tags; SectionContext.permalink (#29)
- **markdown**: GFM task lists, footnotes, strikethrough; heading anchors and page.toc (#30, #31)

## [0.4.0] - 2026-08-26

### Added

- **slugify**: Slugify content paths and normalize aliases (#27, #9)

## [0.3.3] - 2026-08-25

### Fixed

- Phase 1 bug batch — #20, #33, #28, #25

## [0.3.2] - 2026-08-25

### Added

- Make islands first-class and enabled by default
- **islands**: Enable islands feature by default

### Changed

- Fix rustfmt indentation in section template concat

### Fixed

- **telemetry**: Always install a tracing subscriber; flags beat RUST_LOG
- **build**: Respect --dry-run when writing WASM client output
- **assets**: Respect --dry-run in SCSS compilation and static file copying
- **templates**: Register tera-contrib date filter for v2 parity

### Miscellaneous

- Update dependencies
- Fix clippy lints
- **deps**: Upgrade tera to v2, tower-http to 0.7, wasm-bindgen to 0.2.126

## [0.1.87] - 2026-04-24

### Changed

- **Dev server static file serving** (`taxus-generator/src/serve/server.rs`): Replaced the hand-rolled `HtmlInjectService` (~130 lines reimplementing static file serving with a 17-entry MIME type map) with `tower_http::services::ServeDir`. The new implementation provides proper MIME type detection via `mime_guess`, `Content-Length`, `Last-Modified` caching headers, path traversal protection, `index.html` resolution, and `404.html` fallback support via `not_found_service`.

- **Clean-URL rewriting and live-reload injection** (`taxus-generator/src/serve/server.rs`): A new axum middleware (`rewrite_and_inject_middleware`) handles the two remaining pieces of custom dev-server logic: rewriting extensionless paths to their `.html` equivalents and injecting the live-reload WebSocket `<script>` into HTML responses.

### Removed

- **`HtmlInjectService`** struct and its `impl tower::Service`: Dead code eliminated — file serving is now handled entirely by `ServeDir`.
- **`DevServer::reload_sender()`**: Always returned `None`; removed along with the unused `reload_tx` field on `HtmlInjectService`.

### Added

- **`http-body-util`** dependency (`taxus-generator/Cargo.toml`): Required for the new middleware implementation.
- **31 integration tests** (`taxus-generator/src/serve/server.rs`): Cover clean-URL resolution, live-reload injection, MIME type handling, status code preservation, caching headers, and 404 fallback behavior.

## [0.1.86] - 2026-04-24

### Added

- **`xtask` workspace member**: Initial setup for project maintenance tasks.
  - `xtask/Cargo.toml`: New crate using workspace package metadata.
  - `xtask/src/main.rs`: Stub entry point.
  - `.cargo/config.toml`: Added `xtask` cargo alias (`cargo xtask` → `run --package xtask --`).

## [0.1.85] - 2026-04-24

### Fixed

- **Clippy lints** (`taxus-common/src/hooks/custom_hooks.rs`): Resolved clippy warnings in the `use_click_outside` hook.

## [0.1.84] - 2026-04-24

### Fixed

- **Clippy lints** (`taxus-common/src/components/search_box.rs`): Resolved clippy warnings.

## [0.1.83] - 2026-04-24

### Changed

- **Workspace dependencies** (`Cargo.toml`, `Cargo.lock`): Updated dependencies across the workspace.

## [0.1.82] - 2026-04-24

### Improved

- **SearchBox click-outside clearing** (`taxus-common/src/components/search_box.rs`): The search box now clears its results and input field when the user clicks outside the component, providing a cleaner dismissal UX.

### Added

- **Custom hooks module** (`taxus-common/src/hooks/`): New module for reusable Yew hooks.
  - `use_click_outside`: Custom hook that invokes a callback when a click event occurs outside the referenced DOM node. Uses `use_effect_with` to attach/detach a document-level click listener.
  - `taxus-common/src/hooks.rs`: Module declaration and re-exports.
  - `taxus-common/src/hooks/custom_hooks.rs`: Hook implementations.

## [0.1.81] - 2026-04-16

### Improved

- **SearchBox rendering and stability** (`taxus-common/src/components/search_box.rs`): Refactored component for better stability and cleaner code. Simplified state management and improved error handling in search queries.

- **Search index generation** (`taxus-generator/src/build/pipeline/search.rs`): Enhanced search index generation with better error handling and improved document processing.

## [0.1.80] - 2026-04-15

### Fixed

- **Race condition in WASM initialization** (`taxus-client/src/main.rs`): Fixed timing issue where WASM hydration could fail if the module started initializing before the DOM was ready. The hydration now waits for DOMContentLoaded when needed.

### Changed

- **Base template scaffold** (`taxus-generator/src/init/scaffold.rs`): Updated WASM initialization script to use deferred loading pattern for improved reliability.

## [0.1.79] - 2026-04-14

### Added

- **`class` prop for island components** (`taxus-common/src/components/`): Both `SearchBox` and `Counter` now accept an optional `class` prop that appends custom CSS classes to the component's outer `<div>`. This enables template authors to pass styling hooks via the `island()` Tera function:
  ```html
  {{ island(component="SearchBox", class="docs-search") | safe }}
  ```

### Changed

- **Tera island renderer** (`taxus-generator/src/templates/renderer.rs`): Updated to support the new `class` prop for all island components.

- **Hydration client** (`taxus-client/src/main.rs`): Updated hydration logic to pass the `class` prop during component initialization.

## [0.1.77] - 2026-04-14

### Fixed

- **Dev server responsiveness during rebuilds** (`taxus-generator/src/serve/server.rs`): The dev server was blocking during image processing, causing browser timeouts on sites with hero images. Rebuilds now run in Tokio's `spawn_blocking` thread pool, allowing the async runtime to continue serving requests while rebuilds are in progress.

### Changed

- **Home template** (`get-taxus-org/templates/home.html`): Added dedicated home template to prevent blog listings from appearing on the landing page. The `section.html` template renders `section.pages`, which caused blog posts to appear on the root landing page. The new `home.html` template only renders section content without the page listing.

## [0.1.76] - 2026-04-14

### Fixed

- **`build_taxonomy_map` key mismatch** (`taxonomy.rs`): Replaced the function body to use `route.content_file` as the page identifier instead of converting to `Vec<Page>` and calling `TaxonomyMap::from_pages`. The old implementation stored URL paths (e.g., `/first-post/`) which never matched the `page_lookup` keys built from `route.content_file` (e.g., `blog/first-post.md`), causing all term page lists to be empty.

### Added

- **Taxonomy list templates in scaffold** (`scaffold.rs`): `tags.html`, `categories.html`, and `series.html` are now created by `taxus init`, generating listing pages at `/tags/`, `/categories/`, and `/series/`.
- **Taxonomy term templates in scaffold** (`scaffold.rs`): `tags_term.html`, `categories_term.html`, and `series_term.html` are now created by `taxus init`, generating individual term pages (e.g., `/tags/rust/`, `/categories/tutorial/`).
- **Test coverage for taxonomy term page rendering** (`taxonomy.rs`): Added `test_render_taxonomy_term_pages_with_templates` verifying that term pages render correctly when templates exist, correct posts appear on each term page, and output file paths are correct.
- **Fixture templates for taxonomy tests** (`tests/fixtures/template_site/templates/`): Added `tags.html`, `categories.html`, `series.html`, `tags_term.html`, `categories_term.html`, `series_term.html` so integration tests exercise the full taxonomy rendering path.
- **Blog post: Search Island** (`get-taxus-org/content/blog/2026-04-14-taxus-feature-focus-search-island.md`): New feature focus post about the client-side search island.
- **Blog taxonomy frontmatter** (`get-taxus-org`): Added `tags`, `categories`, and `series` frontmatter to all existing blog posts.
- **Blog section template** (`get-taxus-org/templates/blog.html`): Custom section template with sub-navigation for Tags, Categories, and Series.
- **Taxonomy links in page template** (`get-taxus-org/templates/page.html`): Posts now display their tags, categories, and series with links to the corresponding taxonomy pages.

### Changed

- **Scaffold file count**: Increased from 11 to 17 (6 new taxonomy templates).
- **`test_render_taxonomy_pages_no_templates` → `test_render_taxonomy_pages_with_list_and_term_templates`**: Updated to verify both list and term pages render when templates exist (fixture now includes all taxonomy templates).
- **Documentation**: Updated `getting-started.md`, `templates.md`, `content.md`, and `README.md` to reflect taxonomy template scaffolding and template context.

## [0.1.74] - 2026-04-14

### Added

#### WASM Client Built Into Binary at Compile Time

- **Build Script** (`taxus-generator/build.rs`): New build script that compiles the WASM client at Cargo build time
  - When the `islands` feature is enabled, the build script automatically compiles `taxus-client` to `wasm32-unknown-unknown`
  - Uses `wasm-bindgen-cli-support` to generate JS bindings directly in the build script (no external `trunk` or `wasm-bindgen` CLI required)
  - WASM artifacts are placed in `OUT_DIR` and embedded into the generator binary via `include_bytes!`
  - Eliminates the need for a separate WASM build step after running `taxus build`
  - Build script reruns when `build.rs` or `../taxus-client/src` changes

- **Embedded WASM Pipeline** (`taxus-generator/src/build/pipeline/wasm.rs`): Simplified to write embedded WASM bytes at build time
  - `CLIENT_JS` and `CLIENT_WASM` constants use `include_bytes!` with `OUT_DIR` paths
  - `build_wasm_client()` now simply writes the embedded files to `dist/wasm/`
  - Removed runtime `cargo build`, `wasm-bindgen`, and `wasm-opt` subprocess invocations
  - Removed `WasmBuildOutput` struct fields (simplified to paths + size)

### Changed

- **Workspace Version**: Bumped to 0.1.74
- **Build Pipeline**: Now 15 stages with `islands` feature (was 14); stage 14 writes embedded WASM client
- **`wasm-bindgen-cli-support`**: Moved from runtime dependency to `build-dependency` in `taxus-generator/Cargo.toml`
- **`WasmError` enum**: Removed from `taxus-generator/src/error.rs` (no longer needed — build-time panics replace runtime errors)
- **`GeneratorError::Wasm` variant**: Removed (WASM build failures now cause compile-time panics in `build.rs`)
- **Builder log messages**: Stage 14 now says "Writing WASM client" instead of "Building WASM client"
- **`taxus-client/Cargo.toml`**: Bumped `wasm-bindgen` from 0.2.114 to 0.2.118

### Removed

- **`taxus-client/Trunk.toml`**: Deleted — no longer needed since WASM is built by `build.rs`
- **`taxus-client/index.html`**: Deleted — was the Trunk entry point, no longer required
- **`trunk` dependency**: Users no longer need to install Trunk for WASM islands support
- **Runtime WASM build functions**: Removed `cargo_build_wasm()`, `find_wasm_artifact()`, `run_bindgen()`, `run_wasm_opt()` from `wasm.rs`
- **WASM unit tests**: Removed `find_wasm_artifact_release`, `find_wasm_artifact_debug`, `find_wasm_artifact_missing` tests (no longer applicable)

## [0.1.73] - 2026-04-12

### Changed

- **Workspace Version**: Bumped to 0.1.73

### Added

- **WASM Build Pipeline** (`taxus-generator/src/build/pipeline/wasm.rs`): Initial runtime WASM client build module
  - `build_wasm_client()`: Orchestrates `cargo build`, `wasm-bindgen`, and optional `wasm-opt` as subprocesses
  - `WasmBuildOutput`: Result type with JS path, WASM path, and binary size
  - `WasmError` enum: Error type for `ToolMissing` and `BuildFailed` variants
  - Integrated into `SiteBuilder` as pipeline stage 14/15
  - Added `wasm-bindgen-cli-support` as a runtime dependency of `taxus-generator`

### Removed

- **`taxus-client/Trunk.toml`**: Deleted — WASM build no longer uses Trunk
- **`taxus-client/index.html`**: Deleted — was the Trunk entry point

## [0.1.72] - 2026-04-12

### Fixed

- **Blog Post Index Pages** (`taxus-generator/src/build/pipeline/pages.rs`): Removed early return in `collect_child_pages()` that prevented blog posts from appearing on their section's index page when the section route was `"/"` (root)

### Changed

- **Workspace Version**: Bumped to 0.1.72

## [0.1.71] - 2026-04-12

### Fixed

- **Clippy Lints** (`taxus-common`): Replaced redundant closures with associated function refs (`String::new`, `Vec::new`) in `SearchBox` component
- **Clippy Lints** (`taxus-common`): Derived `Default` for `SearchIndex` instead of manual implementation
- **Clippy Lints** (`taxus-common`): Used `HashMap::entry` API instead of `contains_key`/`insert` pattern in `add_document` and `search` methods
- **Clippy Lints** (`taxus-common`): Used `.iter()` instead of `.into_iter()` on slice reference in `stem()`
- **Doctest Fix** (`taxus-generator/src/serve.rs`): Fixed doc example for `DevServer::new()` which was missing the required `RebuildFn` argument

## [0.1.68] - 2026-04-12

### Added

#### Responsive Hero Images

- **Image Processing Module** (`taxus-generator/src/images/`): New module for responsive image handling
  - `ImageProcessor`: Reads source images, generates responsive variants at configurable widths, supports WebP/JPEG/PNG output, and caches results with content-hash-based filenames
  - `render_picture()`: Generates `<picture>` element HTML with `<source srcset>` and `<img>` fallback
  - `ImageRegistry`: HashMap-based storage for processed image metadata keyed by source path
  - `ProcessedImage`, `ImageVariant`, `ImageMeta`: Rich types for image metadata

- **Image Configuration** (`site.toml` `[images]` section):
  - `widths`: Responsive breakpoint widths (default: `[400, 800, 1200]`)
  - `quality`: Output quality 1–100 (default: `80`)
  - `format`: Output format — `"webp"`, `"jpeg"`, or `"png"` (default: `"webp"`)
  - `output_dir`: Subdirectory within `dist/` for processed images (default: `"images"`)

- **Hero Image Frontmatter** (`hero_image` and `hero_alt` fields):
  - `hero_image`: Relative path to a co-located image file
  - `hero_alt`: Alt text for the hero image; falls back to page title if not set

- **Hero Template Context** (`page.hero` object in Tera templates):
  - `src`: Fallback `<img>` src (middle variant)
  - `srcset`: Full srcset string for `<source>` element
  - `width` / `height`: Original image dimensions for layout shift prevention
  - `alt`: Alt text
  - `mime_type`: MIME type (e.g., `"image/webp"`)

- **Build Pipeline Stage 4** (`process_images`): New pipeline stage that processes hero images between content processing and co-located asset copying (pipeline expanded from 13 to 14 stages)

- **Error Handling** (`ImageError` enum): New error type covering NotFound, DecodeFailed, EncodeFailed, ResizeFailed, Io, and InvalidConfig variants

- **Dev Server**: Added `image/webp` MIME type support for serving WebP files

- **Default Template** (`init/scaffold.rs`): Scaffolded `page.html` now includes a hero image `<picture>` block

- **Test Fixtures**: New `tests/fixtures/hero_site/` with hero image frontmatter

- **Integration Tests** (`tests/hero_images.rs`): 7 tests covering variant generation, HTML output, alt text fallback, registry, and picture rendering

### Changed

- **Workspace Version**: Bumped to 0.1.68
- **Build Pipeline**: Stages renumbered from 13 to 14 to accommodate the new image processing stage
- **Syntax Highlighting Colors** (`get-taxus-org/styles/main.scss`): Updated code block colors for better contrast
- **Image Responsive Styling**: Added `height: auto` to `img, picture, video, canvas, svg` rule in project site styles

## [0.1.67] - 2026-04-11

### Added

#### SearchBox Island Component

- **SearchBox Component** (`taxus-common/src/components/search_box.rs`): Production-ready search UI component
  - Debounced input (200ms) to avoid excessive queries
  - Minimum 2 characters before searching
  - Configurable `placeholder` and `max_results` props
  - CSS classes for styling: `.search-box`, `.search-input`, `.search-results`, `.search-result`, `.search-result-link`, `.search-result-summary`

- **WASM Search Function** (`taxus-client/src/search.rs`): Client-side search bindings
  - `search(query)`: Async function exposed to WASM via `#[wasm_bindgen]`
  - Lazy-loads search index on first use (cached in thread-local storage)
  - Returns results as `JsValue` for JavaScript interop

- **Generator Integration** (`taxus-generator/src/templates/renderer.rs`):
  - `SearchBox` registered in island SSR registry
  - Props: `placeholder` (default: "Search..."), `max_results` (default: 5)

- **Client Hydration** (`taxus-client/src/main.rs`):
  - `SearchBox` registered in hydration registry
  - Hydrates with props from `data-props` JSON

### Changed

- **Documentation** (`docs/src/search.md`): Completely rewritten
  - Documented `SearchBox` component usage and props
  - Added CSS class reference for styling
  - Explained component architecture (debouncing, lazy loading, WASM bindings)
  - Removed outdated example code

- **Documentation** (`docs/src/islands.md`):
  - Updated registry examples to include `SearchBox`
  - Added "Built-in Islands" section documenting Counter and SearchBox
  - Clarified Counter is an example/proof-of-concept

## [0.1.66] - 2026-04-10

### Added

#### Full-Text Search Index

- **Search Module** (`taxus-common/src/search.rs`): TF-IDF search index for client-side search
  - `SearchDocument`: Metadata record for indexed pages (id, title, path, summary, tags, categories)
  - `SearchIndex`: Main index structure with inverted index mapping stems to (doc_id, tfidf_score) pairs
  - `tokenize()`: Split text into lowercase tokens, filter words < 3 characters
  - `stem()`: Apply English Porter stemmer using `rust-stemmers`
  - Postcard serialization for compact binary output

- **Pipeline Integration** (`taxus-generator/src/build/pipeline/search.rs`):
  - Stage 12 in build pipeline (islands feature only)
  - `generate_search()`: Build index from processed pages
  - `write_search_index()`: Write `dist/search_index.bin`

- **Documentation**: New `docs/src/search.md` covering:
  - Enabling search (requires `islands` feature)
  - Indexing pipeline and TF-IDF scoring
  - Client-side integration with Yew/WASM
  - API reference for search types

### Changed

- **Build Pipeline**: Updated from 12 to 13 stages (search index generation is stage 12 with `islands` feature)
- **README.md**: Added "Full-Text Search" to features list, updated docs links
- **docs/src/SUMMARY.md**: Added Search entry
- **docs/src/architecture.md**: Updated pipeline diagram with search stage
- **docs/src/api-reference.md**: Added `taxus-common::search` and `build::pipeline::search` documentation
- **docs/src/islands.md**: Added cross-reference to search documentation

## [0.1.46] - 2026-04-03

### Added

- **Project Site**: Added `get-taxus-org` site directory with full site content
  - Content pages: `_index.md`, getting started, blog posts
  - Templates: `base.html`, `page.html`, `section.html`, `404.html`
  - Styles: `main.scss` with full styling
  - Static assets: favicon and scripts
  - Blog content with SEO meta tags

### Fixed

- **HtmlInjectService**: Added missing `application/xml` content type for proper XML file serving
- **Internal Links**: Fixed bug in internal link resolution and CLI `--dir` command handling

### Changed

- **Counter Component**: Updated counter component styling and structure
- **Single Page Blog**: Removed special case that prevented single-page blog sites
- **Tagline Field**: Added `tagline` frontmatter field, cleaned up duplication in template rendering
- **Pages Module**: Refactored `pages.rs` and associated tests for improved readability

## [0.1.45] - 2026-04-03

### Added

#### Syntax Highlighting

- **Tree-sitter Highlighting** (`taxus-generator/src/highlighting/`): Syntax highlighting for code blocks
  - `Highlighter`: Main highlighter using tree-sitter grammars
  - Support for 30+ languages via tree-sitter grammar crates
  - Highlight themes: base16-256, base16-mocha, base16-ocean, base16-eighties
  - Integration with markdown processing pipeline

- **Dependencies Added**:
  - `tree-sitter` and `tree-sitter-highlight` for parsing and highlighting
  - Language grammar crates: tree-sitter-rust, tree-sitter-javascript, tree-sitter-python, etc.

### Changed

- **Module Structure**: Refactored from `mod.rs` pattern to filename-based modules
  - `assets/mod.rs` → `assets.rs`
  - `build/mod.rs` → `build.rs`
  - `content/mod.rs` → `content.rs`
  - `feed/mod.rs` → `feed.rs`
  - `routes/mod.rs` → `routes.rs`
  - `serve/mod.rs` → `serve.rs`
  - `templates/mod.rs` → `templates.rs`

## [0.1.44] - 2026-04-03

### Fixed

- **Dev Server Islands**: Fixed tokio runtime issue that prevented islands from loading
  - Corrected async runtime handling in dev server
  - Fixed WebSocket connection for live reload
  - Islands now hydrate properly in development mode

### Changed

- Updated dependencies in Cargo.lock

## [0.1.43] - 2026-04-02

### Changed

- **Naming Consistency**: Completed renaming to "taxus" throughout the codebase
  - Updated CLI help text and error messages
  - Updated documentation to use `taxus` command
  - Updated telemetry and logging references

## [0.1.42] - 2026-04-02

### Changed

- **Project Renaming**: Renamed project from "generator/client/common" to "taxus-*"
  - `generator` → `taxus-generator`
  - `client` → `taxus-client`
  - `common` → `taxus-common`
  - Updated all import paths and references
  - Updated documentation to reflect new naming

## [0.1.41] - 2026-04-02

### Changed

- **Frontend Refactor**: Refactored client and common crates
  - Consolidated component structure
  - Simplified client entry point
  - Improved counter component implementation

## [0.1.40] - 2026-04-01

### Changed

- **Init Module**: Minor refactoring to init module
  - Improved scaffolding structure
  - Cleaned up initialization code

## [0.1.39] - 2026-04-01

### Changed

- **main**: Break main up into submodules

## [0.1.36] - 2026-03-29

### Added

- **pagination**: Wire paginator into build pipeline

### Documentation

- Fix issues with CHANGELOG.md

## [0.1.35] - 2026-03-29

### Added

#### Release Automation

- **git-cliff Integration**: Automated changelog generation with conventional commits
  - `cliff.toml` configuration for changelog formatting
  - Groups commits by type: Added, Fixed, Changed, Documentation, Miscellaneous
  - Automatically generates version entries from commit messages

- **release.toml**: Release workflow configuration
  - Consolidated release process configuration
  - Disabled crates.io publishing (publish = false)

### Changed

- **Release Workflow**: Fixed git-cliff workdir path for correct changelog generation
- **Cleanup**: Removed duplicate `generator/CHANGELOG.md` file

## [0.1.34] - 2026-03-28

### Added

#### 404 Page Handling

- **404.html Template**: New template generated during `taxus init`
  - Renders a user-friendly 404 page with site styling
  - Available at `/404.html` in the output directory
  - Uses the same base template as other pages

- **Development Server 404 Support**: `serve` command now serves 404.html for unknown routes
  - Falls back to 404.html content with 404 status code
  - Works with the live reload WebSocket connection
  - Provides better development experience when testing navigation

### Fixed

- **Section Content Rendering**: Section templates now properly render content
  - Added `description` field to `SectionContext`
  - Added `content` field to `SectionContext` for rendered markdown content
  - Section `_index.md` files now correctly populate template variables

- **Output Directory Creation**: `robots.txt`, `sitemap.xml`, and feed files now properly create output directories
  - `write_robots()`, `write_sitemap()`, and `write_feeds()` now call `fs::create_dir_all()`
  - Previously failed if the output directory didn't exist before these stages

### Changed

- **Clippy Lint Fixes**: Resolved all clippy warnings across the codebase
  - Updated dependencies to latest versions
  - Improved code quality and idiomatic Rust patterns

- **Template Variable Rendering**: Refined template context serialization for cleaner output

## [0.1.29] - 2026-03-22

### Added

#### Page Permalinks

- **`page.permalink` Field**: Pre-computed absolute URL in template context
  - Combines `site.base_url` and `page.path` with proper slash handling
  - No double slashes or missing slashes (e.g., `https://example.com/about/`)
  - Available in all templates via `{{ page.permalink }}`
  - Useful for canonical tags: `<link rel="canonical" href="{{ page.permalink }}" />`
  - Useful for Open Graph meta tags: `<meta property="og:url" content="{{ page.permalink }}" />`

- **`compute_permalink` Function**: Public helper for URL construction
  - Handles edge cases: trailing slashes on base_url, leading slashes on path
  - Exported from `taxus_lib::templates` module

### Changed

- **Feed Generation**: Now uses `compute_permalink` for consistent URL building
- **Sitemap Generation**: Now uses `compute_permalink` for consistent URL building
- **Documentation**: Updated templates.md and api-reference.md with permalink field

## [0.1.28] - 2026-03-22

### Added

#### Internal Links

- **Internal Link Resolution**: Reference other pages by content file path with build-time validation
  - `@/path/to/file.md` syntax in markdown links
  - Links are resolved to actual URL paths at build time (e.g., `@/about.md` → `/about/`)
  - Build fails with clear error if target doesn't exist
  - Works with nested paths (e.g., `@/blog/first-post.md`)

- **Error Handling**: New `BrokenInternalLink` error variant
  - Clear error messages: `Broken internal link in 'blog/my-post.md': target '@/missing.md' not found`
  - Helps catch broken links before they reach production

- **Route Registry Helper**: New `find_by_content_file` method
  - Looks up routes by their source content file path
  - Used internally for internal link resolution

### Changed

- **Build Pipeline**: Internal link resolution happens in `process_content` before markdown-to-HTML conversion
- **Documentation**: Added internal links section to content documentation

## [0.1.27] - 2026-03-22

### Added

#### Sitemap Generation

- **Sitemap.xml Generation**: Automatic sitemap generation for SEO optimization
  - All routes (pages and sections) are included
  - Draft pages are excluded from the sitemap
  - URLs constructed from `base_url` + route path
  - `<lastmod>` dates included when pages have a `date` field
  - Priority: home=1.0, sections=0.8, pages=0.7
  - Changefreq: weekly for home, monthly for others

- **Build Pipeline Integration**: New Stage 7 for sitemap generation
  - Runs after robots.txt generation
  - Returns `GeneratedSitemap` with content and URL count
  - Respects `dry_run` mode

#### Robots.txt Generation

- **Robots.txt Generation**: Automatic robots.txt for search engine crawlers
  - Default content allows all crawlers
  - Includes sitemap URL reference
  - Skipped if `static/robots.txt` exists (custom robots.txt preserved)

- **Build Pipeline Integration**: New Stage 6 for robots.txt generation
  - Runs after page rendering
  - Respects `dry_run` mode

### Changed

- **Build Pipeline**: Added Stages 6 and 7 (now 11 stages total)
  - Stage 6: Generate robots.txt
  - Stage 7: Generate sitemap.xml
  - Feeds and assets shifted to stages 9 and 10
- **BuildReport**: Added `sitemap_urls` field to track sitemap entry count

## [0.1.26] - 2026-03-22

### Added

#### Co-located Assets

- **Co-located Asset Copying**: Non-Markdown files in the content directory are automatically copied to the output directory
  - Images, PDFs, and other assets can be placed alongside content
  - Relative paths are preserved: `content/blog/photo.jpg` → `dist/blog/photo.jpg`
  - Markdown files (`.md`) are skipped (they become HTML pages)
  - Directory structure is preserved
  - Parent directories are created automatically

- **Build Pipeline Integration**: New Stage 4 for co-located asset copying
  - Runs between content processing and page rendering
  - Returns `AssetReport` for build report aggregation
  - Respects `dry_run` mode

### Changed

- **Build Pipeline**: Added Stage 4 for co-located asset copying (now 9 stages total)
- **Build Report**: Co-located assets are included in the asset report

## [0.1.24] - 2026-03-22

### Added

#### Pagination

- **Section Pagination**: Split large content collections across multiple pages
  - `sort_by` field in frontmatter: Sort by `date`, `weight`, or `title` (default: `date`)
  - `paginate_by` field: Number of items per page (e.g., `paginate_by = 10`)
  - `paginate_template` field: Custom template for pagination pages
  - `weight` field: Weight value for weight-based sorting
  - `updated` field: Update date for feed entries

- **Pagination Types**:
  - `PaginationConfig`: Configuration for pagination behavior
  - `SortBy` enum: Date, Weight, Title variants with serde support
  - `PaginationInfo`: Metadata for a paginated page (current, total, prev/next URLs)
  - `PaginatedSlice`: A single page's worth of content with metadata
  - `Paginator`: Core type that splits pages into slices and generates URLs

- **Pagination URLs**: Clean URL structure for paginated pages
  - First page: `/blog/`
  - Subsequent pages: `/blog/page/2/`, `/blog/page/3/`, etc.
  - Previous/next navigation URLs included in context

- **Template Context**: `PaginationContext` available in section templates
  - `current`: Current page number
  - `total`: Total number of pages
  - `per_page`: Items per page
  - `total_items`: Total items across all pages
  - `prev`: URL to previous page (if any)
  - `next`: URL to next page (if any)
  - `first`: URL to first page
  - `last`: URL to last page

#### RSS/Atom Feeds

- **Feed Generation**: Automatic RSS 2.0 and Atom feed generation
  - RSS 2.0 feed at `/rss.xml`
  - Atom feed at `/atom.xml`
  - Configurable feed paths and titles
  - Optional full content or summary-only feeds

- **Feed Configuration** (`site.toml`):
  - `feed.rss_enabled`: Enable/disable RSS feed (default: true)
  - `feed.atom_enabled`: Enable/disable Atom feed (default: true)
  - `feed.limit`: Maximum number of entries (default: 20)
  - `feed.full_content`: Include full content vs summary (default: false)
  - `feed.title`: Custom feed title (defaults to site name)
  - `feed.rss_path`: RSS feed path (default: `rss.xml`)
  - `feed.atom_path`: Atom feed path (default: `atom.xml`)

- **Feed Types**:
  - `FeedConfig`: Configuration for feed generation
  - `FeedEntry`: Single feed entry with title, url, summary, content, dates, author, tags
  - `FeedGenerator`: Main type with `generate_rss()` and `generate_atom()` methods

- **Feed Format Support**:
  - RSS 2.0 with RFC 2822 date formatting
  - Atom with RFC 3339 date formatting
  - XML escaping for special characters
  - Category/tag support in feed entries

### Changed

- **Build Pipeline**: Added Stage 6 for feed generation (now 8 stages total)
- **SectionContext**: Added `pagination: Option<PaginationContext>` field
- **Frontmatter**: Added `sort_by`, `paginate_by`, `paginate_template`, `weight`, `updated` fields

## [0.1.23] - 2026-03-22

### Added

#### Blog Post Enhancements

- **Summary/Excerpt Support**: Automatic and manual summary extraction for blog posts
  - `summary` field in frontmatter for explicit summaries
  - Automatic extraction from first paragraph
  - `<!-- more -->` marker support for manual summary breaks
  - Frontmatter summary takes precedence over automatic extraction
  - Markdown formatting stripped from summaries

- **Reading Time and Word Count**: Content metrics for blog posts
  - `word_count` field: Counts words in content (200 words per minute baseline)
  - `reading_time` field: Estimated reading time in minutes
  - Available in templates via `page.word_count` and `page.reading_time`

- **Slug Customization**: Custom URL paths for content
  - `slug` field in frontmatter for custom URL paths
  - Example: `slug = "my-custom-url"` produces `/my-custom-url/` instead of `/original-filename/`
  - Works with aliases for URL migration

#### Taxonomies

- **Tags, Categories, and Series**: Content organization system
  - `tags`: Multiple tags per page (e.g., `tags = ["rust", "web", "tutorial"]`)
  - `categories`: Multiple categories per page (e.g., `categories = ["programming", "tutorials"]`)
  - `series`: Single series assignment (e.g., `series = "Learning Rust"`)
  - All taxonomy fields are optional and default to empty/none

- **Taxonomy Data Structures**:
  - `TaxonomyKind` enum: Tag, Category, Series variants
  - `TaxonomyTerm` struct: Term name, slug, page count, associated pages
  - `TaxonomyMap` struct: Aggregates all taxonomies from processed pages
  - Automatic slugification of taxonomy terms for URL-friendly paths

- **Taxonomy Page Rendering**:
  - `build_taxonomy_map()`: Aggregates taxonomies from all pages
  - `render_taxonomy_pages()`: Renders taxonomy list and term pages
  - `write_taxonomy_pages()`: Writes taxonomy pages to output
  - Template contexts: `TaxonomyTermContext` and `TaxonomyListContext`
  - Taxonomy pages only rendered if corresponding templates exist

### Changed

- **PageContext**: Added `tags`, `categories`, `series`, `summary`, `word_count`, `reading_time` fields
- **Frontmatter**: Added `summary`, `slug`, `tags`, `categories`, `series` fields
- **Build Pipeline**: Added Stage 5 for taxonomy page rendering (now 7 stages total)

## [0.1.22] - 2026-03-22

### Added

#### Development Server with Hot Reloading

- **`serve` command**: New command for local development with live reload support
  - `taxus serve`: Starts a development server on port 3000
  - `--port` / `-p`: Custom port selection
  - `--site-dir`: Serve from a different directory
  - `--open`: Automatically open browser on start
  - WebSocket-based live reload with instant browser refresh on file changes

- **File watching**: Automatic rebuild on content, template, style, config, and static file changes
  - Uses `notify` 6.x for cross-platform file system watching
  - ~~100ms debounce to batch rapid changes~~ *(correction, 2026-09: this was never shipped — the
    100ms figure was `notify`'s poll interval, not a debounce. Event coalescing arrived with the
    `RebuildCoordinator` in 0.7.x; see #42 for the remaining debounce work.)*
  - Change categorization (Content, Template, Style, Static, Config, Unknown)

- **Browser integration**:
  - Live reload script injected into HTML pages
  - Error overlay displays build failures in the browser
  - Graceful error recovery when issues are fixed

- **Server features**:
  - Built on `axum` 0.8 (hyper-based) with WebSocket support
  - Custom `HtmlInjectService` for proper Content-Type handling
  - Dedicated `/favicon.ico` route with caching headers
  - Graceful shutdown via Ctrl+C

- **Dependencies added**:
  - `axum = "0.8"` with WebSocket support
  - `axum-extra = "0.10"` with typed-header feature
  - `tower = "0.5"` for service utilities
  - `tower-http = "0.6"` for filesystem serving
  - `tokio-stream = "0.1"` for async streams
  - `notify = "6.1"` for file watching
  - `futures-util = "0.3"` for async utilities
  - `webbrowser = "1.0"` for cross-platform browser opening

### Changed

- **`init` command output**: Now recommends `taxus serve --open` after scaffolding

## [0.1.21] - 2026-03-21

### Added

#### Structured Logging with Tracing

- **`tracing` crate integration**: Replaced `println!`/`eprintln!` with structured logging
  - Added `tracing = "0.1"` and `tracing-subscriber = { version = "0.3", features = ["env-filter"] }` dependencies
  - Created `generator/src/tracing.rs` module with `init()` and `init_with_level()` functions
  - Supports `RUST_LOG` environment variable for runtime log level configuration

- **CLI log level flags**:
  - `--verbose` / `-v`: Enables debug level logging for detailed output
  - `--quiet` / `-q`: Suppresses all but error messages
  - Default: Info level logging

- **Instrumented modules** with `#[instrument]` attributes and structured spans:
  - `generator/src/build/builder.rs`: Build stage logging (discover_routes, load_templates, process_content, render_pages, process_assets, write_output)
  - `generator/src/build/pipeline.rs`: Page rendering with `debug_span!`
  - `generator/src/build/report.rs`: Build summary and warnings
  - `generator/src/init/mod.rs`: Site initialization logging
  - `generator/src/routes/discovery.rs`: Route discovery with content directory context
  - `generator/src/assets/static_files.rs`: Static file copying operations
  - `generator/src/assets/styles.rs`: SCSS compilation operations

- **Structured error logging**:
  - `render_error()` now emits `tracing::error!` with structured fields
  - Includes error type, error message, and contextual hints

## [0.1.20] - 2026-03-21

### Added

#### Init Command Islands Flag

- **`--islands` flag for `init` command**: Scaffold sites with or without Yew/WASM hydration support
  - `taxus init my-site`: Creates a plain SSG site (no WASM hydration script in templates)
  - `taxus init my-site --islands`: Creates a site with islands support (includes WASM hydration script)
  - `InitOptions` struct now has `islands: bool` field with `with_islands()` builder method
  - `InitScaffolder` conditionally includes WASM hydration script in `base.html` based on flag

### Fixed

#### Clippy Warnings Resolved

- **`should_implement_trait`** in `generator/src/content/frontmatter.rs`:
  - Changed custom `from_str` method to implement `std::str::FromStr` trait

- **`result_large_err`** in `generator/src/bin/main.rs`:
  - Added `#[allow(clippy::result_large_err)]` to `run_build`, `run_clean`, `run_init`, `run_routes`

- **`ptr_arg`** in `generator/src/bin/main.rs`:
  - Changed `&PathBuf` parameters to `&Path` for idiomatic Rust

- **`field_reassign_with_default`** in `generator/src/build/report.rs`:
  - Fixed struct initialization to use `..Default::default()` syntax

- **`items_after_test_module`** in `generator/src/content/mod.rs`:
  - Moved `MockContentSource` definition before the test module

## [0.1.18] - 2026-03-20

### Added

#### Islands Architecture — Yew SSR + WASM Hydration

- **Counter Island Component** (`common/src/components/counter.rs`):
  - Yew `#[function_component(Counter)]` with `CounterProps { initial: i32 }`
  - Props derive `Serialize + Deserialize` for JSON round-trip (SSR → static HTML → hydration)
  - Renders `<div class="counter"><span>N</span><button>+</button></div>`
  - Increments count on click via `use_state`

- **`render_island_counter()` in `generator/src/build/pipeline.rs`**:
  - Renders the `Counter` component server-side at build time using `yew::ServerRenderer`
  - Creates a self-contained `tokio::runtime::Builder::new_current_thread()` runtime per call
    (avoids requiring an ambient tokio context from the synchronous `fn main()`)
  - Serializes `CounterProps` to JSON and wraps the SSR output in the hydration mount point:
    `<div data-island="Counter" data-props='{"initial":N}'>...SSR HTML...</div>`

- **`island()` Tera Custom Function** in `generator/src/templates/renderer.rs`:
  - Registered on the `TeraRenderer` during `from_dir()` construction
  - Callable in any Tera template: `{{ island(component="Counter", initial=3) | safe }}`
  - Dispatches to the appropriate `render_island_*` function by component name string
  - Unknown component names emit `<!-- unknown island: NAME -->` safely

- **`page.html` Default Template** (via `generator/src/init/scaffold.rs`):
  - Now includes `{{ island(component="Counter", initial=3) | safe }}` to demonstrate
    the islands pattern in every newly scaffolded site

- **`base.html` Default Template** (via `generator/src/init/scaffold.rs`):
  - Loads the WASM hydration bundle using the correct ES module pattern:
    ```html
    <script type="module">
      import init, * as bindings from "/wasm/client.js";
      const wasm = await init({ module_or_path: "/wasm/client_bg.wasm" });
      window.wasmBindings = bindings;
    </script>
    ```
  - Note: `wasm-bindgen` output is an ES module; a plain `<script src>` tag causes
    `Unexpected token 'export'` — `type="module"` is required

- **WASM Hydration Client** (`client/src/main.rs`):
  - Implemented `#[wasm_bindgen(start)]` entry point `hydrate_islands()`
  - Uses `#![no_main]` to suppress the implicit Rust binary entry symbol (prevents
    `entry symbol 'main' declared multiple times` error at compile time)
  - On startup: `document.querySelectorAll("[data-island]")` → deserialize `data-props`
    JSON → `yew::Renderer::<C>::with_root_and_props(el, props).hydrate()`
  - Added `hydrate_island()` dispatcher matching component name strings to Yew types

- **`client/index.html`**: New Trunk entry point (required by Trunk 0.21)
  - Contains `<link data-trunk rel="rust" data-wasm-opt="z" data-bin="client" />`

- **`client/Trunk.toml`**: Trunk build configuration
  - `dist = "../dist/wasm"` — writes WASM assets into a dedicated subdirectory,
    preventing Trunk's shell `index.html` from overwriting SSG-generated pages
  - `public_url = "/wasm/"` — ES module paths resolve to `/wasm/client.js`
  - `filehash = false` — disables content hashing for predictable filenames
    (`client.js`, `client_bg.wasm`) that match the hardcoded template references

### Changed

- **`common/src/components/mod.rs`**: Now only exports `counter` module
  (old placeholder components `home`, `about`, `layout`, `page` removed as they
  were unused and not hooked into the generator pipeline)

- **`common/Cargo.toml`**: Added `serde = { workspace = true }` dependency
  (required for `CounterProps` serialization)

- **`client/Cargo.toml`**: Added dependencies for WASM client:
  - `yew = { version = "0.23", features = ["hydration"] }`
  - `serde_json = "1.0"`
  - `wasm-bindgen = "0.2"`
  - `web-sys` with features: `Document`, `Window`, `HtmlElement`, `DomStringMap`,
    `NodeList`, `Element`

### Removed

- **`generator/src/init/templates.rs`** (`DefaultTemplates` struct):
  - Deleted as dead code — `InitScaffolder` in `scaffold.rs` never called it;
    it maintained its own duplicate template strings
  - All functional test coverage now lives in `scaffold.rs` unit tests and
    `generator/tests/init_scaffolding.rs` integration tests (no coverage lost)
  - `pub use init::DefaultTemplates` removed from `generator/src/lib.rs`

## [0.1.17] - 2026-03-19

### Added

#### CLI Improvements

- **`clean` Subcommand**: New standalone subcommand to remove the output directory
  - `taxus clean`: Delete generated files from the output directory
  - `taxus clean --dir PATH`: Clean a site in a different directory
  - Previously, cleaning required `taxus build --clean` which also triggered a build

- **`routes` Subcommand**: New diagnostic command to inspect discovered routes
  - `taxus routes`: List all routes that would be generated from the content directory
  - Displays a sorted table of URL path → source file → output file
  - Prints counts of total routes, pages, and sections
  - Useful for debugging route discovery without running a full build

- **`--quiet` / `-q` Flag on `build`**: Suppress all output except errors
  - Mutually exclusive with `--verbose`
  - Build summary is not shown; only errors are printed to stderr

- **`--output` / `-o PATH` Flag on `build`**: Override the output directory at runtime
  - Avoids editing `site.toml` just to preview output in a temporary location
  - Works with all other flags: `taxus build --output /tmp/preview --dry-run`

- **Richer Help Text**: All subcommands and arguments now have expanded descriptions
  - Root command includes a "Quick start" block
  - Each subcommand has a `long_about` with a description and usage examples
  - Every argument explains _what_ it is and _when_ to use it

- **Actionable Error Messages**: Errors now include a contextual `Hint:` line
  - `Config::NotFound` → suggests `taxus init` or `--dir`
  - `Build::NoContent` → suggests adding `.md` files to `content/`
  - `Template::NotFound` / `Template::DirNotFound` → suggests checking `templates/`
  - `Init::Cancelled` → silent (intentional user action)

#### InitReport Enhancements

- **`created_dirs: Vec<PathBuf>`**: Tracks every directory created during `init`
- **`created_files: Vec<PathBuf>`**: Tracks every file created during `init`
- **`print_summary()`**: Now enumerates each created directory and file by path
  - Opens with `✓ Site initialized at <path>/`
  - Shows `cd <path>` as the first next step

### Changed

- **`BuildReport::print_summary()`** ([`generator/src/build/report.rs`](generator/src/build/report.rs)):
  - Header now includes build status (`✓ Build complete` / `⚠ Build completed with warnings`) and duration
  - All stat labels use a fixed-width column for consistent alignment
  - Warnings shown in a separate section below the separator

- **`generator/src/bin/main.rs`**: Refactored `run_build` to load config first so `--output` can be applied before cleaning

- **`generator/src/init/scaffold.rs`**: All file/directory creation helpers now push to `InitReport.created_dirs` and `InitReport.created_files`

## [0.1.16] - 2026-03-19

### Changed

- **Documentation and project cleanup**
  - Removed placeholder `content/pages/home.md` and `content/pages/about.md` (superseded by the `init` scaffolding workflow)
  - Removed `styles/styles.scss` (workspace-root stylesheet replaced by per-site `styles/main.scss`)
  - Updated `docs/src/getting-started.md` to reflect current build workflow
  - Removed `plans/cli-improvements.md` after the plan was implemented in 0.1.17

## [0.1.15] - 2026-03-19

### Added

- **GitHub Actions CI/CD** — restored and corrected workflow files
  - `.github/workflows/doc.yml`: Deploy mdBook documentation
  - `.github/workflows/security.yml`: `cargo audit` dependency security scan
  - Fixed typo in directory name from earlier attempt (`.github/worflows/` → `.github/workflows/`)
  - Added `target/` to `.gitignore`

## [0.1.14] - 2026-03-18

### Fixed

- **Static file scaffolding** (`generator/src/init/scaffold.rs`):
  - `create_static_files()` now generates both `static/scripts.js` and an embedded minimal `static/favicon.png` (1×1 transparent PNG bytes, no external dependencies)
  - Previously these files were not created during `taxus init`, leaving the base template with a broken favicon and missing scripts reference
  - Integration test `test_scaffold_creates_static_files` added to cover both files

- **Removed workspace-level static assets**:
  - `static/favicon.png` and `static/scripts.js` deleted from the workspace root
  - These files were leftover from the pre-scaffolding era; they are now generated per-site by `taxus init`

## [0.1.13] - 2026-03-18

### Fixed

- **Template loading precedence** (`generator/src/templates/renderer.rs`):
  - Base templates (those without `{% extends %}`) are now sorted and registered before child templates
  - Previously, Tera could fail to find a parent template if a child was registered first
  - Fix: collect all `.html` files, sort by whether they contain `{% extends %}`, then `add_raw_template` in order

- **Static asset path in build pipeline** (`generator/src/assets/static_files.rs`):
  - Static files are now correctly copied with proper source/destination path handling
  - Previously, files could end up with incorrect relative paths in `dist/static/`

- **Year in `NowContext`** (`generator/src/templates/context.rs`):
  - `NowContext` struct added with `year: i32` field populated via `chrono::Utc::now().year()`
  - `{{ now.year }}` is now available in all Tera templates (used in `base.html` copyright footer)

- **Documentation test fixes** — all `///` doc examples updated to compile against the current library API

### Changed

- **`TeraRenderer::from_dir()`**: Switched from `Tera::new("glob")` to manual `WalkDir` + `add_raw_template` approach for more reliable cross-platform template discovery

## [0.1.12] - 2026-03-18

### Fixed

- **`base.html` template year field** (`generator/src/init/templates.rs`):
  - `{{ year }}` corrected to `{{ now.year }}` to match the `NowContext` variable name

- **SCSS processor include paths** (`generator/src/assets/styles.rs`):
  - `ScssProcessor::with_include_paths()` now correctly propagates paths to `grass::Options`
  - Processing now walks the styles directory and compiles all top-level `.scss` files (those not starting with `_`)

## [0.1.11] - 2026-03-18

### Added

- **GitHub Actions CI/CD** (initial attempt)
  - `.github/worflows/general.yml`: Build + test on push
  - `.github/worflows/security.yml`: `cargo audit`
  - `.github/worflows/docs.yml`: mdBook documentation deployment
  - Note: directory misspelling (`worflows`) caused workflows not to trigger; corrected in 0.1.15

- **`.gitignore` updates**: Added `test-site/` to prevent scaffolded test sites from being committed

## [0.1.8] through ## [0.1.10]

> These versions covered the integration of the init command with the full build pipeline — verifying the end-to-end flow from `taxus init` through `taxus build` to a working static site. Bug fixes were iterative; see individual commits `355fad7`, `666e650`, `5e93e5b` in the git history.

## [0.1.7] - 2026-03-17

### Added

#### Init Command for Site Scaffolding

- **Init Module Structure**: Created initialization module for scaffolding new sites
  - `generator/src/init/mod.rs`: Init module with public API re-exports
  - `generator/src/init/scaffold.rs`: `InitScaffolder` implementation
  - `generator/src/init/templates.rs`: Default template content

- **InitOptions Struct**: Configuration for site initialization
  - `name`: Site name (used in configuration and templates)
  - `base_url`: Base URL for the site
  - `force`: Force initialization in non-empty directories
  - `validate()`: Validate options before scaffolding

- **InitScaffolder Struct**: Main entry point for creating new sites
  - `new()`: Create scaffolder with options
  - `scaffold()`: Create directory structure and files
  - Creates: content/, templates/, static/, styles/ directories
  - Generates: site.toml, \_index.md, base.html, page.html, section.html, main.scss

- **InitReport Struct**: Statistics and results from initialization
  - `directories_created`: Count of directories created
  - `files_created`: Count of files created
  - `print_summary()`: Print initialization summary to stdout

- **Error Types**: Init-specific error handling
  - `InitError::DirectoryNotEmpty`: Directory is not empty
  - `InitError::DirectoryCreation`: Failed to create directory
  - `InitError::FileWrite`: Failed to write file
  - `InitError::Cancelled`: User cancelled the operation
  - `InitError::InvalidName`: Invalid site name
  - `InitError::InvalidBaseUrl`: Invalid base URL

- **CLI Subcommands**: Refactored binary with subcommand structure
  - `taxus init [path]`: Initialize a new site
  - `taxus init --name "My Site"`: Set site name
  - `taxus init --base-url "https://example.com"`: Set base URL
  - `taxus init --force`: Force initialization in non-empty directory
  - `taxus build`: Build the static site (moved to subcommand)

- **User Prompt**: Interactive confirmation for non-empty directories
  - Prompts user before initializing in non-empty directory
  - Simple stdin reading for y/N confirmation

- **Testing Infrastructure**: Comprehensive test coverage
  - 14 unit tests for InitOptions validation
  - 12 unit tests for InitScaffolder methods
  - 7 unit tests for InitError types
  - 14 integration tests for full scaffolding workflow

### Changed

- **generator/src/lib.rs**: Added init module and re-exports
  - Re-exports: `InitOptions`, `InitScaffolder`, `InitReport`, `InitError`, `DefaultTemplates`

- **generator/src/error.rs**: Added `InitError` type
  - Added `Init` variant to `GeneratorError`
  - Added 7 unit tests for init error types

- **generator/src/bin/main.rs**: Refactored to use subcommands
  - `Build` subcommand with existing options
  - `Init` subcommand with new options

- **README.md**: Updated documentation
  - Added init command usage examples
  - Added site initialization section
  - Updated build command to use subcommand syntax

## [0.1.6] - 2026-03-17

### Added

#### Generator Library Refactor (Phase 6: Build System)

- **Build Module Structure**: Created build orchestration module for the generator
  - `generator/src/build/mod.rs`: Build module with public API re-exports
  - `generator/src/build/builder.rs`: `SiteBuilder` implementation
  - `generator/src/build/pipeline.rs`: Build pipeline stage functions
  - `generator/src/build/report.rs`: `BuildReport` for statistics and output

- **SiteBuilder Struct**: Main entry point for building static sites
  - `from_dir()`: Create builder from directory containing site.toml
  - `new()`: Create builder from existing SiteConfig
  - `dry_run()`: Enable dry-run mode (no files written)
  - `verbose()`: Enable verbose output
  - `include_drafts()`: Include draft pages in build
  - `build()`: Execute the full build pipeline
  - `clean()`: Clean the output directory

- **BuildReport Struct**: Statistics and results from a build
  - `pages_rendered`: Count of rendered pages
  - `sections_rendered`: Count of rendered sections
  - `drafts_skipped`: Count of skipped drafts
  - `assets`: Asset processing report
  - `duration`: Build duration
  - `warnings`: List of warnings generated
  - `total_files()`: Total files generated
  - `has_warnings()`: Check for warnings
  - `print_summary()`: Print build summary to stdout

- **Build Pipeline Stages**: Individual functions for each build stage
  - `load_config()`: Load configuration from directory
  - `discover_routes()`: Discover routes from content directory
  - `load_templates()`: Load templates from directory
  - `process_content()`: Process content files into HTML
  - `render_pages()`: Render pages with templates
  - `process_assets()`: Process SCSS and static files
  - `write_output()`: Write rendered pages to output

- **Error Types**: Build-specific error handling
  - `BuildError::NoContent`: No content found to build
  - `BuildError::OutputDirCreation`: Failed to create output directory
  - `BuildError::PageRenderFailed`: Page rendering failed
  - `BuildError::ContentProcessing`: Content processing failed
  - `BuildError::AssetProcessing`: Asset processing failed
  - `BuildError::RouteDiscovery`: Route discovery failed

- **CLI with clap**: Refactored binary with argument parsing
  - `--dir`: Directory containing site.toml (default: ".")
  - `--verbose`: Enable verbose output
  - `--include-drafts`: Include draft pages in build
  - `--dry-run`: Dry run mode (no files written)
  - `--clean`: Clean output directory before build

- **Testing Infrastructure**: Comprehensive test coverage
  - 10 unit tests for BuildReport methods
  - 6 unit tests for SiteBuilder configuration
  - 4 unit tests for pipeline markdown processing
  - 10 unit tests for BuildError types

### Changed

- **generator/src/lib.rs**: Added build module and re-exports
  - Re-exports: `SiteBuilder`, `BuildReport`, `BuildError`

- **generator/src/error.rs**: Added `BuildError` type
  - Added `Build` variant to `GeneratorError`
  - Added 10 unit tests for build error types

- **generator/Cargo.toml**: Added clap dependency
  - `clap = { version = "4.5", features = ["derive"] }`

- **generator/src/bin/main.rs**: Complete refactor
  - Replaced monolithic implementation with thin CLI wrapper
  - Uses `SiteBuilder` for build orchestration
  - Added clap for argument parsing

- **generator/src/assets/mod.rs**: Added Clone derive to AssetReport

### Test Coverage

- Unit tests: 179 tests (26 new for build module)
- Integration tests: 59 tests (unchanged)
- Total: 238 tests (179 unit + 59 integration)

## [0.1.5] - 2026-03-17

### Added

#### Generator Library Refactor (Phase 3: Route System)

- **Route Module Structure**: Created route discovery and management module for the generator
  - `generator/src/routes/mod.rs`: Route module with public API re-exports
  - `generator/src/routes/registry.rs`: `RouteKind`, `RouteInfo`, and `RouteRegistry` types
  - `generator/src/routes/discovery.rs`: `RouteDiscovery` implementation

- **RouteKind Enum**: Type distinguishing between page and section routes
  - `Page`: Regular content pages (e.g., `/about/`)
  - `Section`: Section index pages (e.g., `/blog/`)
  - Helper methods: `is_page()`, `is_section()`

- **RouteInfo Struct**: Information about a single route
  - `path`: URL path (e.g., `/about/`)
  - `content_file`: Source file path relative to content directory
  - `output_file`: Output file path relative to output directory
  - `kind`: RouteKind (Page or Section)
  - Path validation ensuring proper `/` prefix and trailing slash

- **RouteRegistry Struct**: HashMap-based storage for all routes
  - `register()`: Add route with duplicate detection
  - `get()`: Retrieve route by path
  - `contains()`: Check if route exists
  - `len()`, `is_empty()`: Count methods
  - `iter()`: Iterate over all routes
  - `pages()`: Iterator over page routes only
  - `sections()`: Iterator over section routes only
  - `generate_rust_manifest()`: Generate client router code (stub for future use)

- **RouteDiscovery Struct**: Discovers routes from content directory
  - `discover()`: Walk content directory and create routes from `.md` files
  - `discover_from_source()`: Discover routes using `ContentSource` trait
  - Automatic `_index.md` detection for section routes
  - Path conversion: `about.md` → `/about/` → `about/index.html`

- **Error Types**: Route-specific error handling
  - `RouteError::NotFound`: Route not found
  - `RouteError::Duplicate`: Duplicate route detected
  - `RouteError::InvalidPath`: Invalid route path format
  - `RouteError::DiscoveryFailed`: Content discovery failed

- **Testing Infrastructure**: Comprehensive test coverage
  - 28 unit tests for route types (registry and discovery)
  - 14 integration tests for route discovery scenarios
  - Tests using existing content fixtures

### Changed

- **generator/src/lib.rs**: Added routes module and re-exports
  - Re-exports: `RouteDiscovery`, `RouteInfo`, `RouteKind`, `RouteRegistry`, `RouteError`

- **generator/src/error.rs**: Added `RouteError` type
  - Added `Route` variant to `GeneratorError`
  - Added 5 unit tests for route error types

- **docs/src/api-reference.md**: Updated with route module documentation
  - Added `RouteKind`, `RouteInfo`, `RouteRegistry` documentation
  - Added `RouteDiscovery` documentation
  - Added route discovery examples

- **README.md**: Updated with route system features
  - Added route discovery to features list
  - Added route registry usage examples

### Test Coverage

- Unit tests: 152 tests (28 new for routes)
- Integration tests: 14 new tests for route discovery
- Total: 211 tests (152 unit + 59 integration)

## [0.1.4] - 2026-03-17

### Added

#### Generator Library Refactor (Phase 5: Asset Processing)

- **Asset Module Structure**: Created asset processing module for the generator
  - `generator/src/assets/mod.rs`: Asset module with `AssetProcessor` trait and `AssetReport`
  - `generator/src/assets/styles.rs`: `ScssProcessor` for compiling SCSS/SASS to CSS
  - `generator/src/assets/static_files.rs`: `StaticCopier` for copying static files

- **AssetProcessor Trait**: Abstraction for asset processing backends
  - `process`: Process assets from source to destination
  - `handles`: Check if processor handles a given file type
  - `name`: Get processor name for logging

- **ScssProcessor Implementation**: SCSS/SASS compilation using grass crate
  - Compile SCSS to CSS with variable resolution
  - Support for `@import` with include paths
  - Optional minification (compressed output style)
  - Automatic `.scss` → `.css` extension change

- **StaticCopier Implementation**: Static file copying
  - Copy files preserving directory structure
  - Exclusion patterns (glob-style: `*.scss`, `**/*.scss`)
  - Binary file support
  - Nested directory handling

- **AssetReport**: Processing statistics and error collection
  - `files_processed`: Count of successfully processed files
  - `files_skipped`: Count of skipped files (excluded)
  - `errors`: List of error messages
  - `merge`: Combine reports from multiple processors

- **Error Types**: Asset-specific error handling
  - `AssetError::NotFound`: Asset file not found
  - `AssetError::Scss`: SCSS compilation error
  - `AssetError::Io`: I/O errors with path context
  - `AssetError::CopyFailed`: File copy failure

- **Testing Infrastructure**: Comprehensive test coverage
  - 21 unit tests for asset processing
  - 14 integration tests for asset processing scenarios
  - Test fixtures for asset site with SCSS and static files

### Changed

- **generator/src/lib.rs**: Added assets module and re-exports
  - Re-exports: `AssetProcessor`, `AssetReport`, `ScssProcessor`, `StaticCopier`, `AssetError`

- **generator/src/error.rs**: Added `AssetError` type
  - Added `Asset` variant to `GeneratorError`
  - Added 5 unit tests for asset error types

- **docs/src/api-reference.md**: Updated with asset module documentation
  - Added `AssetProcessor`, `ScssProcessor`, `StaticCopier` documentation
  - Added `AssetReport` documentation
  - Added asset processing examples

- **README.md**: Updated with asset processing features
  - Added asset processing to features list
  - Added SCSS compilation examples

### Test Coverage

- Unit tests: 108 tests (21 new for assets)
- Integration tests: 14 new tests for asset processing
- Total: 153 tests (108 unit + 45 integration)

## [0.1.3] - 2026-03-17

### Added

#### Generator Library Refactor (Phase 4: Template System)

- **Template Module Structure**: Created template rendering module for the generator
  - `generator/src/templates/mod.rs`: Template module with public API re-exports
  - `generator/src/templates/context.rs`: Context types for template rendering
  - `generator/src/templates/renderer.rs`: `TemplateRenderer` trait and `TeraRenderer` implementation

- **Template Context Types**: Strongly-typed context for template rendering
  - `TemplateContext`: Main context container with builder pattern methods
  - `PageContext`: Page-specific variables (title, description, path, content, date, draft)
  - `SectionContext`: Section-specific variables (title, path, pages list)
  - `SiteContext`: Site-wide configuration (name, base_url, description, author)
  - `extra`: HashMap for custom variables from frontmatter

- **TemplateRenderer Trait**: Abstraction for template backends
  - `render`: Render template with context
  - `register_template`: Add template from string
  - `has_template`: Check template existence
  - `load_templates`: Load templates from directory

- **TeraRenderer Implementation**: Tera-based template rendering
  - Template loading from directories (`**/*.html` glob)
  - Template registration from strings
  - Template inheritance (`{% extends "base.html" %}`)
  - Blocks, loops, and conditionals
  - Filters including `safe` for unescaped HTML
  - Context serialization for Tera

- **Error Types**: Template-specific error handling
  - `TemplateError::NotFound`: Template not found
  - `TemplateError::Render`: Rendering failed
  - `TemplateError::Syntax`: Invalid template syntax
  - `TemplateError::Io`: I/O errors with path context
  - `TemplateError::DirNotFound`: Template directory missing

- **Testing Infrastructure**: Comprehensive test coverage
  - 74 unit tests for error types, context serialization, and template rendering
  - 16 integration tests for template rendering scenarios
  - Test fixtures for template site with base, page, and section templates

- **Dependencies**: Added new dependencies
  - `tera = "1.20"` for template rendering
  - `serde_json = "1.0"` for JSON serialization

### Changed

- **generator/src/lib.rs**: Added templates module and re-exports
  - Re-exports: `TemplateContext`, `PageContext`, `SectionContext`, `SiteContext`, `TemplateRenderer`, `TeraRenderer`, `TemplateError`

- **generator/src/error.rs**: Added `TemplateError` type
  - Added `Template` variant to `GeneratorError`
  - Added 5 unit tests for template error types

- **docs/src/api-reference.md**: Updated with template module documentation
  - Added `TemplateRenderer`, `TeraRenderer` documentation
  - Added context types documentation
  - Added template usage examples

- **README.md**: Updated with template system features
  - Added template system to features list
  - Added template rendering examples

### Test Coverage

- Unit tests: 74 tests covering error types, context serialization, and template rendering
- Integration tests: 16 tests for template rendering scenarios
- Total: 105 tests (74 unit + 31 integration)

## [0.1.2] - 2026-03-16

### Added

#### Generator Library Refactor (Phase 2: Content System)

- **Content Module Structure**: Created content parsing module for the generator
  - `generator/src/content/mod.rs`: Content module with `ContentSource` trait and `FilesystemContentSource`
  - `generator/src/content/frontmatter.rs`: `Frontmatter` type for TOML metadata parsing
  - `generator/src/content/page.rs`: `Page` type for individual content files
  - `generator/src/content/section.rs`: `Section` type for content collections (e.g., blogs)

- **Frontmatter Parsing**: TOML metadata support between `+++` markers
  - `title`: Page title (optional, defaults to empty)
  - `description`: Page description for SEO
  - `date`: Publication date (chrono::NaiveDate) for sorting
  - `template`: Template override (defaults to "page.html")
  - `draft`: Draft status (defaults to false)
  - `extra`: Custom metadata table

- **Page Type**: Individual content file parsing
  - `from_file`: Load page from Markdown file
  - `from_str`: Parse page from string
  - `template()`: Get template name
  - `is_draft()`: Check draft status
  - URL path generation from filename

- **Section Type**: Content collections with multiple pages
  - `from_dir`: Load section from directory
  - `add_page`: Add pages to section
  - `sort_by_date`: Sort pages by date (newest first)
  - Support for `_index.md` section index files

- **ContentSource Trait**: Abstraction for loading content
  - `load`: Load content from path
  - `exists`: Check if content exists
  - `list`: List all content files
  - `FilesystemContentSource`: Default filesystem implementation
  - `MockContentSource`: Test-only mock implementation

- **Error Types**: Content-specific error handling
  - `ContentError::NotFound`: Content file not found
  - `ContentError::InvalidFrontmatter`: TOML parsing errors
  - `ContentError::UnclosedFrontmatter`: Missing closing `+++` marker
  - `ContentError::Io`: I/O errors with path context
  - `ContentError::MissingField`: Required field missing
  - `ContentError::InvalidPath`: Invalid content path

- **Testing Infrastructure**: Comprehensive test coverage
  - 43 unit tests for content types and error handling
  - 9 integration tests for content loading
  - 8 doc tests for code examples
  - Test fixtures for content site with pages and blog section

- **Dependencies**: Added new dependencies
  - `chrono = "0.4"` with serde feature for date handling
  - `walkdir = "2.5"` for recursive content discovery

### Changed

- **generator/src/lib.rs**: Added content module and re-exports
  - Re-exports: `ContentSource`, `FilesystemContentSource`, `Frontmatter`, `Page`, `Section`, `ContentError`

- **generator/src/error.rs**: Added `ContentError` type
  - Added `Content` variant to `GeneratorError`
  - Added `UnclosedFrontmatter` variant for better error messages

- **docs/src/api-reference.md**: Updated with content module documentation
  - Added `Frontmatter`, `Page`, `Section`, `ContentSource` documentation
  - Added usage examples for content loading
  - Updated error handling examples

- **docs/src/content.md**: Updated with frontmatter and content API documentation
  - Documented all frontmatter fields
  - Added examples for pages, sections, and blog posts
  - Added content API usage examples

- **README.md**: Updated with content system features
  - Added content system to features list
  - Added content loading examples
  - Added frontmatter format documentation

### Test Coverage

- Unit tests: 43 tests covering content types, frontmatter parsing, and error handling
- Integration tests: 9 tests for content loading from filesystem
- Doc tests: 8 tests for code examples in documentation

## [0.1.1] - 2026-03-16

### Added

#### Generator Library Refactor (Phase 1)

- **Library Module Structure**: Created proper library module structure for the generator
  - `generator/src/lib.rs`: Library entry point with public API re-exports
  - `generator/src/error.rs`: Error types using `thiserror` for idiomatic error handling
  - `generator/src/config.rs`: Configuration types and loading functionality

- **Error Handling**: Comprehensive error type hierarchy
  - `GeneratorError`: Main error type for the library
  - `ConfigError`: Configuration-specific errors (NotFound, Invalid, Parse, MissingField)
  - `Result<T>`: Convenient result alias for generator operations

- **Configuration Types**: Strongly-typed configuration for site settings
  - `SiteConfig`: Main configuration type with `from_file`, `from_dir`, `new`, and `validate` methods
  - `SiteMeta`: Site metadata (name, base_url, description, author)
  - `BuildConfig`: Build settings with sensible defaults (content_dir, output_dir, etc.)

- **Testing Infrastructure**: Comprehensive test coverage
  - 13 unit tests for error types and configuration
  - 6 integration tests for configuration loading
  - 3 doc tests for code examples
  - Test fixtures for minimal and full site configurations

- **Documentation**: mdbook-based documentation in `docs/` directory
  - Introduction and getting started guides
  - Project structure and configuration documentation
  - Generator library API reference
  - Content, templates, and styling guides
  - Development workflow documentation

### Changed

- **generator/Cargo.toml**: Added `[lib]` section and new dependencies
  - Added `thiserror = "2.0"` for error handling
  - Added `tempfile = "3.10"` for test fixtures
  - Added `features = ["derive"]` to serde dependency

- **README.md**: Updated to reflect library usage
  - Added generator library section with usage example
  - Added configuration documentation
  - Updated project structure to show new library files
  - Updated workspace crates description

### Test Coverage

- Unit tests: 13 tests covering error types and configuration parsing
- Integration tests: 6 tests for configuration loading from files
- Doc tests: 3 tests for code examples in documentation

## [0.1.0] - 2026-03-15

### Added

- Initial project structure with Yew SSG (Static Site Generator) setup
- Workspace configuration with three crates: `client`, `common`, and `generator`
- Basic components for page rendering:
  - Home page component
  - About page component
  - Layout component
  - Page component
- Static site generator binary for building the site
- Content management with markdown pages for home and about
- Static assets including favicon and scripts
- SCSS styling support
- HTML template for site generation
- Project documentation (README.md)
- License file
- Git ignore configuration

[0.1.0]: https://github.com/crustyrustacean/taxus/releases/tag/v0.1.0
