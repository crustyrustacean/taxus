// taxus-generator/src/check.rs

//! Site validation: check frontmatter, routes, shortcodes, templates, and links
//! without writing to the output directory (parse and analyse phases).
//!
//! [`check_site`] runs read-only validation against a [`SiteConfig`] and
//! returns a structured [`CheckReport`] containing every [`Finding`] discovered.
//! Nothing is ever written to `config.build.output_dir`.

use crate::build::pipeline::{
    self, ProcessedPage, RenderedPage,
    internal_links::{code_block_ranges, in_ranges},
    markdown, shortcodes, taxonomy,
};
use crate::config::SiteConfig;
use crate::content::Page;
use crate::routes::RouteRegistry;
use crate::templates::SiteContext;
use pulldown_cmark::{Event, Options, Parser, Tag};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Instant;
use taxus_domain::UrlPath;
use taxus_domain::derivation::documents;
use walkdir::WalkDir;

/// Severity level of a validation [`Finding`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// A problem that fails `taxus check` (non-zero exit code).
    Error,
    /// An advisory notice that does not fail `taxus check`.
    Warning,
}

/// A single validation finding reported by [`check_site`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    /// Severity (`"error"` or `"warning"`).
    pub severity: Severity,
    /// Stable machine-readable category (e.g. `"frontmatter"`, `"shortcode"`, `"broken_link"`).
    pub code: String,
    /// Site-relative file path (forward slashes), when tied to a specific file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// 1-based line number in `file`, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    /// 1-based column number in `file`, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<usize>,
    /// Human-readable description of the issue.
    pub message: String,
}

impl Finding {
    /// Create an error finding.
    pub fn error(
        code: impl Into<String>,
        file: Option<String>,
        line: Option<usize>,
        column: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            severity: Severity::Error,
            code: code.into(),
            file,
            line,
            column,
            message: message.into(),
        }
    }

    /// Create a warning finding.
    pub fn warning(
        code: impl Into<String>,
        file: Option<String>,
        line: Option<usize>,
        column: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            severity: Severity::Warning,
            code: code.into(),
            file,
            line,
            column,
            message: message.into(),
        }
    }
}

/// An external HTTP/HTTPS link discovered during validation, returned so a
/// caller (such as `taxus-cli` with `--links=all`) can probe it over the network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalLinkRef {
    /// The full `http://` or `https://` URL.
    pub url: String,
    /// Site-relative file path where the link appeared.
    pub file: String,
    /// 1-based line number in `file`.
    pub line: usize,
    /// 1-based column number in `file`.
    pub column: usize,
}

/// Options controlling what [`check_site`] validates.
#[derive(Debug, Clone, Default)]
pub struct CheckOptions {
    /// Include `draft = true` pages in rendering and link checks.
    pub include_drafts: bool,
    /// Validate root-relative internal links against the Site Tree and static/co-located assets.
    pub check_internal_links: bool,
    /// Collect external HTTP/HTTPS link references for downstream checking.
    pub collect_external_links: bool,
}

/// Structured result of running [`check_site`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckReport {
    /// `true` when zero error findings were recorded.
    pub ok: bool,
    /// Number of content files inspected.
    pub files_checked: usize,
    /// Number of error findings.
    pub error_count: usize,
    /// Number of warning findings.
    pub warning_count: usize,
    /// Total check duration in milliseconds.
    pub duration_ms: u64,
    /// All collected findings in deterministic order.
    pub findings: Vec<Finding>,
}

impl CheckReport {
    /// Create a new report from findings, file count, and elapsed duration.
    pub fn new(files_checked: usize, findings: Vec<Finding>, duration_ms: u64) -> Self {
        let mut report = Self {
            ok: true,
            files_checked,
            error_count: 0,
            warning_count: 0,
            duration_ms,
            findings,
        };
        report.recompute_counts();
        report
    }

    /// Append a finding and update summary counts.
    pub fn push(&mut self, finding: Finding) {
        self.findings.push(finding);
        self.recompute_counts();
    }

    /// Append multiple findings and update summary counts.
    pub fn extend(&mut self, findings: impl IntoIterator<Item = Finding>) {
        self.findings.extend(findings);
        self.recompute_counts();
    }

    /// Recompute `error_count`, `warning_count`, and `ok` from `findings`.
    pub fn recompute_counts(&mut self) {
        self.error_count = self
            .findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .count();
        self.warning_count = self
            .findings
            .iter()
            .filter(|f| f.severity == Severity::Warning)
            .count();
        self.ok = self.error_count == 0;
    }

