// generator/src/init/manifest.rs
//
//! The scaffold manifest: the single list of what `taxus init` creates.
//!
//! # Overview
//!
//! Every scaffold file is named here exactly once. The scaffolder walks this
//! list to create files; `taxus init --help` walks the same list to describe
//! them. TypeScript starter files are conditional on `--typescript`. Nothing
//! else in the tree may name a scaffolded
//! file — that duplication is the drift this module exists to close
//! (#111). Adding a template is one row in [`TEMPLATES`]; the help text
//! follows automatically.
//!
//! File *contents* live beside this module as real files — under
//! `init/templates/` for Tera (with shared `taxonomy_index.html` and
//! `taxonomy_term.html` templates parameterized per taxonomy), `init/styles/`
//! for SCSS, `init/site.toml`, and `init/content/_index.md` — and are read with
//! `include_str!`. They are ordinary text files: lintable, syntax-highlighted,
//! and editable without touching Rust.
//!
//! # Placeholders
//!
//! Files that vary with [`InitOptions`](super::InitOptions) or taxonomy kind
//! carry `{{ placeholder }}` tokens in the file on disk, and their manifest
//! entries or renderers supply the replacement text. Disabled options remove
//! the token, so a `--no-islands` site receives no empty island markup at all.
//!
//! Substitution touches only the tokens a row declares. A template's own Tera
//! — `{{ site.name }}`, `{% for page in section.pages %}` — is left exactly as
//! written. That is what lets the files on disk be real Tera rather than
//! `format!` strings with every literal brace doubled.
//!
//! ```
//! use taxus_cli::init::manifest::{strip, substitute, Variants};
//!
//! // A claimed token is replaced with its variant's text...
//! let out = substitute("{{ island_demo }}", &Variants::ISLAND_DEMO);
//! assert!(out.contains("Counter"));
//!
//! // ...or removed outright. Either way the scaffold placeholder goes, while
//! // the template's own Tera is left exactly as written.
//! let out = strip(
//!     "<h1>{{ site.name }}</h1>{{ island_demo }}",
//!     &Variants::ISLAND_DEMO,
//! );
//! assert_eq!(out, "<h1>{{ site.name }}</h1>");
//!
//! ```

use std::borrow::Cow;

// ---------------------------------------------------------------------------
// Manifest
// ---------------------------------------------------------------------------

/// The text that replaces one named placeholder.
#[derive(Debug, Clone, Copy)]
pub struct Variant {
    /// The placeholder this supplies, without braces: `wasm_script`.
    pub placeholder: &'static str,
    /// The text written in its place, newlines included.
    pub text: &'static str,
}

