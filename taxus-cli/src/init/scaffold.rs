// generator/src/init/scaffold.rs
//
//! Site scaffolding: writes the files named in the [manifest].
//!
//! Nothing here decides *what* a new site contains — that is the manifest's
//! job, and this module only writes what it lists (#111).
use super::manifest;
use super::{InitOptions, InitReport};
use crate::error::{InitError, InitResult};
use std::path::Path;

/// Scaffolder for creating new site structures.
pub struct InitScaffolder {
    options: InitOptions,
}

impl InitScaffolder {
    /// Create a new scaffolder with the given options.
    pub fn new(options: InitOptions) -> Self {
        Self { options }
    }

    /// Get the options.
    pub fn options(&self) -> &InitOptions {
        &self.options
    }

    /// Scaffold a new site at the given path.
    ///
    /// This creates the directory structure and all default files.
    pub fn scaffold(&self, path: &Path) -> InitResult<InitReport> {
        // Validate options first
        self.options.validate()?;

        // Create the base directory if it doesn't exist
        if !path.exists() {
            std::fs::create_dir_all(path).map_err(|e| InitError::DirectoryCreation {
                path: path.to_path_buf(),
                source: e,
            })?;
        }

        let mut report = InitReport::new(path.to_path_buf());

        // Create directory structure
        self.create_directories(path, &mut report)?;

        // Create files
        self.create_files(path, &mut report)?;

        Ok(report)
    }

    /// Create the directory structure.
    ///
    /// The list is [`manifest::DIRECTORIES`](super::manifest::DIRECTORIES).
    fn create_directories(&self, path: &Path, report: &mut InitReport) -> InitResult<()> {
        for (dir, _) in manifest::DIRECTORIES {
            let dir_path = path.join(dir);
            if !dir_path.exists() {
                std::fs::create_dir_all(&dir_path).map_err(|e| InitError::DirectoryCreation {
                    path: dir_path.clone(),
                    source: e,
                })?;
                report.directories_created += 1;
                report.created_dirs.push(dir_path);
            }
        }

        Ok(())
    }

    /// Create all scaffolded files.
    ///
    /// The file list and templates live in [`manifest`]: page/section/taxonomy
    /// templates come from [`manifest::TEMPLATES`], config/index templates are
    /// rendered via [`manifest::render_site_config`] and
    /// [`manifest::render_index_content`], and the remaining entries come from
    /// [`manifest::OTHER_FILES`].
    fn create_files(&self, path: &Path, report: &mut InitReport) -> InitResult<()> {
        // Resolve optional script placeholders as well as islands.
        for template in manifest::TEMPLATES {
            let contents = manifest::resolve_with_typescript(
                template,
                self.options.islands,
                self.options.typescript,
            );
            self.write_if_absent(
                &path.join("templates").join(template.name),
                contents.as_ref(),
                report,
            )?;
        }

        // site.toml and content/_index.md are manifest-backed templates that
        // interpolate site options before writing.
        self.create_site_config(path, report)?;
        self.create_index_content(path, report)?;
        if self.options.typescript {
            self.create_typescript_files(path, report)?;
        }

        // Stylesheets and static files: copied verbatim from init/styles/ and
        // the bytes below.
        self.create_stylesheet(path, report)?;
        self.create_static_files(path, report)?;
        if self.options.agents {
            self.create_agents_md(path, report)?;
        }

        Ok(())
    }

    /// Create the site.toml configuration file.
    fn create_site_config(&self, path: &Path, report: &mut InitReport) -> InitResult<()> {
        let content = manifest::render_site_config(&self.options);
        self.write_if_absent(&path.join("site.toml"), &content, report)
    }

    /// Create the content/_index.md file.
    fn create_index_content(&self, path: &Path, report: &mut InitReport) -> InitResult<()> {
        let content = manifest::render_index_content(&self.options);
        self.write_if_absent(&path.join("content/_index.md"), &content, report)
    }

    /// Write a file unless it is already there.
    ///
    /// Never overwrites: `taxus init` into a populated directory is additive,
    /// which is why the CLI warns but does not stop.
    fn write_if_absent(
        &self,
        path: &Path,
        contents: &str,
        report: &mut InitReport,
    ) -> InitResult<()> {
        if path.exists() {
            return Ok(());
        }
        std::fs::write(path, contents).map_err(|e| InitError::FileWrite {
            path: path.to_path_buf(),
            source: e,
        })?;
        report.files_created += 1;
        report.created_files.push(path.to_path_buf());
        Ok(())
    }