    /// Serialize this report as pretty-printed JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Full output of [`check_site`], pairing the serializable [`CheckReport`] with
/// any collected [`ExternalLinkRef`]s when `collect_external_links` is enabled.
#[derive(Debug, Clone)]
pub struct CheckOutcome {
    /// Serializable validation report.
    pub report: CheckReport,
    /// External HTTP/HTTPS links found in content (populated only when
    /// [`CheckOptions::collect_external_links`] is `true`).
    pub external_links: Vec<ExternalLinkRef>,
}

/// Validate a Taxus site without writing anything to `config.build.output_dir`.
///
/// Checks:
/// 1. Frontmatter parsing for every `.md` file in `content/`
/// 2. Site Tree construction and route uniqueness
/// 3. Template and shortcode loading
/// 4. `@/` internal link resolution and shortcode expansion in every document
/// 5. Full Tera template rendering for every page, section, taxonomy page, and `404.html`
/// 6. Root-relative internal links against Site Tree membership (when `options.check_internal_links`)
/// 7. External HTTP/HTTPS link collection (when `options.collect_external_links`)
pub fn check_site(config: &SiteConfig, options: &CheckOptions) -> CheckOutcome {
    let start = Instant::now();
    let mut findings = Vec::new();
    let mut external_links = Vec::new();

    // 1. Walk and parse every Markdown file individually so all frontmatter
    // errors are collected in one pass.
    let (files_checked, body_line_offsets, frontmatter_errors) =
        validate_frontmatter(config, &mut findings);

    // 2. Load templates and shortcodes regardless of content errors so template
    // syntax errors are reported in the same run.
    let templates = match pipeline::load_templates(config) {
        Ok(t) => Some(t),
        Err(e) => {
            findings.push(Finding::error("template", None, None, None, e.to_string()));
            None
        }
    };

    let shortcodes = match load_shortcodes(config) {
        Ok(s) => Some(s),
        Err(e) => {
            findings.push(Finding::error("shortcode", None, None, None, e.to_string()));
            None
        }
    };

    // 3. Build the Site Tree (only when frontmatter parsed cleanly, avoiding
    // duplicate reporting of the same frontmatter error).
    if frontmatter_errors == 0 {
        match pipeline::discover_tree(config) {
            Ok(tree) => {
                let registry = RouteRegistry::from_tree(&tree);
                if registry.is_empty() {
                    findings.push(Finding::error(
                        "content",
                        None,
                        None,
                        None,
                        "No content files found in content directory",
                    ));
                } else {
                    validate_tree_contents(
                        config,
                        &tree,
                        &registry,
                        templates.as_ref(),
                        shortcodes.as_ref(),
                        options,
                        &body_line_offsets,
                        &mut findings,
                        &mut external_links,
                    );
                }
            }
            Err(e) => {
                findings.push(Finding::error("route", None, None, None, e.to_string()));
            }
        }
    }

    let report = CheckReport::new(files_checked, findings, start.elapsed().as_millis() as u64);
    CheckOutcome {
        report,
        external_links,
    }
}

fn load_shortcodes(config: &SiteConfig) -> crate::error::Result<shortcodes::ShortcodeRenderer> {
    let mut renderer = shortcodes::ShortcodeRenderer::new()?;
    renderer.load_dir(&config.base_dir.join("shortcodes"))?;
    Ok(renderer)
}

/// Walk `content_dir`, parse every `.md` file, and record the 1-based line
/// number where each file's Markdown body begins (for accurate link positions).
fn validate_frontmatter(
    config: &SiteConfig,
    findings: &mut Vec<Finding>,
) -> (usize, HashMap<PathBuf, usize>, usize) {
    let mut md_files = Vec::new();
    if config.build.content_dir.exists() {
        for entry in WalkDir::new(&config.build.content_dir)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|e| e.to_str()) == Some("md")
            {
                md_files.push(entry.into_path());
            }
        }
    }
    md_files.sort();

    let mut body_line_offsets = HashMap::new();
    let mut frontmatter_errors = 0usize;

    for path in &md_files {
        let rel_to_content = path
            .strip_prefix(&config.build.content_dir)
            .unwrap_or(path)
            .to_path_buf();
        let display_file = display_site_path(path, &config.base_dir);

        match std::fs::read_to_string(path) {
            Ok(raw) => {
                body_line_offsets.insert(rel_to_content.clone(), compute_body_start_line(&raw));
                let rel_str = rel_to_content.to_string_lossy().replace('\\', "/");
                if let Err(e) = Page::from_str(&raw, &rel_str) {
                    frontmatter_errors += 1;
                    findings.push(Finding::error(
                        "frontmatter",
                        Some(display_file),
                        None,
                        None,
                        e.to_string(),
                    ));
                }
            }
            Err(e) => {
                frontmatter_errors += 1;
                findings.push(Finding::error(
                    "frontmatter",
                    Some(display_file),
                    None,
                    None,
                    format!("Failed to read file: {e}"),
                ));
            }
        }
    }

    (md_files.len(), body_line_offsets, frontmatter_errors)
}