/// The substitutions to apply to one scaffolded file.
///
/// A file's manifest row names the [`Variant`]s its placeholders resolve to.
/// [`Variants::NONE`] is the common case: a file with no placeholders, written
/// exactly as it is on disk.
#[derive(Debug, Clone, Copy)]
pub struct Variants(pub &'static [Variant]);

impl Variants {
    /// No placeholders: the file is written byte for byte as it is on disk.
    pub const NONE: Variants = Variants(&[]);

    /// `{{ wasm_script }}` in `base.html`: the WASM hydration bootstrap.
    ///
    /// The text carries its own leading and trailing newline, so the template
    /// can place the token mid-line and still produce well-formed markup.
    pub const WASM_SCRIPT: Variants = Variants(&[
        Variant {
            placeholder: "wasm_script",
            text: r#"
    <!-- WASM hydration client.
         client.js is a wasm-bindgen ES module; it must be loaded via
         `import init` inside a type="module" script, not via a plain src= tag. -->
    <script type="module">
        import init, * as bindings from '/wasm/client.js';
        const wasm = await init({ module_or_path: '/wasm/client_bg.wasm' });
        window.wasmBindings = bindings;
        bindings.hydrate_islands();
    </script>
"#,
        },
        Variant {
            placeholder: "javascript_script",
            text: r#"
    <script src="/static/scripts.js"></script>
"#,
        },
        Variant {
            placeholder: "typescript_script",
            text: r#"
    <script type="module" src="/static/ts/main.js"></script>
"#,
        },
    ]);

    /// `{{ island_demo }}` in `section.html`: a `Counter` island in a comment.
    pub const ISLAND_DEMO: Variants = Variants(&[Variant {
        placeholder: "island_demo",
        text: r#"
{# Place a Counter island on the page #}
{{ island(component="Counter", initial=3) | safe }}
"#,
    }]);

    /// `tags.html` taxonomy index substitutions into `taxonomy_index.html`.
    pub const TAGS_INDEX: Variants = Variants(&[
        Variant {
            placeholder: "taxonomy_heading",
            text: "Tags",
        },
        Variant {
            placeholder: "taxonomy_empty",
            text: "No tags yet.",
        },
    ]);

    /// `categories.html` taxonomy index substitutions into `taxonomy_index.html`.
    pub const CATEGORIES_INDEX: Variants = Variants(&[
        Variant {
            placeholder: "taxonomy_heading",
            text: "Categories",
        },
        Variant {
            placeholder: "taxonomy_empty",
            text: "No categories yet.",
        },
    ]);

    /// `series.html` taxonomy index substitutions into `taxonomy_index.html`.
    pub const SERIES_INDEX: Variants = Variants(&[
        Variant {
            placeholder: "taxonomy_heading",
            text: "Series",
        },
        Variant {
            placeholder: "taxonomy_empty",
            text: "No series yet.",
        },
    ]);

    /// `tags_term.html` substitutions into `taxonomy_term.html`.
    pub const TAGS_TERM: Variants = Variants(&[
        Variant {
            placeholder: "term_label",
            text: "Tag",
        },
        Variant {
            placeholder: "term_heading",
            text: "Tagged \"{{ extra.taxonomy.name }}\"",
        },
        Variant {
            placeholder: "list_tag",
            text: "ul",
        },
    ]);

    /// `categories_term.html` substitutions into `taxonomy_term.html`.
    pub const CATEGORIES_TERM: Variants = Variants(&[
        Variant {
            placeholder: "term_label",
            text: "Category",
        },
        Variant {
            placeholder: "term_heading",
            text: "Category: {{ extra.taxonomy.name }}",
        },
        Variant {
            placeholder: "list_tag",
            text: "ul",
        },
    ]);

    /// `series_term.html` substitutions into `taxonomy_term.html`.
    pub const SERIES_TERM: Variants = Variants(&[
        Variant {
            placeholder: "term_label",
            text: "Series",
        },
        Variant {
            placeholder: "term_heading",
            text: "Series: {{ extra.taxonomy.name }}",
        },
        Variant {
            placeholder: "list_tag",
            text: "ol",
        },
    ]);
}

/// One scaffolded template: what it is called, what it is for, and how it
/// varies.
pub struct Template {
    /// File name, relative to `templates/` in the new site.
    pub name: &'static str,
    /// One-line description, shown in `taxus init --help`.
    pub description: &'static str,
    /// The file's text, as written in `init/templates/`.
    pub contents: &'static str,
    /// Placeholders to resolve before writing.
    pub variants: Variants,
}

/// Every template `taxus init` writes, in write order.
///
/// This is the list. The scaffolder iterates it and the help text renders it;
/// neither keeps a copy.
pub const TEMPLATES: &[Template] = &[
    Template {
        name: "base.html",
        description: "base HTML layout",
        contents: include_str!("templates/base.html"),
        variants: Variants::WASM_SCRIPT,
    },
    Template {
        name: "page.html",
        description: "single-page template",
        contents: include_str!("templates/page.html"),
        variants: Variants::NONE,
    },
    Template {
        name: "section.html",
        description: "section/listing template",
        contents: include_str!("templates/section.html"),
        variants: Variants::ISLAND_DEMO,
    },
    Template {
        name: "404.html",
        description: "not-found page",
        contents: include_str!("templates/404.html"),
        variants: Variants::NONE,
    },
    Template {
        name: "tags.html",
        description: "tag index",
        contents: include_str!("templates/taxonomy_index.html"),
        variants: Variants::TAGS_INDEX,
    },
    Template {
        name: "categories.html",
        description: "category index",
        contents: include_str!("templates/taxonomy_index.html"),
        variants: Variants::CATEGORIES_INDEX,
    },
    Template {
        name: "series.html",
        description: "series index",
        contents: include_str!("templates/taxonomy_index.html"),
        variants: Variants::SERIES_INDEX,
    },
    Template {
        name: "tags_term.html",
        description: "single tag page",
        contents: include_str!("templates/taxonomy_term.html"),
        variants: Variants::TAGS_TERM,
    },
    Template {
        name: "categories_term.html",
        description: "single category page",
        contents: include_str!("templates/taxonomy_term.html"),
        variants: Variants::CATEGORIES_TERM,
    },
    Template {
        name: "series_term.html",
        description: "single series page",
        contents: include_str!("templates/taxonomy_term.html"),
        variants: Variants::SERIES_TERM,
    },
];

const SITE_CONFIG_TEMPLATE: &str = include_str!("site.toml");
const INDEX_CONTENT_TEMPLATE: &str = include_str!("content/_index.md");
const AGENTS_MD_TEMPLATE: &str = include_str!("AGENTS.md");

const ISLANDS_DISABLED_SETTING: &str =
    "\n# Plain Tera/Markdown site (--no-islands): no WASM hydration.\nislands = false";
const TYPESCRIPT_ENABLED_SETTING: &str = "\n\n[typescript]\n# Type-check and emit browser JavaScript with Taxus's bundled compiler.\nenabled = true";
const AGENTS_TYPESCRIPT_LAYOUT: &str = "\n- scripts/  TypeScript browser modules (compiled to dist/static/ts/)\n- tsconfig.json  TypeScript compiler configuration";
const AGENTS_ISLAND_SHORTCODE_RULE: &str = "; `island` mounts a Yew component";
const AGENTS_ISLANDS_SECTION: &str = "\n\n## Islands and search\n- Interactive islands (`Counter`, `SearchBox`) render to HTML at build time with `{{ island(component=\"...\") | safe }}` in templates (or `{{ island(...) }}` in content) and hydrate via `/wasm/client.js`\n- Full-text search builds a TF-IDF index (`dist/search_index.bin`) queried by the `SearchBox` island (set `search = false` under `[build]` in site.toml to disable it)";

/// Every directory the scaffold creates, as `(name, description)`.
pub const DIRECTORIES: &[(&str, &str)] = &[
    ("content", "Markdown content and co-located assets"),
    ("templates", "Tera templates"),
    ("static", "files copied verbatim into the output"),
    ("styles", "SCSS entrypoint and highlighting themes"),
];

/// The scaffolded files that are not templates, as
/// `(path relative to the site root, description)`.
///
/// The templates come from [`TEMPLATES`] instead, since they need their
/// contents and variants. Together the two lists are every file `taxus init`
/// writes.
pub const OTHER_FILES: &[(&str, &str)] = &[
    ("site.toml", "site configuration"),
    (
        "AGENTS.md",
        "instructions for AI agents (omitted with --no-agents)",
    ),
    ("content/_index.md", "home page content"),
    ("styles/main.scss", "starter stylesheet"),
    (
        "styles/_highlight-dark.scss",
        "dark syntax highlighting theme",
    ),
    (
        "styles/_highlight-light.scss",
        "light syntax highlighting theme",
    ),
    (
        "static/scripts.js",
        "JavaScript-mode script (omitted with --typescript)",
    ),
    ("static/favicon.png", "placeholder favicon"),
];

/// Files added only by `taxus init --typescript`.
pub const TYPESCRIPT_FILES: &[(&str, &str, &str)] = &[
    (
        "tsconfig.json",
        "TypeScript compiler config (only with --typescript)",
        include_str!("typescript/tsconfig.json"),
    ),
    (
        "scripts/main.ts",
        "TypeScript entrypoint (only with --typescript)",
        include_str!("typescript/main.ts"),
    ),
    (
        "scripts/greeting.ts",
        "TypeScript module example (only with --typescript)",
        include_str!("typescript/greeting.ts"),
    ),
];

/// Every file the scaffold writes, as `(path, description)` pairs, in help-text
/// order.
///
/// Paths are relative to the new site's root, so this doubles as the help
/// table: the `OTHER_FILES` rows already carry their prefix (`site.toml`,
/// `content/_index.md`, `static/scripts.js`), and the templates get theirs here
/// so every row reads as a real output path. `taxus init --help` renders this,
/// so the help and the scaffolder cannot drift apart (#111).
///
/// Returns owned paths because the prefix has to be concatenated; this is
/// called once to build a help string, so the allocation does not matter.
///
/// ```
/// let rows = taxus_cli::init::manifest::layout();
/// assert_eq!(rows[0].0, "site.toml");
/// assert!(rows.iter().any(|(path, _)| path == "templates/base.html"));
/// assert!(rows.iter().all(|(_, description)| !description.is_empty()));
/// ```
pub fn layout() -> Vec<(String, &'static str)> {
    let mut rows: Vec<(String, &'static str)> = OTHER_FILES
        .iter()
        .map(|(path, description)| ((*path).to_string(), *description))
        .collect();
    for template in TEMPLATES {
        rows.push((format!("templates/{}", template.name), template.description));
    }
    rows.extend(
        TYPESCRIPT_FILES
            .iter()
            .map(|(path, description, _)| ((*path).to_string(), *description)),
    );
    rows
}

// ---------------------------------------------------------------------------
// Resolution
// ---------------------------------------------------------------------------

/// A template's contents with its placeholders resolved for one scaffold.
///
/// `islands` decides what each placeholder gets: its [`Variant`] text when on,
/// nothing at all when off. The tokens are removed in both cases, so a
/// `--no-islands` site has no leftover `{{ … }}` for Tera to print literally.
///
/// Borrows when there is nothing to do, which is the case for two of the ten
/// templates (`page.html` and `404.html`) and for any template without variants.
pub fn resolve(template: &Template, islands: bool) -> Cow<'_, str> {
    resolve_with_typescript(template, islands, false)
}

/// Resolve the scaffold's optional placeholders (WASM, scripts, taxonomy).
pub fn resolve_with_typescript(
    template: &Template,
    islands: bool,
    typescript: bool,
) -> Cow<'_, str> {
    if template.variants.0.is_empty() {
        return Cow::Borrowed(template.contents);
    }

    let contents = rewrite_with(template.contents, |name| {
        let variant = template.variants.0.iter().find(|v| v.placeholder == name)?;
        Some(is_variant_enabled(name, islands, typescript).then_some(variant.text))
    });

    if contents == template.contents {
        Cow::Borrowed(template.contents)
    } else {
        Cow::Owned(contents)
    }
}

fn is_variant_enabled(placeholder: &str, islands: bool, typescript: bool) -> bool {
    match placeholder {
        "taxonomy_heading" | "taxonomy_empty" | "term_label" | "term_heading" | "list_tag" => true,
        "wasm_script" => islands,
        "javascript_script" => !typescript,
        "typescript_script" => typescript,
        _ => false,
    }
}

/// Render `site.toml` from its manifest template for the given options.
pub fn render_site_config(options: &super::InitOptions) -> String {
    rewrite_with(SITE_CONFIG_TEMPLATE, |name| match name {
        "site_name" => Some(Some(options.name.as_str())),
        "base_url" => Some(Some(options.base_url.as_str())),
        "islands_setting" => Some((!options.islands).then_some(ISLANDS_DISABLED_SETTING)),
        "typescript_setting" => Some(options.typescript.then_some(TYPESCRIPT_ENABLED_SETTING)),
        _ => None,
    })
}

/// Render `content/_index.md` from its manifest template for the given options.
pub fn render_index_content(options: &super::InitOptions) -> String {
    rewrite_with(INDEX_CONTENT_TEMPLATE, |name| match name {
        "site_name" => Some(Some(options.name.as_str())),
        _ => None,
    })
}

/// Render `AGENTS.md` from its manifest template for the given options.
///
/// Adapts the instructions to the scaffolded features: `--no-islands` omits
/// islands and search guidance, and `--typescript` adds `scripts/` and
/// `tsconfig.json` to the layout overview.
pub fn render_agents_md(options: &super::InitOptions) -> String {
    rewrite_with(AGENTS_MD_TEMPLATE, |name| match name {
        "typescript_layout" => Some(options.typescript.then_some(AGENTS_TYPESCRIPT_LAYOUT)),
        "island_shortcode_rule" => Some(options.islands.then_some(AGENTS_ISLAND_SHORTCODE_RULE)),
        "islands_section" => Some(options.islands.then_some(AGENTS_ISLANDS_SECTION)),
        _ => None,
    })
}

/// Replace a file's placeholders with the text of the matching [`Variant`].
///
/// A token is the literal text `{{ name }}` where `name` is one of the
/// placeholder names in `variants`. Any other `{{ … }}` is left exactly as
/// written, so the scaffold's own Tera passes through untouched. Tera *tags* —
/// `{% … %}` — are never touched at all.
///
/// Substitution is single-pass: a [`Variant`] whose text itself contains
/// `{{ … }}` (the `island()` call in the demo, for instance) is inserted as
/// written and not rescanned.
pub fn substitute(contents: &str, variants: &Variants) -> String {
    rewrite(contents, variants, Mode::Substitute)
}

/// Remove a file's placeholders without substituting anything.
///
/// The `--no-islands` path: the token disappears, so the surrounding
/// conditional markup goes with it. Used by [`resolve`].
pub fn strip(contents: &str, variants: &Variants) -> String {
    rewrite(contents, variants, Mode::Strip)
}

/// What [`rewrite`] does with a token it recognises.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Replace the token with its [`Variant`] text.
    Substitute,
    /// Remove the token and leave nothing behind.
    Strip,
}

