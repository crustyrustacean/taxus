// taxus-generator/src/build/builder.rs

//! Site builder for orchestrating the build pipeline.
//!
//! This module provides the main [`SiteBuilder`] type for building static
//! sites. The stage list is documented on [`SiteBuilder::build`] and, with
//! what each stage reads and produces, in the book's Architecture chapter.

use crate::assets::AssetReport;
use crate::build;
use crate::build::pipeline::{
    self, ProcessedPage, RenderedPage, alias::AliasPage, feeds::GeneratedFeed,
    sitemap::GeneratedSitemap, taxonomy::RenderedTaxonomy,
};
use crate::build::report::{BuildReport, StageTiming};
use crate::config::SiteConfig;
use crate::error::{GeneratorError, Result};
use crate::highlighting::{CodeHighlighter, LanguageRegistry};
use crate::routes::RouteRegistry;
use crate::templates::{SiteContext, TeraRenderer};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use taxus_domain::SiteTree;
use tracing::{debug, info, info_span, warn};

static NEXT_OUTPUT_TRANSACTION_ID: AtomicU64 = AtomicU64::new(0);

/// Stages a build beside the configured output and swaps it into place only
/// after every build stage succeeds. This keeps a failed rebuild from
/// destroying the last successful output while ensuring successful builds
/// cannot retain orphaned files.
struct OutputTransaction {
    final_dir: PathBuf,
    staging_dir: PathBuf,
    backup_dir: Option<PathBuf>,
    committed: bool,
}

impl OutputTransaction {
    fn begin(final_dir: &Path) -> Result<Self> {
        let parent = final_dir
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent).map_err(|source| GeneratorError::Io {
            path: parent.to_path_buf(),
            source,
        })?;

        let stem = final_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("output");
        let staging_dir = loop {
            let id = NEXT_OUTPUT_TRANSACTION_ID.fetch_add(1, Ordering::Relaxed);
            let candidate = parent.join(format!(".{stem}.taxus-stage-{}-{id}", std::process::id()));
            match fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(source) => {
                    return Err(GeneratorError::Io {
                        path: candidate,
                        source,
                    });
                }
            }
        };

        Ok(Self {
            final_dir: final_dir.to_path_buf(),
            staging_dir,
            backup_dir: None,
            committed: false,
        })
    }

    fn staging_dir(&self) -> &Path {
        &self.staging_dir
    }

    fn commit(&mut self) -> Result<()> {
        if self.final_dir.exists() {
            let parent = self
                .final_dir
                .parent()
                .filter(|path| !path.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            let stem = self
                .final_dir
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("output");
            let backup = loop {
                let id = NEXT_OUTPUT_TRANSACTION_ID.fetch_add(1, Ordering::Relaxed);
                let candidate =
                    parent.join(format!(".{stem}.taxus-backup-{}-{id}", std::process::id()));
                if !candidate.exists() {
                    break candidate;
                }
            };
            fs::rename(&self.final_dir, &backup).map_err(|source| GeneratorError::Io {
                path: self.final_dir.clone(),
                source,
            })?;
            self.backup_dir = Some(backup);
        }

        if let Err(source) = fs::rename(&self.staging_dir, &self.final_dir) {
            self.restore_backup();
            return Err(GeneratorError::Io {
                path: self.final_dir.clone(),
                source,
            });
        }

        if let Some(backup) = self.backup_dir.take()
            && let Err(source) = fs::remove_dir_all(&backup)
        {
            warn!(
                path = %backup.display(),
                error = %source,
                "Could not remove previous output backup after successful build"
            );
        }

        self.committed = true;
        Ok(())
    }

    fn rollback(&mut self) -> Result<()> {
        if self.staging_dir.exists() {
            fs::remove_dir_all(&self.staging_dir).map_err(|source| GeneratorError::Io {
                path: self.staging_dir.clone(),
                source,
            })?;
        }
        self.restore_backup();
        self.committed = true;
        Ok(())
    }

    fn restore_backup(&mut self) {
        if let Some(backup) = self.backup_dir.take()
            && !self.final_dir.exists()
        {
            let _ = fs::rename(backup, &self.final_dir);
        }
    }
}