/// Compute the 1-based line number where the Markdown body starts after TOML
/// `+++ ... +++` frontmatter.
fn compute_body_start_line(raw: &str) -> usize {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with("+++") {
        return 1;
    }
    let leading_newlines = raw[..raw.len() - trimmed.len()]
        .bytes()
        .filter(|&b| b == b'\n')
        .count();
    let after_open = &trimmed[3..];
    if let Some(close_idx) = after_open.find("\n+++") {
        let fm_newlines = after_open[..close_idx]
            .bytes()
            .filter(|&b| b == b'\n')
            .count();
        // Leading newlines + opening `+++` line + frontmatter lines + closing `+++` line
        leading_newlines + fm_newlines + 3
    } else {
        1
    }
}

#[allow(clippy::too_many_arguments)]
fn validate_tree_contents(
    config: &SiteConfig,
    tree: &taxus_domain::SiteTree,
    registry: &RouteRegistry,
    templates: Option<&crate::templates::TeraRenderer>,
    shortcodes: Option<&shortcodes::ShortcodeRenderer>,
    options: &CheckOptions,
    body_line_offsets: &HashMap<PathBuf, usize>,
    findings: &mut Vec<Finding>,
    external_links: &mut Vec<ExternalLinkRef>,
) {
    let mut processed = Vec::new();
    let md_options = markdown::MarkdownOptions {
        insert_anchor_links: config.markdown.insert_anchor_links,
    };

    for node in documents(tree) {
        if node.is_draft() && !options.include_drafts {
            continue;
        }

        let url_key = UrlPath::from_node_path(node.path()).to_string();
        let Some(route) = registry.get(&url_key).cloned() else {
            findings.push(Finding::error(
                "route",
                None,
                None,
                None,
                format!("Tree node {} has no route", node.path()),
            ));
            continue;
        };

        let content_path = config.build.content_dir.join(&route.content_file);
        let display_file = display_site_path(&content_path, &config.base_dir);
        let base_line = body_line_offsets
            .get(&route.content_file)
            .copied()
            .unwrap_or(1);

        let page = Page {
            frontmatter: node.meta().clone(),
            raw_content: node.body().to_string(),
        };

        // Check all `@/` internal links in this document (collects every broken link).
        check_at_links(
            &page.raw_content,
            &display_file,
            base_line,
            registry,
            findings,
        );

        // Expand shortcodes (reuses the build's shortcode engine).
        let expanded = if let Some(sc) = shortcodes {
            match shortcodes::expand_shortcodes_in_page(
                &page.raw_content,
                &route.content_file,
                sc,
                Some(&page),
                &config.site.name,
                &config.site.base_url,
            ) {
                Ok(text) => text,
                Err(e) => {
                    findings.push(Finding::error(
                        "shortcode",
                        Some(display_file),
                        None,
                        None,
                        e.to_string(),
                    ));
                    continue;
                }
            }
        } else {
            page.raw_content.clone()
        };

        let (html_content, toc) = markdown::markdown_to_html_with_toc(&expanded, None, &md_options);

        processed.push(ProcessedPage {
            route,
            page,
            html_content,
            toc,
            hero_image: None,
        });
    }

    // Full template rendering (in-memory only — nothing written to dist/).
    let mut rendered_pages: Vec<RenderedPage> = Vec::new();
    let mut rendered_taxonomies = Vec::new();

    if let Some(tpl) = templates
        && !processed.is_empty()
    {
        let site_context = SiteContext {
            name: config.site.name.clone(),
            base_url: config.site.base_url.clone(),
            description: config.site.description.clone(),
            author: config.site.author.clone(),
        };

        match pipeline::pages::render_pages(&processed, tree, tpl, &site_context) {
            Ok(pages) => rendered_pages = pages,
            Err(e) => {
                findings.push(Finding::error("template", None, None, None, e.to_string()));
            }
        }

        if let Err(e) = pipeline::not_found::generate_404(tpl, &site_context) {
            findings.push(Finding::error(
                "template",
                Some("templates/404.html".to_string()),
                None,
                None,
                e.to_string(),
            ));
        }

        let taxonomy_map = taxonomy::build_taxonomy_map(tree);
        match taxonomy::render_taxonomy_pages(&processed, &taxonomy_map, tpl, &site_context) {
            Ok(tax) => rendered_taxonomies = tax,
            Err(e) => {
                findings.push(Finding::error("template", None, None, None, e.to_string()));
            }
        }
    }

    // Membership-based internal link validation and optional external link collection.
    if options.check_internal_links || options.collect_external_links {
        let valid_urls = if options.check_internal_links {
            collect_valid_url_membership(
                config,
                registry,
                &processed,
                &rendered_pages,
                &rendered_taxonomies,
            )
        } else {
            HashSet::new()
        };

        for item in &processed {
            let content_path = config.build.content_dir.join(&item.route.content_file);
            let display_file = display_site_path(&content_path, &config.base_dir);
            let base_line = body_line_offsets
                .get(&item.route.content_file)
                .copied()
                .unwrap_or(1);

            scan_markdown_links(
                &item.page.raw_content,
                &display_file,
                base_line,
                options.check_internal_links.then_some(&valid_urls),
                options.collect_external_links,
                findings,
                external_links,
            );
        }
    }
}