/// Walk a file's `{{ name }}` tokens, replacing or removing the ones the row
/// claims and copying the rest across byte for byte.
///
/// One pass, for both [`substitute`] and [`strip`]: the two differ only in
/// what happens to a claimed token, and everything else about the walk is
/// identical. Two copies of this loop would be two chances to get the token
/// arithmetic wrong in one of them.
fn rewrite(contents: &str, variants: &Variants, mode: Mode) -> String {
    if variants.0.is_empty() {
        return contents.to_string();
    }

    rewrite_with(contents, |name| {
        let variant = variants.0.iter().find(|v| v.placeholder == name)?;
        Some(match mode {
            Mode::Substitute => Some(variant.text),
            Mode::Strip => None,
        })
    })
}

/// Walk `contents`'s `{{ name }}` tokens in a single pass, letting
/// `resolve_token` choose replacement text (`Some(Some(text))`), removal
/// (`Some(None)`), or verbatim preservation (`None`).
fn rewrite_with<'a>(
    contents: &str,
    resolve_token: impl Fn(&str) -> Option<Option<&'a str>>,
) -> String {
    let mut out = String::with_capacity(contents.len());
    let mut rest = contents;

    // Find the next `{{`, then the `}}` that closes it.
    while let Some(open) = rest.find("{{") {
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else {
            // No closing braces anywhere ahead: what remains is not a token,
            // and copying it out is the whole job.
            break;
        };
        let name = after[..close].trim();

        // Everything ahead of the token is copied across in every case; the
        // resolver only decides whether this token is replaced, stripped, or
        // copied verbatim.
        out.push_str(&rest[..open]);
        match resolve_token(name) {
            Some(Some(replacement)) => out.push_str(replacement),
            Some(None) => {}
            // Not ours. Copy the whole token — braces and body — so a Tera
            // expression like `{{ site.name }}` reaches the user intact.
            None => out.push_str(&rest[open..open + 2 + close + 2]),
        }

        // Resume *after* the token in every case. That is what keeps the pass
        // single: a `{{ … }}` inside replacement text was already consumed as
        // part of the token we replaced, so it is never rescanned.
        rest = &after[close + 2..];
    }

    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every `{{ name }}` token in a file, in order.
    fn tokens(source: &str) -> Vec<&str> {
        let mut found = Vec::new();
        let mut rest = source;
        while let Some(open) = rest.find("{{") {
            let after = &rest[open + 2..];
            let Some(close) = after.find("}}") else {
                break;
            };
            found.push(after[..close].trim());
            rest = &after[close + 2..];
        }
        found
    }

    #[test]
    fn substitute_resolves_a_known_placeholder() {
        let out = substitute(
            "<a>\n{{ island_demo }}{% endblock %}\n",
            &Variants::ISLAND_DEMO,
        );
        assert!(out.contains("Counter"), "{out}");
        assert!(out.ends_with("{% endblock %}\n"), "{out}");
    }

    #[test]
    fn substitute_leaves_tera_expressions_alone() {
        let source = "{% block title %}{{ site.name }}{% endblock %}";
        assert_eq!(substitute(source, &Variants::NONE), source);
        // ...and also when a variant is in play, since a row may declare one
        // placeholder while the file is full of ordinary Tera.
        assert_eq!(substitute(source, &Variants::WASM_SCRIPT), source);
    }

    #[test]
    fn substitute_is_a_no_op_without_variants() {
        for template in TEMPLATES {
            assert_eq!(
                substitute(template.contents, &Variants::NONE),
                template.contents,
                "{} changed with no variants declared",
                template.name
            );
        }
    }

    #[test]
    fn substitute_does_not_rescan_its_own_output() {
        // The demo variant's text contains `{{ island(…) }}`. A second pass
        // would see that token and mangle it; one pass must not.
        let once = substitute("{{ island_demo }}", &Variants::ISLAND_DEMO);
        let twice = substitute(&once, &Variants::ISLAND_DEMO);
        assert_eq!(once, twice);
        assert!(once.contains("{{ island(component=\"Counter\", initial=3) | safe }}"));
    }

    #[test]
    fn strip_removes_the_token_and_leaves_tera() {
        let out = strip(
            "a\n{{ wasm_script }}\n{{ site.name }}\n",
            &Variants::WASM_SCRIPT,
        );
        assert!(!out.contains("wasm_script"), "{out}");
        assert!(out.contains("{{ site.name }}"), "{out}");
    }

    #[test]
    fn strip_is_a_no_op_without_variants() {
        for template in TEMPLATES {
            assert_eq!(
                strip(template.contents, &Variants::NONE),
                template.contents,
                "{} changed with no variants declared",
                template.name
            );
        }
    }

    #[test]
    fn resolve_borrows_when_there_is_nothing_to_do() {
        // Two of ten templates (page.html and 404.html) have no placeholders at all.
        // Copying them would be pure waste on every `taxus init`.
        for template in TEMPLATES {
            if template.variants.0.is_empty() {
                assert!(
                    matches!(resolve(template, true), Cow::Borrowed(_)),
                    "{} should not be copied",
                    template.name
                );
            }
        }
    }

    #[test]
    fn no_placeholder_survives_either_way() {
        // The failure this guards: a `{{ island_demo }}` left in a scaffold
        // would be printed literally by Tera, and a `{{ wasm_script }}` in a
        // --no-islands site would do the same.
        for template in TEMPLATES {
            for islands in [true, false] {
                let out = resolve(template, islands);
                for variant in template.variants.0 {
                    assert!(
                        !out.contains(&format!("{{{{ {} }}}}", variant.placeholder)),
                        "{} left {{{{ {} }}}} behind (islands={islands})",
                        template.name,
                        variant.placeholder
                    );
                }
            }
        }
    }

    #[test]
    fn no_islands_scaffold_has_no_island_markup() {
        let base = TEMPLATES
            .iter()
            .find(|t| t.name == "base.html")
            .expect("base.html is in the manifest");
        let section = TEMPLATES
            .iter()
            .find(|t| t.name == "section.html")
            .expect("section.html is in the manifest");

        let plain_base = resolve(base, false);
        assert!(!plain_base.contains("hydrate_islands"), "{plain_base}");
        assert!(!plain_base.contains("type=\"module\""), "{plain_base}");

        let plain_section = resolve(section, false);
        assert!(!plain_section.contains("island("), "{plain_section}");
    }

    #[test]
    fn every_declared_placeholder_occurs_in_its_file() {
        // Guards a manifest row that names a placeholder the file lacks: it
        // would compile, pass every other test, and do nothing at runtime.
        for template in TEMPLATES {
            let found = tokens(template.contents);
            for variant in template.variants.0 {
                assert!(
                    found.contains(&variant.placeholder),
                    "{} declares {{{{{}}}}} but the file does not contain it",
                    template.name,
                    variant.placeholder
                );
            }
        }
    }

    #[test]
    fn no_unclaimed_placeholder_is_left_in_a_template() {
        // A `{{ foo }}` in a template that no variant claims is almost
        // certainly a typo in the placeholder's name: it would reach the user
        // and be printed literally by Tera. The exception is a token that is
        // itself a Tera call or a string, which is real template content.
        for template in TEMPLATES {
            let claimed: Vec<&str> = template.variants.0.iter().map(|v| v.placeholder).collect();
            for token in tokens(template.contents) {
                if claimed.contains(&token) {
                    continue;
                }
                assert!(
                    !token.contains('(') && !token.contains('"') && !token.contains('\''),
                    "{} has an unclaimed placeholder {{{{ {token} }}}}",
                    template.name
                );
            }
        }
    }

    #[test]
    fn manifest_names_are_unique() {
        let mut names: Vec<&str> = TEMPLATES.iter().map(|t| t.name).collect();
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), count, "duplicate template name in TEMPLATES");
    }

    #[test]
    fn manifest_entries_have_descriptions() {
        for template in TEMPLATES {
            assert!(
                !template.description.trim().is_empty(),
                "{} has no description for the help text",
                template.name
            );
        }
        for (_, description) in OTHER_FILES.iter().chain(DIRECTORIES) {
            assert!(!description.trim().is_empty());
        }
    }

    #[test]
    fn manifest_templates_are_plain_names_under_templates() {
        for template in TEMPLATES {
            assert!(
                template.name.ends_with(".html"),
                "{} should be a .html template",
                template.name
            );
            assert!(!template.name.contains('/'), "{}", template.name);
        }
    }

    #[test]
    fn scaffolded_paths_do_not_collide() {
        // A row in TEMPLATES and a row in OTHER_FILES naming the same output
        // path would mean one silently overwrites the other.
        let mut paths: Vec<String> = TEMPLATES
            .iter()
            .map(|t| format!("templates/{}", t.name))
            .chain(OTHER_FILES.iter().map(|(path, _)| (*path).to_string()))
            .collect();
        let count = paths.len();
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), count, "two manifest rows write the same path");
    }

    fn normalize_lf(s: &str) -> String {
        s.replace("\r\n", "\n")
    }

    #[test]
    fn resolve_renders_all_six_taxonomy_templates() {
        let find = |name: &str| {
            let tpl = TEMPLATES.iter().find(|t| t.name == name).unwrap();
            normalize_lf(&resolve(tpl, true))
        };

        let tags = find("tags.html");
        assert!(tags.contains("{% block title %}Tags - {{ site.name }}{% endblock %}"));
        assert!(tags.contains("<h1>Tags</h1>"));
        assert!(tags.contains("<p>No tags yet.</p>"));

        let categories = find("categories.html");
        assert!(categories.contains("<h1>Categories</h1>"));
        assert!(categories.contains("<p>No categories yet.</p>"));

        let series = find("series.html");
        assert!(series.contains("<h1>Series</h1>"));
        assert!(series.contains("<p>No series yet.</p>"));

        let tags_term = find("tags_term.html");
        assert!(tags_term.contains("Tag: {{ extra.taxonomy.name }} - {{ site.name }}"));
        assert!(tags_term.contains("<h1>Tagged \"{{ extra.taxonomy.name }}\"</h1>"));
        assert!(tags_term.contains("<ul class=\"page-list\">"));
        assert!(tags_term.contains("</ul>"));

        let categories_term = find("categories_term.html");
        assert!(categories_term.contains("Category: {{ extra.taxonomy.name }} - {{ site.name }}"));
        assert!(categories_term.contains("<h1>Category: {{ extra.taxonomy.name }}</h1>"));
        assert!(categories_term.contains("<ul class=\"page-list\">"));

        let series_term = find("series_term.html");
        assert!(series_term.contains("Series: {{ extra.taxonomy.name }} - {{ site.name }}"));
        assert!(series_term.contains("<h1>Series: {{ extra.taxonomy.name }}</h1>"));
        assert!(series_term.contains("<ol class=\"page-list\">"));
        assert!(series_term.contains("</ol>"));
    }

    #[test]
    fn render_site_config_handles_all_feature_combinations() {
        let base = crate::init::InitOptions::new("My Site", "https://example.org");

        let default_cfg = normalize_lf(&render_site_config(&base));
        assert!(default_cfg.contains("name = \"My Site\""));
        assert!(default_cfg.contains("base_url = \"https://example.org\""));
        assert!(!default_cfg.contains("islands = false"));
        assert!(!default_cfg.contains("[typescript]"));
        assert!(!default_cfg.contains("{{"));

        let plain_cfg = normalize_lf(&render_site_config(&base.clone().without_islands()));
        assert!(plain_cfg.contains("templates_dir = \"templates\"\n# Plain Tera/Markdown site"));
        assert!(plain_cfg.contains("islands = false"));
        assert!(!plain_cfg.contains("[typescript]"));

        let ts_cfg = normalize_lf(&render_site_config(&base.clone().with_typescript(true)));
        assert!(!ts_cfg.contains("islands = false"));
        assert!(ts_cfg.contains("\n[typescript]\n"));
        assert!(ts_cfg.contains("enabled = true"));

        let plain_ts_cfg = normalize_lf(&render_site_config(
            &base.without_islands().with_typescript(true),
        ));
        assert!(plain_ts_cfg.contains("islands = false"));
        assert!(plain_ts_cfg.contains("enabled = true"));
    }

    #[test]
    fn render_index_content_interpolates_site_name() {
        let opts = crate::init::InitOptions::new("Docs Site", "https://docs.example.com");
        let rendered = normalize_lf(&render_index_content(&opts));
        assert!(rendered.contains("description = \"Welcome to Docs Site\""));
        assert!(rendered.contains("# Welcome to Docs Site"));
        assert!(!rendered.contains("{{"));
    }

    #[test]
    fn site_and_index_templates_only_use_expected_placeholders() {
        assert_eq!(
            tokens(SITE_CONFIG_TEMPLATE),
            vec![
                "site_name",
                "base_url",
                "islands_setting",
                "typescript_setting"
            ]
        );
        assert_eq!(
            tokens(INDEX_CONTENT_TEMPLATE),
            vec!["site_name", "site_name"]
        );
    }

    #[test]
    fn render_agents_md_handles_all_feature_combinations() {
        let base = crate::init::InitOptions::new("My Site", "https://example.org");

        let default_md = normalize_lf(&render_agents_md(&base));
        assert!(default_md.contains("`island` mounts a Yew component"));
        assert!(default_md.contains("## Islands and search"));
        assert!(default_md.contains("SearchBox"));
        assert!(default_md.contains("{{ name(args) }}"));
        assert!(default_md.contains("{{ ... }}"));
        assert!(!default_md.contains("scripts/"));
        assert!(!default_md.contains("tsconfig.json"));

        let plain_md = normalize_lf(&render_agents_md(&base.clone().without_islands()));
        assert!(!plain_md.contains("`island` mounts a Yew component"));
        assert!(!plain_md.contains("## Islands and search"));
        assert!(!plain_md.contains("SearchBox"));
        assert!(!plain_md.contains("Yew"));
        assert!(!plain_md.contains("/wasm/client.js"));
        assert!(plain_md.contains("`image` and `youtube` render in the content. An unknown name"));
        assert!(plain_md.contains("{{ name(args) }}"));
        assert!(!plain_md.contains("scripts/"));

        let ts_md = normalize_lf(&render_agents_md(&base.clone().with_typescript(true)));
        assert!(ts_md.contains("- scripts/  TypeScript browser modules"));
        assert!(ts_md.contains("- tsconfig.json  TypeScript compiler configuration"));
        assert!(ts_md.contains("## Islands and search"));

        let plain_ts_md = normalize_lf(&render_agents_md(
            &base.without_islands().with_typescript(true),
        ));
        assert!(plain_ts_md.contains("- scripts/  TypeScript browser modules"));
        assert!(!plain_ts_md.contains("## Islands and search"));
        assert!(!plain_ts_md.contains("SearchBox"));

        for rendered in [&default_md, &plain_md, &ts_md, &plain_ts_md] {
            for placeholder in [
                "{{ typescript_layout }}",
                "{{ island_shortcode_rule }}",
                "{{ islands_section }}",
            ] {
                assert!(
                    !rendered.contains(placeholder),
                    "placeholder {placeholder} survived in rendered AGENTS.md"
                );
            }
        }
    }

    #[test]
    fn agents_md_template_only_uses_expected_placeholders() {
        assert_eq!(
            tokens(AGENTS_MD_TEMPLATE),
            vec![
                "typescript_layout",
                "island_shortcode_rule",
                "islands_section",
                "name(args)",
                "...",
            ]
        );
    }
}
