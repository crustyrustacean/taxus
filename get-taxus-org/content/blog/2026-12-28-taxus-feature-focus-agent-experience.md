+++
title = "Taxus Feature Focus: Built for AI Coding Agents"
date = 2026-12-28
description = "A first-class tool surface for AI coding agents maintaining Taxus sites: adaptive AGENTS.md scaffolding, read-only taxus check with JSON findings, taxus build --report json, and llms.txt."
tags = ["rust", "ssg", "agents", "cli"]
categories = ["features"]
series = "Feature Focus"
+++

Static sites are increasingly created and maintained by AI coding agents alongside their human authors. A Taxus site already has the right raw ingredients for an agent — plain Markdown with TOML frontmatter, Tera templates, one `site.toml` config file, and deterministic output — but until recently an arriving agent still had to guess the workflow and scrape human-formatted terminal logs.

Taxus now ships a complete agent-experience surface across four capabilities: an adaptive `AGENTS.md` scaffold, read-only site validation with `taxus check`, machine-readable build reports with `taxus build --report json`, and an `llms.txt` index backed by raw Markdown documentation.

## 1. Adaptive `AGENTS.md` Scaffolding

Every major coding-agent harness looks for an `AGENTS.md` at the repository root. Running `taxus init` now writes one automatically:

```bash
taxus init my-site --name "My Site" --base-url "https://example.com"
```

The generated `AGENTS.md` explains the directory layout, frontmatter fields, shortcodes, common gotchas (such as `draft = true` pages being skipped by default), and the exact edit → check → build loop.

- **Adapts to your scaffold**: `--no-islands` omits islands and search guidance; `--typescript` documents `scripts/` and `tsconfig.json`.
- **Safe by default**: an existing `AGENTS.md` is never overwritten.
- **Opt-out**: pass `--no-agents` if you don't want one generated.

## 2. Read-Only Validation with `taxus check`

Previously, the only way to ask "is this site valid?" was to run a full `taxus build` and read its output. `taxus check` answers that question in memory without creating, modifying, or clearing `dist/`:

```bash
taxus check --links --output json
```

In a single pass, `taxus check` validates `site.toml`, parses frontmatter across every content file, builds the Site Tree, expands shortcodes, renders every page, section, taxonomy, and `404.html` in memory, and checks `@/` and root-relative internal links against the exact set of valid URLs (pass `--links=all` to also probe external `http://` and `https://` links with a configurable `--timeout`).

Internal link checking is **membership-based**, not prefix-based — a link to `/blog/missing/` fails even though `/blog/` exists. In fact, running `taxus check --links` against this very site (`get-taxus.org`) immediately caught two broken links in our earlier [Search Island](/blog/taxus-feature-focus-search-island/) post that had kept their `YYYY-MM-DD-` filename date prefixes instead of using the derived `/blog/<slug>/` routes.

With `--output json`, harnesses get a stable, structured payload on `stdout` and a clean exit code (`0` when `ok: true`, `1` when errors exist):

```json
{
  "ok": true,
  "files_checked": 15,
  "error_count": 0,
  "warning_count": 0,
  "duration_ms": 18,
  "findings": []
}
```

When something is wrong, each finding carries `severity`, `code` (`config`, `frontmatter`, `route`, `content`, `shortcode`, `template`, `broken_link`, or `broken_external_link`), `message`, and — where available — `file`, `line`, and `column`.

## 3. Machine-Readable Build Reports (`--report json`)

When an agent is ready to build, `taxus build --report json` emits the full `BuildReport` as JSON on `stdout` while routing diagnostic logs to `stderr` (or silencing them with `--quiet`):

```bash
taxus build --report json
```

It also accepts `--report-file <PATH>` and composes with `--dry-run`, giving agents and CI pipelines exact counts (`pages_rendered`, `sections_rendered`, `drafts_skipped`, `sitemap_urls`, `assets`), `warnings`, `output_dir`, total `duration_ms`, and per-stage timings across all 15 pipeline stages — without scraping terminal formatting.

## 4. `llms.txt`, Raw Markdown Docs, and a Driving Guide

Rendered HTML documentation books are convenient for humans and noisy for agents. Taxus now exposes a flat Markdown surface alongside the book:

- **[`get-taxus.org/llms.txt`](/llms.txt)**: a concise index of what Taxus is, its six CLI commands, and every documentation chapter with one-line descriptions.
- **Raw Markdown book pages**: every chapter in the mdBook is published as raw Markdown at `https://crustyrustacean.github.io/taxus/<page>.md` (for example, [`agents.md`](https://crustyrustacean.github.io/taxus/agents.md) and [`check.md`](https://crustyrustacean.github.io/taxus/check.md)).
- **[Driving Taxus with an Agent](https://crustyrustacean.github.io/taxus/agents.md)**: a dedicated book chapter walking through the full loop, JSON schemas, `taxus serve` live reload, and agent extension points ([shortcodes](/blog/taxus-feature-focus-shortcodes/), WASM islands, and TypeScript assets).

## Putting It Together

This post itself was added and verified using that exact loop: inspect routes with `taxus routes`, fix broken links and write content, validate read-only with `taxus check --links --output json`, and confirm the build with `taxus build --dry-run --report json`. No guesswork, no scraped logs, and a clean green exit code before a single file is deployed.

---

*This is part of the Feature Focus series, covering Taxus capabilities in depth. Previous entries: [Syntax Highlighting](/blog/taxus-feature-focus-syntax-highlighting/), [Hero Images](/blog/taxus-feature-focus-hero-images/), [Search Island](/blog/taxus-feature-focus-search-island/), and [Shortcodes](/blog/taxus-feature-focus-shortcodes/).*