/// Scan a document for `@/path.md` links outside code constructs and report
/// every target missing from the Site Tree's [`RouteRegistry`].
fn check_at_links(
    content: &str,
    display_file: &str,
    base_line: usize,
    registry: &RouteRegistry,
    findings: &mut Vec<Finding>,
) {
    let code_ranges = code_block_ranges(content);
    let mut offset = 0usize;

    while let Some(rel) = content[offset..].find("](@/") {
        let start = offset + rel;
        if in_ranges(&code_ranges, start) {
            offset = start + 4;
            continue;
        }
        let after_at = start + 4;
        let Some(end_rel) = content[after_at..].find(')') else {
            offset = after_at;
            continue;
        };
        let target_path = &content[after_at..after_at + end_rel];
        let target_buf = PathBuf::from(target_path);

        if registry.find_by_content_file(&target_buf).is_none() {
            let (line, col) = line_col_at(content, after_at, base_line);
            findings.push(Finding::error(
                "broken_link",
                Some(display_file.to_string()),
                Some(line),
                Some(col),
                format!("Broken internal link: @/{target_path}"),
            ));
        }

        offset = after_at + end_rel + 1;
    }
}

/// Build the exact set of valid internal URL paths from Site Tree membership,
/// rendered pagination/taxonomy pages, aliases, built-in outputs, static files,
/// compiled stylesheets, and co-located assets.
///
/// Membership is exact (never URL-prefix matching), preventing false positives
/// where `/blog/missing/` would wrongly match `/blog/` (#70).
fn collect_valid_url_membership(
    config: &SiteConfig,
    registry: &RouteRegistry,
    processed: &[ProcessedPage],
    rendered_pages: &[RenderedPage],
    rendered_taxonomies: &[taxonomy::RenderedTaxonomy],
) -> HashSet<String> {
    let mut urls = HashSet::new();

    for route in registry.iter() {
        urls.insert(route.path.clone());
    }
    for page in rendered_pages {
        urls.insert(page.route.path.clone());
    }
    for tax in rendered_taxonomies {
        urls.insert(tax.path.clone());
    }
    for item in processed {
        for alias in item.page.aliases() {
            let normalized = if alias.starts_with('/') {
                alias.clone()
            } else {
                format!("/{alias}")
            };
            urls.insert(normalized);
        }
    }

    // Built-in generated outputs
    for builtin in [
        "/sitemap.xml",
        "/robots.txt",
        "/404.html",
        "/rss.xml",
        "/atom.xml",
        "/search_index.bin",
    ] {
        urls.insert(builtin.to_string());
    }

    // Static files → /static/<rel>
    if config.build.static_dir.exists() {
        for entry in WalkDir::new(&config.build.static_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            if let Ok(rel) = entry.path().strip_prefix(&config.build.static_dir) {
                let rel_posix = rel.to_string_lossy().replace('\\', "/");
                urls.insert(format!("/static/{rel_posix}"));
            }
        }
    }

    // Co-located non-Markdown assets → /<rel>
    if config.build.content_dir.exists() {
        for entry in WalkDir::new(&config.build.content_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            if entry.path().extension().and_then(|e| e.to_str()) == Some("md") {
                continue;
            }
            if let Ok(rel) = entry.path().strip_prefix(&config.build.content_dir) {
                let rel_posix = rel.to_string_lossy().replace('\\', "/");
                urls.insert(format!("/{rel_posix}"));
            }
        }
    }

    // SCSS entrypoints (non-partials) → /css/<rel>.css
    if config.build.styles_dir.exists() {
        for entry in WalkDir::new(&config.build.styles_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let name = entry.file_name().to_string_lossy();
            if name.starts_with('_') {
                continue;
            }
            if let Some(ext) = entry.path().extension().and_then(|e| e.to_str())
                && matches!(ext, "scss" | "sass" | "css")
                && let Ok(rel) = entry.path().strip_prefix(&config.build.styles_dir)
            {
                let css_rel = rel.with_extension("css");
                let rel_posix = css_rel.to_string_lossy().replace('\\', "/");
                urls.insert(format!("/css/{rel_posix}"));
            }
        }
    }

    urls
}