impl Drop for OutputTransaction {
    fn drop(&mut self) {
        if self.committed {
            return;
        }
        if self.staging_dir.exists() {
            let _ = fs::remove_dir_all(&self.staging_dir);
        }
        self.restore_backup();
    }
}

/// Outputs of stages 1–3: route discovery, template/shortcode loading, and
/// Markdown content processing.
struct ParseOutputs {
    tree: SiteTree,
    templates: TeraRenderer,
    processed: Vec<ProcessedPage>,
    drafts_skipped: usize,
}

/// Outputs of stages 4–11: hero images, co-located assets, rendered pages,
/// taxonomy pages, sitemap, and feeds.
struct RenderOutputs {
    colocated_assets: AssetReport,
    rendered: Vec<RenderedPage>,
    taxonomy_pages: Vec<RenderedTaxonomy>,
    sitemap: GeneratedSitemap,
    feeds: Vec<GeneratedFeed>,
}

/// Outputs of stages 12–15: processed static, style, and script assets after
/// writing all generated artifacts.
struct EmitOutputs {
    assets: AssetReport,
}

fn time_stage<T>(
    stages: &mut Vec<StageTiming>,
    stage: u8,
    name: &'static str,
    f: impl FnOnce() -> Result<T>,
) -> Result<T> {
    let start = Instant::now();
    let result = f()?;
    stages.push(StageTiming::new(stage, name, start.elapsed()));
    Ok(result)
}

fn collect_aliases(processed: &[ProcessedPage]) -> Vec<AliasPage> {
    processed
        .iter()
        .flat_map(|p| {
            let target_path = p.effective_url_path();
            p.page
                .aliases()
                .iter()
                .map(move |alias| AliasPage::new(alias.clone(), target_path.clone()))
        })
        .collect()
}

/// Builder for generating static sites.
///
/// # Example
///
/// ```no_run
/// use taxus::build::SiteBuilder;
/// use std::path::Path;
///
/// // Build from a directory containing `site.toml`.
/// let report = SiteBuilder::from_dir(Path::new("."))?
///     .build()?;
///
/// report.print_summary();
/// # Ok::<(), taxus::error::GeneratorError>(())
/// ```
#[derive(Debug)]
pub struct SiteBuilder {
    /// Site configuration
    config: SiteConfig,
    /// Enable dry-run mode (no files written)
    dry_run: bool,
    /// Include draft pages in build
    include_drafts: bool,
}

impl SiteBuilder {
    /// Create a builder from a directory containing `site.toml`.
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration file cannot be found or parsed.
    pub fn from_dir(dir: &Path) -> Result<Self> {
        let config = pipeline::load_config(dir)?;
        Ok(Self::new(config))
    }

    /// Create a builder from an existing [`SiteConfig`].
    pub fn new(config: SiteConfig) -> Self {
        Self {
            config,
            dry_run: false,
            include_drafts: false,
        }
    }