    /// Create the main.scss stylesheet and associated dark/light syntax highlighting stylesheets.
    fn create_stylesheet(&self, path: &Path, report: &mut InitReport) -> InitResult<()> {
        let styles_path_main = path.join("styles/main.scss");
        let styles_path_highlight_dark = path.join("styles/_highlight-dark.scss");
        let styles_path_highlight_light = path.join("styles/_highlight-light.scss");

        let styles_main = include_str!("styles/_main.scss");
        let styles_highlight_dark = include_str!("styles/_highlight-dark.scss");
        let styles_highlight_light = include_str!("styles/_highlight-light.scss");

        if styles_path_main.exists() {
            return Ok(()); // Don't overwrite existing styles
        }

        std::fs::write(&styles_path_main, styles_main).map_err(|e| InitError::FileWrite {
            path: styles_path_main.clone(),
            source: e,
        })?;
        report.files_created += 1;
        report.created_files.push(styles_path_main);

        std::fs::write(&styles_path_highlight_dark, styles_highlight_dark).map_err(|e| {
            InitError::FileWrite {
                path: styles_path_highlight_dark.clone(),
                source: e,
            }
        })?;
        report.files_created += 1;
        report.created_files.push(styles_path_highlight_dark);

        std::fs::write(&styles_path_highlight_light, styles_highlight_light).map_err(|e| {
            InitError::FileWrite {
                path: styles_path_highlight_light.clone(),
                source: e,
            }
        })?;
        report.files_created += 1;
        report.created_files.push(styles_path_highlight_light);
        Ok(())
    }

    /// Create TypeScript starter files for `taxus init --typescript`.
    fn create_typescript_files(&self, path: &Path, report: &mut InitReport) -> InitResult<()> {
        let scripts_dir = path.join("scripts");
        if !scripts_dir.exists() {
            std::fs::create_dir_all(&scripts_dir).map_err(|source| {
                InitError::DirectoryCreation {
                    path: scripts_dir.clone(),
                    source,
                }
            })?;
            report.directories_created += 1;
            report.created_dirs.push(scripts_dir);
        }

        for (relative, _, contents) in manifest::TYPESCRIPT_FILES {
            self.write_if_absent(&path.join(relative), contents, report)?;
        }
        Ok(())
    }

    /// Create JavaScript-mode static files and the favicon.
    ///
    /// `scripts.js` is read from `init/static/` like the other copied assets,
    /// but is omitted when the TypeScript scaffold is selected. `favicon.png`
    /// stays a byte array: it is binary, and a 1x1 transparent
    /// pixel is a placeholder the user replaces immediately, so a literal in
    /// the source says more than a file on disk would.
    fn create_static_files(&self, path: &Path, report: &mut InitReport) -> InitResult<()> {
        if !self.options.typescript {
            let scripts = include_str!("static/scripts.js");
            self.write_if_absent(&path.join("static/scripts.js"), scripts, report)?;
        }

        // Create favicon.png (a minimal 16x16 PNG)
        let favicon_path = path.join("static/favicon.png");
        if !favicon_path.exists() {
            // Minimal valid PNG: 1x1 transparent pixel
            let favicon_bytes: &[u8] = &[
                0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG signature
                0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, // IHDR chunk
                0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, // 1x1 dimensions
                0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, // 8-bit RGBA
                0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, // IDAT chunk
                0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D,
                0xB4, 0x00, // compressed data
                0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, // IEND chunk
                0x42, 0x60, 0x82,
            ];
            std::fs::write(&favicon_path, favicon_bytes).map_err(|e| InitError::FileWrite {
                path: favicon_path.clone(),
                source: e,
            })?;
            report.files_created += 1;
            report.created_files.push(favicon_path);
        }

        Ok(())
    }

    fn create_agents_md(&self, path: &Path, report: &mut InitReport) -> InitResult<()> {
        let agents_md = manifest::render_agents_md(&self.options);
        self.write_if_absent(&path.join("AGENTS.md"), &agents_md, report)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::InitError;
    use tempfile::TempDir;

    fn test_options() -> InitOptions {
        InitOptions::new("Test Site", "https://test.example.com")
    }

    #[test]
    fn test_scaffolder_new() {
        let options = test_options();
        let scaffolder = InitScaffolder::new(options.clone());
        assert_eq!(scaffolder.options().name, options.name);
    }

    #[test]
    fn test_scaffold_creates_directories() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        let report = scaffolder.scaffold(temp_dir.path()).unwrap();

        assert!(temp_dir.path().join("content").exists());
        assert!(temp_dir.path().join("templates").exists());
        assert!(temp_dir.path().join("static").exists());
        assert!(temp_dir.path().join("styles").exists());
        assert_eq!(report.directories_created, 4);
    }

    #[test]
    fn test_scaffold_creates_site_config() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        scaffolder.scaffold(temp_dir.path()).unwrap();