/// Inspect all Markdown links in `content` using `pulldown_cmark` (so code
/// blocks and inline code are automatically skipped).
fn scan_markdown_links(
    content: &str,
    display_file: &str,
    base_line: usize,
    valid_urls: Option<&HashSet<String>>,
    collect_external: bool,
    findings: &mut Vec<Finding>,
    external_links: &mut Vec<ExternalLinkRef>,
) {
    let parser = Parser::new_ext(content, Options::all());
    for (event, range) in parser.into_offset_iter() {
        let Event::Start(Tag::Link { dest_url, .. }) = event else {
            continue;
        };
        let dest = dest_url.as_ref().trim();
        if dest.is_empty()
            || dest.starts_with('#')
            || dest.starts_with("@/")
            || dest.starts_with("mailto:")
            || dest.starts_with("tel:")
            || dest.starts_with("javascript:")
            || dest.starts_with("data:")
            || dest.starts_with("//")
        {
            continue;
        }

        if dest.starts_with("http://") || dest.starts_with("https://") {
            if collect_external {
                let (line, col) = line_col_at(content, range.start, base_line);
                external_links.push(ExternalLinkRef {
                    url: dest.to_string(),
                    file: display_file.to_string(),
                    line,
                    column: col,
                });
            }
            continue;
        }

        if let Some(urls) = valid_urls
            && dest.starts_with('/')
        {
            let clean = strip_query_and_fragment(dest);
            if !is_member_url(clean, urls) {
                let (line, col) = line_col_at(content, range.start, base_line);
                findings.push(Finding::error(
                    "broken_link",
                    Some(display_file.to_string()),
                    Some(line),
                    Some(col),
                    format!("Broken internal link: {dest}"),
                ));
            }
        }
    }
}

fn strip_query_and_fragment(url: &str) -> &str {
    let without_frag = url.split('#').next().unwrap_or(url);
    without_frag.split('?').next().unwrap_or(without_frag)
}

/// Exact membership check against the valid URL set (never prefix matching).
fn is_member_url(path: &str, valid_urls: &HashSet<String>) -> bool {
    if valid_urls.contains(path) {
        return true;
    }
    if !path.ends_with('/') {
        let with_slash = format!("{path}/");
        if valid_urls.contains(&with_slash) {
            return true;
        }
    }
    false
}

/// Compute 1-based `(line, column)` at byte offset `offset` within `content`,
/// shifted by `base_line` (1-based line where `content` starts in the file).
fn line_col_at(content: &str, offset: usize, base_line: usize) -> (usize, usize) {
    let prefix = &content[..offset.min(content.len())];
    let newlines = prefix.bytes().filter(|&b| b == b'\n').count();
    let line = base_line + newlines;
    let col = match prefix.rfind('\n') {
        Some(pos) => prefix[pos + 1..].chars().count() + 1,
        None => prefix.chars().count() + 1,
    };
    (line, col)
}