    /// Enable or disable dry-run mode.
    ///
    /// In dry-run mode, no files are written to disk.
    pub fn dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = dry_run;
        self
    }

    /// Enable or disable verbose output.
    ///
    /// Verbose output is tracing `debug` level: pass `-v/--verbose` (or
    /// `RUST_LOG=taxus=debug`) and every stage logs its detail. The
    /// builder itself no longer carries a flag — the two pipeline
    /// parameters it used to forward were never read (#54).
    pub fn verbose(self, _verbose: bool) -> Self {
        self
    }

    /// Include or exclude draft pages in the build.
    ///
    /// By default, drafts are excluded.
    pub fn include_drafts(mut self, include: bool) -> Self {
        self.include_drafts = include;
        self
    }

    /// Override the output directory from `site.toml`.
    ///
    /// Every stage that writes files (pages, feeds, hero image variants,
    /// the WASM client, …) resolves against this directory.
    pub fn output_dir<P: Into<std::path::PathBuf>>(mut self, dir: P) -> Self {
        self.config.build.output_dir = dir.into();
        self
    }

    /// Build the complete site.
    ///
    /// The fifteen stages, numbered as the build log numbers them:
    /// 1. Discover routes: build the Site Tree and derive the route registry from it (parse)
    /// 2. Load templates
    /// 3. Process content: resolve internal links, render Markdown (emit)
    /// 4. Process hero images (emit)
    /// 5. Copy co-located assets (emit)
    /// 6. Render pages: section listings and pagination are derived from the tree here (analyse, emit)
    /// 7. Generate robots.txt (emit)
    /// 8. Generate 404.html (emit)
    /// 9. Build and render taxonomy pages from the tree (analyse, emit)
    /// 10. Generate sitemap.xml from the rendered pages and taxonomy pages (analyse, emit)
    /// 11. Generate feeds from the tree (analyse, emit)
    /// 12. Process assets: SCSS and static files (emit)
    /// 13. Generate the search index (emit)
    /// 14. Write the embedded WASM client (emit)
    /// 15. Write output: pages, taxonomy pages, feeds, alias redirects (emit)
    ///
    /// The tree is immutable after stage 1; every later stage only queries it.
    ///
    /// This is a synchronous call with no runtime requirement: templates that
    /// place islands are server-rendered on an internal thread, so `build()`
    /// works from plain `fn main`, from inside any tokio runtime flavour, and
    /// from `spawn_blocking` alike.
    ///
    /// # Errors
    ///
    /// Returns an error if any stage of the build fails.
    pub fn build(mut self) -> Result<BuildReport> {
        if self.dry_run {
            return self.build_inner();
        }

        let final_output_dir = self.config.build.output_dir.clone();
        let mut transaction = OutputTransaction::begin(&final_output_dir)?;
        self.config.build.output_dir = transaction.staging_dir().to_path_buf();

        match self.build_inner() {
            Ok(mut report) => {
                transaction.commit()?;
                report.output_dir = final_output_dir;
                Ok(report)
            }
            Err(error) => {
                if let Err(rollback_error) = transaction.rollback() {
                    warn!(
                        error = %rollback_error,
                        "Failed to remove staged build output after build failure"
                    );
                }
                Err(error)
            }
        }
    }

    fn build_inner(self) -> Result<BuildReport> {
        let span = info_span!("build", site = %self.config.site.name);
        let _enter = span.enter();

        let start = Instant::now();
        let output_dir = self.config.build.output_dir.clone();

        info!(
            site = %self.config.site.name,
            content_dir = %self.config.build.content_dir.display(),
            output_dir = %output_dir.display(),
            "Building site"
        );

        let mut stages = Vec::with_capacity(15);
        let mut parse = self.parse_phases(&mut stages)?;
        let render = self.analyse_and_render(&mut parse, &mut stages)?;
        let emit = self.emit_artifacts(&render, &parse, &mut stages)?;
        let report =
            Self::assemble_report(output_dir, &parse, &render, emit, start.elapsed(), stages);

        info!(
            duration_ms = report.duration.as_millis() as u64,
            pages = report.pages_rendered,
            sections = report.sections_rendered,
            "Build completed"
        );

        Ok(report)
    }

    /// Run stages 1–3: discover routes, load templates and shortcodes, and
    /// process Markdown content.
    fn parse_phases(&self, stages: &mut Vec<StageTiming>) -> Result<ParseOutputs> {
        // Stage 1: Build the Site Tree; routes are derived from it. The tree
        // is immutable from here on — every later stage only queries it.
        let (tree, registry) = time_stage(stages, 1, "discover_routes", || {
            let _routes_span = info_span!("discover_routes").entered();
            info!("[1/15] Discovering routes...");
            let tree = pipeline::discover_tree(&self.config)?;
            let registry = RouteRegistry::from_tree(&tree);

            if registry.is_empty() {
                return Err(GeneratorError::NoContent);
            }

            debug!("Found {} routes", registry.len());
            Ok((tree, registry))
        })?;

        // Stage 2: Load templates
        let (templates, shortcodes) = time_stage(stages, 2, "load_templates", || {
            let _templates_span = info_span!("load_templates").entered();
            info!("[2/15] Loading templates...");
            let templates = pipeline::load_templates(&self.config)?;

            debug!(
                templates_dir = %self.config.build.templates_dir.display(),
                "Templates loaded"
            );

            // Shortcodes: built-ins plus shortcodes/*.html (a missing
            // directory means built-ins only). Loaded with the templates —
            // both are Tera sources the content stage will render through.
            let mut shortcodes = pipeline::shortcodes::ShortcodeRenderer::new()?;
            let shortcode_count = shortcodes.load_dir(&self.config.base_dir.join("shortcodes"))?;
            if shortcode_count > 0 {
                debug!(shortcodes = shortcode_count, "Shortcodes loaded");
            }
            Ok((templates, shortcodes))
        })?;

        let mut highlighter = self.code_highlighter();

        // Stage 3: Process content
        let (processed, drafts_skipped) = time_stage(stages, 3, "process_content", || {
            let _content_span = info_span!("process_content").entered();
            info!("[3/15] Processing content...");
            let (processed, drafts_skipped) = pipeline::process_content(
                &tree,
                &registry,
                &self.config,
                self.include_drafts,
                highlighter.as_mut(),
                &shortcodes,
            )?;

            if processed.is_empty() {
                return Err(GeneratorError::NoContent);
            }

            debug!(
                pages = processed.len(),
                drafts_skipped = drafts_skipped,
                "Content processed"
            );
            Ok((processed, drafts_skipped))
        })?;

        Ok(ParseOutputs {
            tree,
            templates,
            processed,
            drafts_skipped,
        })
    }

    fn code_highlighter(&self) -> Option<CodeHighlighter> {
        self.config.highlight.enabled.then(|| {
            CodeHighlighter::new(LanguageRegistry::new(), &self.config.highlight.class_prefix)
        })
    }

    /// Run stages 4–11: process hero images and co-located assets, render
    /// pages, auxiliary files (`robots.txt`, `404.html`), taxonomy pages,
    /// `sitemap.xml`, and feeds.
    fn analyse_and_render(
        &self,
        parse: &mut ParseOutputs,
        stages: &mut Vec<StageTiming>,
    ) -> Result<RenderOutputs> {
        let output_dir = &self.config.build.output_dir;

        // Stage 4: Process images
        time_stage(stages, 4, "process_images", || {
            let _images_span = info_span!("process_images").entered();
            info!("[4/15] Processing images...");
            pipeline::process_images(&mut parse.processed, &self.config, self.dry_run)?;

            debug!(
                hero_images = parse
                    .processed
                    .iter()
                    .filter(|p| p.hero_image.is_some())
                    .count(),
                "Images processed"
            );
            Ok(())
        })?;

        // Stage 5: Copy co-located assets
        let colocated_assets = time_stage(stages, 5, "copy_colocated_assets", || {
            let _colocated_span = info_span!("copy_colocated_assets").entered();
            info!("[5/15] Copying co-located assets...");
            let colocated_assets = pipeline::copy_colocated_assets(
                &self.config.build.content_dir,
                output_dir,
                self.dry_run,
            )?;

            debug!(
                files_copied = colocated_assets.files_processed,
                "Co-located assets copied"
            );
            Ok(colocated_assets)
        })?;

        // Stage 6: Render pages
        let site_context = self.site_context();
        let rendered = time_stage(stages, 6, "render_pages", || {
            let _render_span = info_span!("render_pages").entered();
            info!("[6/15] Rendering pages...");
            pipeline::pages::render_pages(
                &parse.processed,
                &parse.tree,
                &parse.templates,
                &site_context,
            )
        })?;

        // Stage 7: Generate robots.txt
        time_stage(stages, 7, "generate_robots", || self.emit_robots())?;

        // Stage 8: Generate 404.html
        time_stage(stages, 8, "generate_404", || {
            self.emit_not_found(&parse.templates, &site_context)
        })?;

        // Stage 9: Build and render taxonomy pages
        let taxonomy_pages = time_stage(stages, 9, "render_taxonomy", || {
            let _taxonomy_span = info_span!("render_taxonomy").entered();
            info!("[9/15] Building taxonomy pages...");
            let taxonomy_map = pipeline::taxonomy::build_taxonomy_map(&parse.tree);
            let taxonomy_pages = pipeline::taxonomy::render_taxonomy_pages(
                &parse.processed,
                &taxonomy_map,
                &parse.templates,
                &site_context,
            )?;
            debug!(
                taxonomy_pages = taxonomy_pages.len(),
                "Taxonomy pages rendered"
            );
            Ok(taxonomy_pages)
        })?;

        // Stage 10: Generate sitemap.xml
        //
        // Runs after rendering and taxonomy so the URL set composes from
        // final outputs (#47): every `RenderedPage` (which includes the
        // pagination pages stage 6 emits) plus every taxonomy list and
        // term page. Alias redirects are excluded deliberately: they are
        // redirects, not content — each targets a URL already in the set.
        let sitemap = time_stage(stages, 10, "generate_sitemap", || {
            let _sitemap_span = info_span!("generate_sitemap").entered();
            info!("[10/15] Generating sitemap.xml...");
            let sitemap = pipeline::sitemap::generate_sitemap(
                &rendered,
                &taxonomy_pages,
                &parse.processed,
                &self.config,
            )?;
            debug!(urls = sitemap.url_count, "Sitemap generated");
            pipeline::sitemap::write_sitemap(&sitemap, output_dir, self.dry_run)?;
            Ok(sitemap)
        })?;

        // Stage 11: Generate feeds
        let feeds = time_stage(stages, 11, "generate_feeds", || {
            let _feeds_span = info_span!("generate_feeds").entered();
            info!("[11/15] Generating feeds...");
            let feeds = build::pipeline::feeds::generate_feeds(
                &parse.tree,
                &parse.processed,
                &self.config,
            )?;
            debug!(feeds = feeds.len(), "Feeds generated");
            Ok(feeds)
        })?;

        Ok(RenderOutputs {
            colocated_assets,
            rendered,
            taxonomy_pages,
            sitemap,
            feeds,
        })
    }

    fn site_context(&self) -> SiteContext {
        SiteContext {
            name: self.config.site.name.clone(),
            base_url: self.config.site.base_url.clone(),
            description: self.config.site.description.clone(),
            author: self.config.site.author.clone(),
        }
    }

    fn emit_robots(&self) -> Result<()> {
        let _robots_span = info_span!("generate_robots").entered();
        info!("[7/15] Generating robots.txt...");
        if let Some(ref robots) = pipeline::robots::generate_robots(&self.config)? {
            pipeline::robots::write_robots(robots, &self.config.build.output_dir, self.dry_run)?;
        }
        drop(_robots_span);
        Ok(())
    }

    fn emit_not_found(&self, templates: &TeraRenderer, site_context: &SiteContext) -> Result<()> {
        let _404_span = info_span!("generate_404").entered();
        info!("[8/15] Generating 404.html...");
        if let Some(ref page_404) = pipeline::not_found::generate_404(templates, site_context)? {
            pipeline::not_found::write_404(page_404, &self.config.build.output_dir, self.dry_run)?;
        }
        drop(_404_span);
        Ok(())
    }

    /// Run stages 12–15: process assets, emit search index and WASM client, and
    /// write rendered site outputs.
    fn emit_artifacts(
        &self,
        render: &RenderOutputs,
        parse: &ParseOutputs,
        stages: &mut Vec<StageTiming>,
    ) -> Result<EmitOutputs> {
        // Stage 12: Process assets
        let assets = time_stage(stages, 12, "process_assets", || {
            let _assets_span = info_span!("process_assets").entered();
            info!("[12/15] Processing assets...");
            let mut assets = pipeline::process_assets(
                &self.config,
                &self.config.build.output_dir,
                self.dry_run,
            )?;

            // Merge co-located assets report into main assets report
            assets.merge(render.colocated_assets.clone());

            debug!(files_processed = assets.files_processed, "Assets processed");
            Ok(assets)
        })?;

        // Stage 13: Generate search index
        time_stage(stages, 13, "generate_search", || {
            self.emit_search_index(&parse.processed)
        })?;

        // Stage 14: Write WASM client
        time_stage(stages, 14, "build_wasm", || self.emit_wasm_client())?;

        // Stage 15: Write output
        time_stage(stages, 15, "write_output", || {
            self.write_site_outputs(render, &parse.processed)
        })?;

        Ok(EmitOutputs { assets })
    }

    fn emit_search_index(&self, processed: &[ProcessedPage]) -> Result<()> {
        let _search_index_span = info_span!("generate_search").entered();
        if self.config.build.search {
            info!("[13/15] Generating search index...");
            let search_index = build::pipeline::search::generate_search(processed)?;
            build::pipeline::search::write_search_index(
                &search_index,
                &self.config.build.output_dir,
                self.dry_run,
            )?;
        } else {
            info!("[13/15] Skipping search index (build.search = false)");
        }
        drop(_search_index_span);
        Ok(())
    }

    fn emit_wasm_client(&self) -> Result<()> {
        let _wasm_span = info_span!("build_wasm").entered();
        #[cfg(feature = "embedded-wasm")]
        if self.config.build.islands {
            info!("[14/15] Writing WASM client...");
            let wasm_output = build::pipeline::wasm::build_wasm_client(
                &self.config.build.output_dir,
                self.dry_run,
            )?;
            info!("WASM client written ({} bytes)", wasm_output.wasm_size);
        } else {
            info!("[14/15] Skipping WASM client (build.islands = false)");
        }

        #[cfg(not(feature = "embedded-wasm"))]
        if self.config.build.islands {
            return Err(GeneratorError::Wasm(Box::new(
                crate::error::WasmError::BuildFailed(
                    "this binary was built without embedded WASM support; disable `[build].islands` or rebuild with `--features embedded-wasm`".to_string(),
                ),
            )));
        } else {
            info!("[14/15] Skipping WASM client (embedded-wasm feature disabled)");
        }
        drop(_wasm_span);
        Ok(())
    }

    fn write_site_outputs(
        &self,
        render: &RenderOutputs,
        processed: &[ProcessedPage],
    ) -> Result<()> {
        let output_dir = &self.config.build.output_dir;

        // Stage 15: Write output
        let _write_span = info_span!("write_output").entered();
        info!("[15/15] Writing output...");
        pipeline::write_output(&render.rendered, output_dir, self.dry_run)?;

        // Write taxonomy pages
        if !render.taxonomy_pages.is_empty() {
            pipeline::taxonomy::write_taxonomy_pages(
                &render.taxonomy_pages,
                output_dir,
                self.dry_run,
            )?;
        }

        // Write feeds
        if !render.feeds.is_empty() {
            build::pipeline::feeds::write_feeds(&render.feeds, output_dir, self.dry_run)?;
        }

        // Collect and write aliases
        let aliases = collect_aliases(processed);
        if !aliases.is_empty() {
            pipeline::alias::write_aliases(&aliases, output_dir, self.dry_run)?;
            debug!(alias_count = aliases.len(), "Written alias redirects");
        }

        drop(_write_span);
        Ok(())
    }

    fn assemble_report(
        output_dir: PathBuf,
        parse: &ParseOutputs,
        render: &RenderOutputs,
        emit: EmitOutputs,
        duration: Duration,
        stages: Vec<StageTiming>,
    ) -> BuildReport {
        let mut report = BuildReport::new(output_dir);
        report.pages_rendered = render.rendered.iter().filter(|r| r.route.is_page()).count();
        report.sections_rendered = render
            .rendered
            .iter()
            .filter(|r| r.route.is_section())
            .count();
        report.drafts_skipped = parse.drafts_skipped;
        report.sitemap_urls = render.sitemap.url_count;
        report.assets = emit.assets;
        report.duration = duration;
        report.stages = stages;
        report
    }

    /// Clean the output directory.
    ///
    /// Removes all files from the output directory.
    pub fn clean(self) -> Result<()> {
        pipeline::clean_output(&self.config.build.output_dir)
    }

    /// Get a reference to the site configuration.
    pub fn config(&self) -> &SiteConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        BuildConfig, FeedConfig, HighlightConfig, ImageConfig, MarkdownConfig, SiteMeta,
        TypeScriptConfig,
    };
    use crate::content::{Frontmatter, Page};
    use crate::routes::{RouteInfo, RouteKind};
    use std::path::PathBuf;

    fn test_config() -> SiteConfig {
        SiteConfig {
            site: SiteMeta {
                name: "Test Site".to_string(),
                base_url: "https://example.com".to_string(),
                description: None,
                author: None,
            },
            build: BuildConfig {
                content_dir: PathBuf::from("tests/fixtures/content_site/content"),
                output_dir: PathBuf::from("tests/fixtures/content_site/dist"),
                static_dir: PathBuf::from("tests/fixtures/content_site/static"),
                styles_dir: PathBuf::from("tests/fixtures/content_site/styles"),
                templates_dir: PathBuf::from("tests/fixtures/template_site/templates"),
                islands: true,
                search: true,
                flatten: Vec::new(),
            },
            feed: FeedConfig::default(),
            highlight: HighlightConfig::default(),
            images: ImageConfig::default(),
            markdown: MarkdownConfig::default(),
            typescript: TypeScriptConfig::default(),
            base_dir: PathBuf::new(),
        }
    }

    #[test]
    fn test_site_builder_new() {
        let config = test_config();
        let builder = SiteBuilder::new(config);
        assert!(!builder.dry_run);
        assert!(!builder.include_drafts);
    }

    #[test]
    fn test_site_builder_dry_run() {
        let config = test_config();
        let builder = SiteBuilder::new(config).dry_run(true);
        assert!(builder.dry_run);
    }

    #[test]
    fn test_site_builder_include_drafts() {
        let config = test_config();
        let builder = SiteBuilder::new(config).include_drafts(true);
        assert!(builder.include_drafts);
    }

    #[test]
    fn test_site_builder_output_dir() {
        let config = test_config();
        let builder = SiteBuilder::new(config).output_dir("/tmp/elsewhere");
        assert_eq!(
            builder.config().build.output_dir,
            PathBuf::from("/tmp/elsewhere")
        );
    }

    #[test]
    fn test_site_builder_config() {
        let config = test_config();
        let builder = SiteBuilder::new(config);
        assert_eq!(builder.config().site.name, "Test Site");
    }

    #[test]
    fn test_site_builder_builder_chain() {
        let config = test_config();
        let builder = SiteBuilder::new(config).dry_run(true).include_drafts(true);

        assert!(builder.dry_run);
        assert!(builder.include_drafts);
    }

    fn processed_page(url_path: &str, aliases: Vec<String>) -> ProcessedPage {
        let route = RouteInfo::new(
            url_path.to_string(),
            PathBuf::from("posts/entry.md"),
            PathBuf::from("posts/entry/index.html"),
            RouteKind::Page,
        )
        .expect("valid test route");
        let page = Page {
            frontmatter: Frontmatter {
                aliases,
                ..Frontmatter::default()
            },
            raw_content: String::new(),
        };
        ProcessedPage {
            route,
            page,
            html_content: String::new(),
            toc: Vec::new(),
            hero_image: None,
        }
    }

    #[test]
    fn test_collect_aliases_maps_entries_and_skips_empty_pages() {
        let pages = vec![
            processed_page("/posts/plain/", Vec::new()),
            processed_page(
                "/posts/renamed/",
                vec!["/old-one".to_string(), "/old-two/".to_string()],
            ),
        ];

        let aliases = collect_aliases(&pages);

        assert_eq!(aliases.len(), 2);
        assert_eq!(aliases[0].alias_path, "/old-one/");
        assert_eq!(aliases[0].target_path, "/posts/renamed/");
        assert_eq!(aliases[1].alias_path, "/old-two/");
        assert_eq!(aliases[1].target_path, "/posts/renamed/");
    }

    #[test]
    fn test_site_builder_dry_run_builds_no_islands_fixture() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/no_islands_site");
        let report = SiteBuilder::from_dir(&fixture)
            .expect("load no_islands_site config")
            .dry_run(true)
            .build()
            .expect("dry-run build succeeds");

        assert!(report.pages_rendered > 0);
        assert!(report.sections_rendered > 0);
    }
}
