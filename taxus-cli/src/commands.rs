// generator/src/bin/taxus/commands.rs

use std::io::{self, BufRead, Write};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use taxus::error::GeneratorError;
use taxus::{BuildReport, CheckOptions, CheckReport, Finding, SiteBuilder};

use crate::check::check_external_links;
use crate::cli::LinkCheckMode;
use crate::error::{CommandError, InitError};
use crate::init::{InitOptions, InitReport, InitScaffolder, derive_site_name, is_directory_empty};

const DEFAULT_BASE_URL: &str = "https://example.com";

// ---------------------------------------------------------------------------
// Serve
// ---------------------------------------------------------------------------

pub struct ServeArgs {
    pub dir: PathBuf,
    pub host: IpAddr,
    pub port: u16,
    pub quiet: bool,
    pub open: bool,
    /// Include drafts in every rebuild (#40) — the dev server is the
    /// place to preview them.
    pub include_drafts: bool,
    /// Verbose build output in every rebuild (#40).
    pub verbose: bool,
}

pub async fn run_serve(args: &ServeArgs) -> Result<(), CommandError> {
    use crate::serve::{ChangeType, DevServer, DevServerConfig, RebuildFn, browsable_url};

    // Load config to get output directory
    let config = taxus::SiteConfig::from_dir(&args.dir)?;

    // Create server configuration
    let server_config = DevServerConfig::default()
        .with_host(args.host)
        .with_port(args.port)
        .with_output_dir(config.build.output_dir.clone())
        .with_site_dir(args.dir.clone())
        .with_open(args.open)
        .with_include_drafts(args.include_drafts)
        .with_source_dirs(vec![
            (config.build.content_dir.clone(), ChangeType::Content),
            (config.build.templates_dir.clone(), ChangeType::Template),
            (config.build.styles_dir.clone(), ChangeType::Style),
            (config.build.static_dir.clone(), ChangeType::Static),
            (args.dir.join("scripts"), ChangeType::Script),
        ]);

    // Capture what the rebuild needs in the closure
    let site_dir = args.dir.clone();
    let include_drafts = args.include_drafts;
    let verbose = args.verbose;

    let rebuild: RebuildFn = Arc::new(move || {
        taxus::SiteBuilder::from_dir(&site_dir)
            .map_err(|e| e.to_string())?
            .include_drafts(include_drafts)
            .verbose(verbose)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(())
    });

    if !args.quiet {
        tracing::info!("Starting development server...");
        tracing::info!("Site: {}", args.dir.display());
        tracing::info!("Output: {}", config.build.output_dir.display());
        tracing::info!("Host: {}", args.host);
        tracing::info!("Port: {}", args.port);
    }

    // Create and run the server
    let server = DevServer::new(server_config, rebuild);

    if !args.quiet {
        tracing::info!(
            "\n  Static site: {}",
            browsable_url(SocketAddr::new(args.host, args.port))
        );
        tracing::info!("  Press Ctrl+C to stop\n");
    }

    server.run().await?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Build
// ---------------------------------------------------------------------------

pub struct BuildArgs {
    pub dir: PathBuf,
    pub verbose: bool,
    pub include_drafts: bool,
    pub dry_run: bool,
    pub clean: bool,
    pub output: Option<PathBuf>,
}

pub fn run_build(args: &BuildArgs) -> Result<BuildReport, GeneratorError> {
    // Load config so we can apply the --output override before building
    let mut config = taxus::SiteConfig::from_dir(&args.dir)?;
    if let Some(ref output) = args.output {
        config.build.output_dir = output.clone();
    }

    // Clean if requested — create a temporary builder just for the clean step
    if args.clean {
        if args.verbose {
            tracing::info!("Cleaning output directory...");
        }
        SiteBuilder::new(config.clone()).clean()?;
    }

    // Build the site
    let report = SiteBuilder::new(config)
        .verbose(args.verbose)
        .dry_run(args.dry_run)
        .include_drafts(args.include_drafts)
        .build()?;

    Ok(report)
}

/// Write a serialized JSON [`BuildReport`] to `path`, creating parent
/// directories if needed.
pub fn write_report_file(report: &BuildReport, path: &Path) -> Result<(), GeneratorError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|source| GeneratorError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let mut json = report.to_json().map_err(|e| GeneratorError::Io {
        path: path.to_path_buf(),
        source: std::io::Error::other(e),
    })?;
    json.push('\n');

    std::fs::write(path, json).map_err(|source| GeneratorError::Io {
        path: path.to_path_buf(),
        source,
    })
}