fn display_site_path(path: &Path, base_dir: &Path) -> String {
    let rel = path.strip_prefix(base_dir).unwrap_or(path);
    rel.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn write_minimal_site(dir: &Path) {
        std::fs::create_dir_all(dir.join("content/blog")).unwrap();
        std::fs::create_dir_all(dir.join("templates")).unwrap();
        std::fs::write(
            dir.join("site.toml"),
            "[site]\nname = \"Test\"\nbase_url = \"https://example.com\"\n[build]\nislands = false\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("templates/base.html"),
            "<!doctype html><html><body>{% block content %}{% endblock %}</body></html>",
        )
        .unwrap();
        std::fs::write(
            dir.join("templates/page.html"),
            "{% extends \"base.html\" %}{% block content %}{{ page.content | safe }}{% endblock %}",
        )
        .unwrap();
        std::fs::write(
            dir.join("templates/section.html"),
            "{% extends \"base.html\" %}{% block content %}{{ section.title }}{% endblock %}",
        )
        .unwrap();
        std::fs::write(
            dir.join("content/_index.md"),
            "+++\ntitle = \"Home\"\n+++\n\nWelcome.\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("content/blog/_index.md"),
            "+++\ntitle = \"Blog\"\n+++\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("content/blog/post.md"),
            "+++\ntitle = \"Post\"\n+++\n\nHello [home](@/_index.md) and [blog](/blog/).\n",
        )
        .unwrap();
    }

    #[test]
    fn clean_site_passes_with_zero_findings_and_never_writes_dist() {
        let tmp = TempDir::new().unwrap();
        write_minimal_site(tmp.path());
        let config = SiteConfig::from_dir(tmp.path()).unwrap();

        let outcome = check_site(
            &config,
            &CheckOptions {
                include_drafts: false,
                check_internal_links: true,
                collect_external_links: true,
            },
        );

        assert!(outcome.report.ok, "{:?}", outcome.report.findings);
        assert_eq!(outcome.report.error_count, 0);
        assert_eq!(outcome.report.files_checked, 3);
        assert!(outcome.report.findings.is_empty());
        assert!(!tmp.path().join("dist").exists());
    }

    #[test]
    fn membership_link_check_rejects_unknown_subpath_under_valid_section() {
        // #70: `/blog/missing/` must NOT pass just because `/blog/` exists.
        let tmp = TempDir::new().unwrap();
        write_minimal_site(tmp.path());
        std::fs::write(
            tmp.path().join("content/blog/post.md"),
            "+++\ntitle = \"Post\"\n+++\n\nBroken [subpath](/blog/missing/) and [ok](/blog/post/).\n",
        )
        .unwrap();

        let config = SiteConfig::from_dir(tmp.path()).unwrap();
        let outcome = check_site(
            &config,
            &CheckOptions {
                check_internal_links: true,
                ..Default::default()
            },
        );

        assert!(!outcome.report.ok);
        assert_eq!(outcome.report.error_count, 1);
        let f = &outcome.report.findings[0];
        assert_eq!(f.code, "broken_link");
        assert_eq!(f.file.as_deref(), Some("content/blog/post.md"));
        assert!(f.message.contains("/blog/missing/"));
        assert!(f.line.is_some());
    }

    #[test]
    fn broken_frontmatter_shortcode_and_at_link_report_file_names() {
        let tmp = TempDir::new().unwrap();
        write_minimal_site(tmp.path());
        std::fs::write(
            tmp.path().join("content/blog/post.md"),
            "+++\ntitle = \"Post\"\n+++\n\nSee [nope](@/does-not-exist.md) and {{ nope(x=1) }}.\n",
        )
        .unwrap();

        let config = SiteConfig::from_dir(tmp.path()).unwrap();
        let outcome = check_site(&config, &CheckOptions::default());

        assert!(!outcome.report.ok);
        assert!(
            outcome
                .report
                .findings
                .iter()
                .any(|f| f.code == "broken_link"
                    && f.file.as_deref() == Some("content/blog/post.md"))
        );
        assert!(
            outcome
                .report
                .findings
                .iter()
                .any(|f| f.code == "shortcode" && f.file.as_deref() == Some("content/blog/post.md"))
        );
    }

    #[test]
    fn check_report_json_round_trip() {
        let report = CheckReport::new(
            4,
            vec![Finding::error(
                "broken_link",
                Some("content/post.md".to_string()),
                Some(10),
                Some(5),
                "Broken internal link: /missing/",
            )],
            12,
        );
        let json = report.to_json().unwrap();
        let decoded: CheckReport = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, report);
        assert!(!decoded.ok);
        assert_eq!(decoded.error_count, 1);
    }
}