        let config_path = temp_dir.path().join("site.toml");
        assert!(config_path.exists());

        let content = std::fs::read_to_string(config_path).unwrap();
        assert!(content.contains("Test Site"));
        assert!(content.contains("https://test.example.com"));
    }

    #[test]
    fn test_scaffold_creates_index_content() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        scaffolder.scaffold(temp_dir.path()).unwrap();

        let index_path = temp_dir.path().join("content/_index.md");
        assert!(index_path.exists());

        let content = std::fs::read_to_string(index_path).unwrap();
        assert!(content.contains("+++"));
        assert!(content.contains("title = \"Home\""));
    }

    #[test]
    fn test_scaffold_creates_templates() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        scaffolder.scaffold(temp_dir.path()).unwrap();

        assert!(temp_dir.path().join("templates/base.html").exists());
        assert!(temp_dir.path().join("templates/page.html").exists());
        assert!(temp_dir.path().join("templates/section.html").exists());
        assert!(temp_dir.path().join("templates/404.html").exists());
        assert!(temp_dir.path().join("templates/tags.html").exists());
        assert!(temp_dir.path().join("templates/categories.html").exists());
        assert!(temp_dir.path().join("templates/series.html").exists());
        assert!(temp_dir.path().join("templates/tags_term.html").exists());
        assert!(
            temp_dir
                .path()
                .join("templates/categories_term.html")
                .exists()
        );
        assert!(temp_dir.path().join("templates/series_term.html").exists());
    }

    #[test]
    fn test_scaffold_creates_stylesheet() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        scaffolder.scaffold(temp_dir.path()).unwrap();

        let styles_path = temp_dir.path().join("styles/main.scss");
        assert!(styles_path.exists());

        let content = std::fs::read_to_string(styles_path).unwrap();
        assert!(content.contains("box-sizing"));
        assert!(content.contains("highlight-light"));
    }

    #[test]
    fn test_scaffold_creates_highlight_themes() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        scaffolder.scaffold(temp_dir.path()).unwrap();

        let dark = temp_dir.path().join("styles/_highlight-dark.scss");
        let light = temp_dir.path().join("styles/_highlight-light.scss");

        assert!(dark.exists());
        assert!(light.exists());

        let dark_content = std::fs::read_to_string(dark).unwrap();
        assert!(dark_content.contains("hl-keyword"));

        let light_content = std::fs::read_to_string(light).unwrap();
        assert!(light_content.contains("hl-keyword"));
    }

    #[test]
    fn test_scaffold_creates_static_files() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        scaffolder.scaffold(temp_dir.path()).unwrap();

        assert!(temp_dir.path().join("static/scripts.js").exists());
        assert!(temp_dir.path().join("static/favicon.png").exists());
        let base = std::fs::read_to_string(temp_dir.path().join("templates/base.html")).unwrap();
        assert!(base.contains("<script src=\"/static/scripts.js\"></script>"));
    }

    #[test]
    fn test_typescript_scaffold_is_opt_in_and_complete() {
        let temp_dir = TempDir::new().unwrap();
        let options = test_options().with_typescript(true);
        let report = InitScaffolder::new(options)
            .scaffold(temp_dir.path())
            .unwrap();

        assert!(temp_dir.path().join("tsconfig.json").is_file());
        assert!(temp_dir.path().join("scripts/main.ts").is_file());
        assert!(temp_dir.path().join("scripts/greeting.ts").is_file());
        let tsconfig = std::fs::read_to_string(temp_dir.path().join("tsconfig.json")).unwrap();
        assert!(tsconfig.contains("\"noEmit\": false"));
        assert!(tsconfig.contains("\"sourceMap\": true"));
        assert!(!temp_dir.path().join("static/scripts.js").exists());
        let site_config = std::fs::read_to_string(temp_dir.path().join("site.toml")).unwrap();
        assert!(site_config.contains("[typescript]"));
        assert!(site_config.contains("enabled = true"));
        let base = std::fs::read_to_string(temp_dir.path().join("templates/base.html")).unwrap();
        assert!(base.contains("/static/ts/main.js"));
        assert!(!base.contains("/static/scripts.js"));
        assert_eq!(report.files_created, 20);
        assert_eq!(report.directories_created, 5);
    }

    #[test]
    fn test_typescript_scaffold_is_not_enabled_by_default() {
        let temp_dir = TempDir::new().unwrap();
        InitScaffolder::new(test_options())
            .scaffold(temp_dir.path())
            .unwrap();

        assert!(!temp_dir.path().join("tsconfig.json").exists());
        assert!(!temp_dir.path().join("scripts").exists());
        let site_config = std::fs::read_to_string(temp_dir.path().join("site.toml")).unwrap();
        assert!(!site_config.contains("[typescript]"));
        let base = std::fs::read_to_string(temp_dir.path().join("templates/base.html")).unwrap();
        assert!(!base.contains("{{ typescript_script }}"));
        assert!(!base.contains("/static/ts/main.js"));
        assert!(base.contains("/static/scripts.js"));
    }

    #[test]
    fn test_scaffold_creates_agents_md() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        scaffolder.scaffold(temp_dir.path()).unwrap();

        assert!(temp_dir.path().join("AGENTS.md").exists());
    }

    #[test]
    fn test_scaffold_creates_agents_md_content() {
        let temp_dir = TempDir::new().unwrap();
        let options = test_options();
        let scaffolder = InitScaffolder::new(options.clone());

        scaffolder.scaffold(temp_dir.path()).unwrap();

        let expected_agents_md_contents = manifest::render_agents_md(&options);
        let agents_md_contents =
            std::fs::read_to_string(temp_dir.path().join("AGENTS.md")).unwrap();
        assert_eq!(expected_agents_md_contents, agents_md_contents);
    }

    #[test]
    fn test_scaffold_without_agents_omits_agents_md() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options().without_agents());

        let report = scaffolder.scaffold(temp_dir.path()).unwrap();

        assert!(!temp_dir.path().join("AGENTS.md").exists());
        assert_eq!(report.files_created, 17);
    }

    #[test]
    fn test_scaffold_does_not_overwrite_existing_agents_md() {
        let temp_dir = TempDir::new().unwrap();
        let agents_path = temp_dir.path().join("AGENTS.md");
        std::fs::write(&agents_path, "# Custom AGENTS.md\n").unwrap();

        InitScaffolder::new(test_options())
            .scaffold(temp_dir.path())
            .unwrap();

        let content = std::fs::read_to_string(agents_path).unwrap();
        assert_eq!(content, "# Custom AGENTS.md\n");
    }

    #[test]
    fn test_scaffold_without_islands_adapts_agents_md() {
        let temp_dir = TempDir::new().unwrap();
        InitScaffolder::new(test_options().without_islands())
            .scaffold(temp_dir.path())
            .unwrap();

        let content = std::fs::read_to_string(temp_dir.path().join("AGENTS.md")).unwrap();
        assert!(!content.contains("## Islands and search"));
        assert!(!content.contains("SearchBox"));
        assert!(!content.contains("Yew"));
    }

    #[test]
    fn test_scaffold_locates_agents_md_in_root() {
        let temp_dir = TempDir::new().unwrap();
        let new_site_path = temp_dir.path().join("new-site");

        let scaffolder = InitScaffolder::new(test_options());

        scaffolder.scaffold(&new_site_path).unwrap();

        assert!(new_site_path.exists());
        assert!(new_site_path.join("AGENTS.md").exists());
    }

    #[test]
    fn test_scaffold_report_counts() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        let report = scaffolder.scaffold(temp_dir.path()).unwrap();

        // 4 directories + 12 core files (site.toml, _index.md, base.html, page.html, section.html, 404.html, tags_term.html, categories_term.html, series_term.html, main.scss, scripts.js, favicon.png)
        // Note: _highlight-dark.scss and _highlight-light.scss are also created but counted as part of the stylesheet set
        assert_eq!(report.directories_created, 4);
        assert_eq!(report.files_created, 18);
    }

    #[test]
    fn test_scaffold_does_not_overwrite_config() {
        let temp_dir = TempDir::new().unwrap();
        let scaffolder = InitScaffolder::new(test_options());

        // Create an existing config
        let config_path = temp_dir.path().join("site.toml");
        std::fs::write(&config_path, "existing content").unwrap();

        scaffolder.scaffold(temp_dir.path()).unwrap();

        let content = std::fs::read_to_string(config_path).unwrap();
        assert_eq!(content, "existing content");
    }

    #[test]
    fn test_scaffold_validates_options() {
        let temp_dir = TempDir::new().unwrap();
        let invalid_options = InitOptions::new("", "https://test.example.com");
        let scaffolder = InitScaffolder::new(invalid_options);

        let result = scaffolder.scaffold(temp_dir.path());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, InitError::InvalidName(_)));
    }

    #[test]
    fn test_scaffold_creates_base_directory() {
        let temp_dir = TempDir::new().unwrap();
        let new_site_path = temp_dir.path().join("new-site");

        let scaffolder = InitScaffolder::new(test_options());
        let report = scaffolder.scaffold(&new_site_path).unwrap();

        assert!(new_site_path.exists());
        assert_eq!(report.path, new_site_path);
    }
}
