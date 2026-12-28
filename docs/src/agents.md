# Driving Taxus with an Agent

Taxus is designed to work cleanly with AI coding agents (Claude Code, Cursor,
Codex, and similar harnesses). A Taxus site is plain Markdown with TOML
frontmatter, Tera HTML templates, SCSS, optional TypeScript assets, and a
single `site.toml` configuration file. Every verification and build step can
emit structured JSON with file paths and positions, so an agent can edit,
validate, and fix without scraping terminal formatting.

## Starting a Site (`AGENTS.md` Scaffold)

Running `taxus init` writes an `AGENTS.md` file at the site root automatically:

```bash
taxus init my-site --name "My Site" --base-url "https://example.com"
```

The scaffolded `AGENTS.md` explains the directory layout, the edit/check/build
loop, frontmatter conventions, shortcodes, and common gotchas to any agent that
opens the repository.

- **Adapts to scaffold options**: `--no-islands` omits islands and search
  guidance; `--typescript` documents `scripts/` and `tsconfig.json`.
- **Non-destructive**: an existing `AGENTS.md` is never overwritten.
- **Opt-out**: pass `--no-agents` to omit `AGENTS.md`.

## The Edit → Check → Build → Fix Loop

A reliable agent workflow separates read-only validation from writing `dist/`:

1. **Inspect existing routes (optional)**

   ```bash
   taxus routes
   ```

   Lists the routes derived from `content/` without writing output.

2. **Edit source files**

   Prefer editing Markdown in `content/`, templates in `templates/`, styles in
   `styles/`, and scripts in `scripts/`. Never hand-edit `dist/` (or your
   configured `output_dir`) — every `taxus build` replaces it transactionally.

3. **Validate read-only with `taxus check`**

   ```bash
   taxus check --links --output json
   ```

   `taxus check` validates `site.toml`, parses frontmatter across all content
   files, builds the Site Tree, expands shortcodes, renders every page and
   section in memory, and checks `@/` and root-relative internal links against
   the exact set of valid URLs — all without creating or modifying `dist/`.
   Pass `--links=all` when you also want to probe external `http://` and
   `https://` URLs (controlled by `--timeout <SECONDS>`).

   - **Exit code `0`**: `ok: true` and zero error findings.
   - **Exit code `1`**: `ok: false` with one or more structured findings.

   Example JSON output:

   ```json
   {
     "ok": false,
     "files_checked": 5,
     "error_count": 1,
     "warning_count": 0,
     "duration_ms": 14,
     "findings": [
       {
         "severity": "error",
         "code": "broken_link",
         "file": "content/blog/post.md",
         "line": 12,
         "column": 15,
         "message": "Broken internal link: /blog/missing/"
       }
     ]
   }
   ```

   See [Site Validation (`taxus check`)](./check.md) for the full schema and
   finding codes (`config`, `frontmatter`, `route`, `content`, `shortcode`,
   `template`, `broken_link`, `broken_external_link`).

4. **Build with a machine-readable report**

   ```bash
   taxus build --report json
   ```

   `--report json` prints the `BuildReport` JSON object to `stdout` and sends
   diagnostic logs to `stderr` (add `--quiet` to suppress logs, or
   `--report-file <PATH>` to write the report to disk). It composes with
   `--dry-run` when you want full pipeline counts and timings without writing
   `dist/`.

   Key fields in the build report: `pages_rendered`, `sections_rendered`,
   `drafts_skipped`, `sitemap_urls`, `assets`, `duration_ms`, `warnings`,
   `output_dir`, and per-stage `stages` timings. See
   [CLI Reference](./cli.md#json-report-schema) for the complete schema.

5. **Fix and re-run**

   Address any findings or warnings, re-run `taxus check --links --output json`,
   and finish with `taxus build --report json` until exit code `0`.

## Live Iteration (`taxus serve`)

When iterating visually alongside a browser or human reviewer, run:

```bash
taxus serve
```

`taxus serve` watches the configured `[build]` source directories (along with
`site.toml`, and `scripts/` + `tsconfig.json` when `[typescript].enabled = true`),
rebuilds automatically on change, and triggers live reload over WebSocket. See
[Development Server](./serve.md) for port, host, and draft options.

## Error Format and Common Gotchas

In text mode, `taxus check` reports each finding as:

```text
error[<code>] <file>:<line>:<column>: <message>
```

Keep these rules in mind when automating edits:

- **Shortcodes vs. literal braces**: `{{ name(args) }}` in Markdown content is
  expanded as a shortcode. An unknown shortcode name *with* parentheses fails
  the build (`TemplateError ; UnknownShortcode`), while `{{ ... }}` without
  parentheses stays literal.
- **Code block immunity**: template and shortcode syntax inside fenced code
  blocks or inline code spans is left untouched.
- **Drafts**: pages with `draft = true` are skipped by `taxus build` and
  `taxus check` unless `--include-drafts` is passed. If a newly created page
  does not appear in routes or output, check its `draft` frontmatter field.
- **Membership-based link checks**: `--links` checks against the exact set of
  routes, pagination pages, taxonomy pages, aliases, static files, compiled
  styles, and co-located assets — not URL prefixes.

## Extension Points for Agents

When a task goes beyond plain Markdown prose, Taxus provides three structured
extension points:

- **Shortcodes** ([Shortcodes](./shortcodes.md)): Built-in `image`, `youtube`,
  and `island` shortcodes plus custom Tera templates under `shortcodes/*.html`.
  Use shortcodes to keep reusable HTML components out of raw Markdown.
- **WebAssembly Islands** ([Islands Architecture](./islands.md)): Mount
  interactive Yew/WASM components (such as `SearchBox`, `Counter`,
  `ThemeToggle`, and `CodeCopy`) via `{{ island(component="...") }}` in
  Markdown or `{{ island(component="...") | safe }}` in Tera templates — no
  manual hydration boilerplate required.
- **TypeScript Assets** ([TypeScript Assets](./typescript.md)): For lightweight
  client-side behavior, place `.ts` files in `scripts/` with
  `[typescript].enabled = true` in `site.toml`.

## Machine-Readable Documentation (`llms.txt`)

Agents discovering Taxus from the web can fetch the index at
[`https://get-taxus.org/llms.txt`](https://get-taxus.org/llms.txt). Every
chapter in this book is also published as raw Markdown at
`https://crustyrustacean.github.io/taxus/<page>.md` (for example,
`https://crustyrustacean.github.io/taxus/agents.md` and
`https://crustyrustacean.github.io/taxus/check.md`).