// ---------------------------------------------------------------------------
// Check
// ---------------------------------------------------------------------------

pub struct CheckArgs {
    pub dir: PathBuf,
    pub links: Option<LinkCheckMode>,
    pub include_drafts: bool,
    pub timeout_secs: u64,
}

pub async fn run_check(args: &CheckArgs) -> CheckReport {
    let start = Instant::now();
    let config = match taxus::SiteConfig::from_dir(&args.dir) {
        Ok(cfg) => cfg,
        Err(e) => {
            return CheckReport::new(
                0,
                vec![Finding::error(
                    "config",
                    Some("site.toml".to_string()),
                    None,
                    None,
                    e.to_string(),
                )],
                start.elapsed().as_millis() as u64,
            );
        }
    };

    let options = CheckOptions {
        include_drafts: args.include_drafts,
        check_internal_links: args.links.is_some(),
        collect_external_links: matches!(args.links, Some(LinkCheckMode::All)),
    };

    let mut outcome = taxus::check::check_site(&config, &options);

    if matches!(args.links, Some(LinkCheckMode::All)) && !outcome.external_links.is_empty() {
        let external_findings = check_external_links(
            &outcome.external_links,
            Duration::from_secs(args.timeout_secs),
        )
        .await;
        outcome.report.extend(external_findings);
    }

    outcome.report.duration_ms = start.elapsed().as_millis() as u64;
    outcome.report
}

// ---------------------------------------------------------------------------
// Clean
// ---------------------------------------------------------------------------

pub fn run_clean(dir: &Path) -> Result<(), GeneratorError> {
    SiteBuilder::from_dir(dir)?.clean()
}

// ---------------------------------------------------------------------------
// Init
// ---------------------------------------------------------------------------

pub struct InitArgs {
    pub path: PathBuf,
    pub name: Option<String>,
    pub base_url: Option<String>,
    pub force: bool,
    pub islands: bool,
    pub agents: bool,
    pub typescript: bool,
}

pub fn run_init(args: &InitArgs) -> Result<InitReport, CommandError> {
    ensure_target_dir_ready(&args.path, args.force)?;
    let options = build_init_options(args);
    let report = InitScaffolder::new(options).scaffold(&args.path)?;
    Ok(report)
}

fn ensure_target_dir_ready(path: &Path, force: bool) -> Result<(), CommandError> {
    if force || is_directory_empty(path)? {
        return Ok(());
    }
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    confirm_non_empty_dir_with(path, &mut reader, &mut writer)?;
    Ok(())
}

fn confirm_non_empty_dir_with(
    path: &Path,
    reader: &mut impl BufRead,
    writer: &mut impl Write,
) -> Result<(), InitError> {
    write!(
        writer,
        "Directory '{}' is not empty. Continue? (y/N): ",
        path.display()
    )
    .ok();
    writer.flush().ok();

    let mut input = String::new();
    if reader.read_line(&mut input).is_ok() && is_affirmative(&input) {
        Ok(())
    } else {
        Err(InitError::Cancelled)
    }
}

fn is_affirmative(input: &str) -> bool {
    matches!(input.trim().to_lowercase().as_str(), "y" | "yes")
}

fn build_init_options(args: &InitArgs) -> InitOptions {
    let name = args
        .name
        .clone()
        .unwrap_or_else(|| derive_site_name(&args.path));
    let base_url = args
        .base_url
        .clone()
        .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());

    InitOptions::new(&name, &base_url)
        .with_force(args.force)
        .with_islands(args.islands)
        .with_agents(args.agents)
        .with_typescript(args.typescript)
}

