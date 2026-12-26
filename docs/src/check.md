# Site Validation (`taxus check`)

`taxus check` validates a site without writing anything to the output directory.
It is designed for fast edit → check → fix loops in CI pipelines and AI coding
agent harnesses.

```bash
taxus check [--dir <PATH>] [--links | --links=all] [--output text|json] [--include-drafts] [--timeout <SECONDS>]
```

## What It Checks

Every run inspects the site read-only — `dist/` (or your configured `output_dir`)
is never created, modified, or cleared:

1. **Configuration**: loads and validates `site.toml`.
2. **Frontmatter**: parses every `.md` file under `content/` and collects all
   TOML or schema errors in a single pass.
3. **Site Tree & routes**: builds the Site Tree and verifies route uniqueness
   and `[build].flatten` patterns.
4. **Templates & shortcodes**: loads `templates/` and `shortcodes/`, expands
   shortcodes in every document, and reports unknown or malformed shortcodes.
5. **Full template rendering**: renders every page, section (including
   pagination), taxonomy page, and `404.html` in memory.
6. **Internal `@/` links**: resolves every `@/path.md` link against the Site
   Tree's route registry.

## Link Checking (`--links` and `--links=all`)

Pass `--links` (or `--links=internal`) to additionally check root-relative
internal links in Markdown content (such as `/blog/my-post/` or
`/static/logo.png`).

Internal link validation is **membership-based**, not prefix-based: Taxus
computes the exact set of valid URLs from the Site Tree, pagination pages,
taxonomy pages, aliases, built-in outputs (`/sitemap.xml`, `/robots.txt`,
`/rss.xml`, `/atom.xml`, `/404.html`, `/search_index.bin`), static files,
compiled stylesheets, and co-located assets. A link to `/blog/missing/` fails
even when `/blog/` exists.

Pass `--links=all` to also probe external `http://` and `https://` links with a
per-request timeout (default `10` seconds, configurable with `--timeout`).
External URLs are deduplicated and checked with `HEAD` (falling back to `GET`
on `405`/`501`).

## Output Formats

By default `taxus check` prints human-readable findings to `stdout`:

```text
error[broken_link] content/blog/post.md:12:15: Broken internal link: /blog/missing/
✗ Check failed (1 error, 0 warnings, 5 files checked)
```

Pass `--output json` for a stable machine-readable report on `stdout`:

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

### JSON Schema

| Field | Type | Description |
|-------|------|-------------|
| `ok` | boolean | `true` when `error_count == 0` |
| `files_checked` | integer | Number of Markdown files inspected under `content/` |
| `error_count` | integer | Number of `error` findings |
| `warning_count` | integer | Number of `warning` findings |
| `duration_ms` | integer | Elapsed validation time in milliseconds |
| `findings` | array of object | Findings (`severity`, `code`, optional `file`, `line`, `column`, and `message`) |

### Finding Codes

| Code | Meaning |
|------|---------|
| `config` | `site.toml` failed to load or validate |
| `frontmatter` | Invalid TOML or frontmatter schema in a Markdown file |
| `route` | Site Tree construction or route collision error |
| `content` | No content files found |
| `shortcode` | Unknown, malformed, or failing shortcode |
| `template` | Tera template parse or render error |
| `broken_link` | Unresolved `@/path.md` or root-relative internal link |
| `broken_external_link` | External HTTP/HTTPS link returned an error or timed out (`--links=all`) |

## Exit Codes

- `0`: zero error findings (`ok: true`)
- `1`: one or more error findings (`ok: false`)
