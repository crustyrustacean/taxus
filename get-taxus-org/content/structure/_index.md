+++
title = "Structure"
description = "Organize a Taxus site with a content directory, Tera templates, sections, pages, and taxonomies — how the Taxus static site generator structures a website."
+++

## Template Power

### Sensible but Flexible

Taxus sites are built with [Tera](https://keats.github.io/tera) templates. Sensible defaults are provided: `base.html`, `section.html`, and `page.html`. Override them with your own, or specify custom templates per-page in frontmatter.

### Variables

Frontmatter content becomes variables injected into templates. Site configuration from `site.toml` is also available:

```tera
<h1>{{ page.title }}</h1>
<p>{{ site.description }}</p>
```

### Partials

Create reusable template components in `templates/partials/`. Reference them with standard Tera syntax:

```tera
{% include "partials/nav.html" %}
```

### Tera Syntax

The full Tera syntax is available—inheritance with `{% extends %}` and `{% block %}`, loops, conditionals, filters, and functions. Build templates as you see fit.

### Site Tree, Taxonomies & Feeds

Taxus parses `content/` into a Site Tree in memory and derives every URL, section listing, taxonomy page (`tags`, `categories`, `series`), pagination slice, RSS/Atom feed, and `sitemap.xml` from it. Run `taxus routes` at any time to inspect the full route list, and `taxus build --dry-run` to validate without writing output.

New sites also include an `AGENTS.md` describing the layout, build loop, and rules so coding agents can work safely alongside you.

### Documentation

For complete template reference, see the [Templates documentation](https://crustyrustacean.github.io/taxus/templates.html).