// ---------------------------------------------------------------------------
// Routes
// ---------------------------------------------------------------------------

pub fn run_routes(dir: &Path) -> Result<(), GeneratorError> {
    use taxus::SiteConfig;
    use taxus::build::pipeline::discover_routes;

    let config = SiteConfig::from_dir(dir)?;
    // The same tree-derived registry the build runs on, so the listed
    // paths are the served URLs.
    let registry = discover_routes(&config)?;

    tracing::info!(
        "\nRoutes for \"{}\"\n─────────────────────────────────────────────────────",
        config.site.name
    );

    // Collect and sort routes for a stable display order
    let mut routes: Vec<_> = registry.iter().collect();
    routes.sort_by(|a, b| a.path.cmp(&b.path));

    for route in &routes {
        let kind = if route.is_section() {
            "section"
        } else {
            "page"
        };
        println!(
            "  [{kind:<7}]  {:<28}  {:<30}  {}",
            route.path,
            route.content_file.display(),
            route.output_file.display()
        );
    }

    let page_count = registry.pages().count();
    let section_count = registry.sections().count();
    println!("─────────────────────────────────────────────────────");
    println!(
        "  Total: {} route{} ({} page{}, {} section{})\n",
        routes.len(),
        if routes.len() == 1 { "" } else { "s" },
        page_count,
        if page_count == 1 { "" } else { "s" },
        section_count,
        if section_count == 1 { "" } else { "s" }
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use tempfile::TempDir;

    #[test]
    fn test_is_affirmative_accepts_y_and_yes_case_insensitively() {
        assert!(is_affirmative("y"));
        assert!(is_affirmative("Y"));
        assert!(is_affirmative("yes"));
        assert!(is_affirmative("  YES \n"));
        assert!(!is_affirmative("n"));
        assert!(!is_affirmative(""));
        assert!(!is_affirmative("maybe"));
    }

    #[test]
    fn test_confirm_non_empty_dir_with_prompts_and_handles_responses() {
        let path = Path::new("existing-site");

        let mut out = Vec::new();
        let mut reader = Cursor::new("YES\r\n".as_bytes());
        assert!(confirm_non_empty_dir_with(path, &mut reader, &mut out).is_ok());
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "Directory 'existing-site' is not empty. Continue? (y/N): "
        );

        let mut out = Vec::new();
        let mut reader = Cursor::new("n\n".as_bytes());
        assert!(matches!(
            confirm_non_empty_dir_with(path, &mut reader, &mut out),
            Err(InitError::Cancelled)
        ));

        let mut out = Vec::new();
        let mut reader = Cursor::new("".as_bytes());
        assert!(matches!(
            confirm_non_empty_dir_with(path, &mut reader, &mut out),
            Err(InitError::Cancelled)
        ));
    }

    #[test]
    fn test_build_init_options_uses_defaults_when_omitted() {
        let args = InitArgs {
            path: PathBuf::from("/tmp/my-blog"),
            name: None,
            base_url: None,
            force: false,
            islands: true,
            agents: false,
            typescript: true,
        };
        let options = build_init_options(&args);
        assert_eq!(options.name, "my-blog");
        assert_eq!(options.base_url, DEFAULT_BASE_URL);
        assert!(!options.force);
        assert!(options.islands);
        assert!(!options.agents);
        assert!(options.typescript);
    }

    #[test]
    fn test_run_init_scaffolds_empty_and_forced_non_empty_dirs() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("existing.txt"), "keep").unwrap();

        let report = run_init(&InitArgs {
            path: dir.path().to_path_buf(),
            name: Some("Forced Site".to_string()),
            base_url: Some("https://forced.example.com".to_string()),
            force: true,
            islands: false,
            agents: true,
            typescript: false,
        })
        .unwrap();

        assert_eq!(report.files_created, 18);
        assert!(dir.path().join("existing.txt").exists());
        assert!(dir.path().join("site.toml").exists());
    }
}
