// generator/src/bin/taxus/cli.rs
//
//! The taxus command-line interface.
//!
//! # Where the help text comes from
//!
//! Most subcommand help is a doc comment on the variant, which clap picks up
//! via `#[derive(Parser)]`. The `init` subcommand is the exception: the table of
//! files it creates is derived from the scaffold manifest at *runtime* via
//! [`init_layout`], because clap's derive needs the text at compile time and the
//! manifest is built from `include_str!` and a `const` list — neither available as
//! a doc comment. Deriving it means the help and the scaffolder cannot drift.
use clap::{Parser, Subcommand, ValueEnum};
use std::net::IpAddr;
use std::path::PathBuf;

/// Output format for the `taxus build` summary report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum ReportFormat {
    /// Human-readable terminal summary (default).
    #[default]
    Human,
    /// Machine-readable JSON report printed to stdout.
    Json,
}

/// Link validation mode for `taxus check --links`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum LinkCheckMode {
    /// Validate internal links against the Site Tree and static/co-located assets.
    Internal,
    /// Validate internal links and external HTTP/HTTPS links (with timeouts).
    All,
}

/// Output format for `taxus check`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum CheckOutputFormat {
    /// Human-readable text findings (default).
    #[default]
    Text,
    /// Machine-readable JSON report printed to stdout.
    Json,
}

#[cfg(feature = "typescript")]
const TAXUS_VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), " (TypeScript enabled)");
#[cfg(not(feature = "typescript"))]
const TAXUS_VERSION: &str = env!("CARGO_PKG_VERSION");

/// A static site generator founded in Tera with WebAssembly islands.
///
/// taxus turns Markdown content and Tera templates into a fully static website.
/// Configuration is read from site.toml in the site root directory.
///
/// Quick start:
///   taxus init my-site          # scaffold a new site
///   cd my-site
///   taxus build                  # generate output in dist/
#[derive(Parser)]
#[command(name = "taxus")]
#[command(about = "A Yew-based static site generator")]
#[command(version = TAXUS_VERSION)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Build the static site from Markdown content and templates.
    ///
    /// Reads site.toml from DIR, discovers all .md files in the content
    /// directory, renders them through Tera HTML templates, compiles SCSS
    /// stylesheets, copies static files, and writes the result to the output
    /// directory (default: dist/).
    ///
    /// Examples:
    ///   taxus build
    ///   taxus build --verbose
    ///   taxus build --dir ./my-site --include-drafts
    ///   taxus build --clean --verbose
    ///   taxus build --dry-run
    ///   taxus build --output /tmp/preview
    Build {
        /// Root directory of the site (must contain site.toml).
        ///
        /// Defaults to the current working directory. Use this when running
        /// the tool from outside the site directory.
        #[arg(short, long, default_value = ".", value_name = "PATH")]
        dir: PathBuf,

        /// Print detailed progress for each build stage.
        ///
        /// Shows route discovery, template loading, per-page rendering,
        /// asset processing, and file writing. Mutually exclusive with --quiet.
        #[arg(short, long, conflicts_with = "quiet")]
        verbose: bool,

        /// Suppress all output except errors.
        ///
        /// Only error messages are printed; the build summary is suppressed.
        /// Mutually exclusive with --verbose.
        #[arg(short, long, conflicts_with = "verbose")]
        quiet: bool,

        /// Include pages marked `draft = true` in frontmatter.
        ///
        /// Draft pages are excluded by default, allowing you to commit
        /// works-in-progress without publishing them.
        #[arg(long)]
        include_drafts: bool,

        /// Simulate the build without writing any output files.
        ///
        /// All build stages run normally (content is parsed, templates are
        /// rendered) but no files are created or modified. Useful for
        /// checking for errors before a real build.
        #[arg(long)]
        dry_run: bool,

        /// Remove all files from the output directory before building.
        ///
        /// Equivalent to running `taxus clean` then `taxus build`.
        #[arg(long)]
        clean: bool,

        /// Override the output directory from site.toml.
        ///
        /// Useful for generating a preview build in a temporary location
        /// without permanently changing site.toml.
        #[arg(short = 'o', long, value_name = "PATH")]
        output: Option<PathBuf>,

        /// Format for the build report printed to stdout.
        ///
        /// Defaults to `human`. Pass `--report json` for a machine-readable
        /// JSON report on stdout (diagnostic logs are routed to stderr).
        #[arg(long, value_enum, default_value_t = ReportFormat::Human)]
        report: ReportFormat,

        /// Write the machine-readable JSON build report to PATH.
        ///
        /// Composes with both `--report human` and `--report json`, as well as
        /// `--dry-run`.
        #[arg(long, value_name = "PATH")]
        report_file: Option<PathBuf>,
    },

    /// Validate frontmatter, shortcodes, templates, and links without writing dist/.
    ///
    /// Inspects the site read-only and reports structured findings. Exits with
    /// status 0 when there are no error findings, and non-zero otherwise. Never
    /// creates or modifies the output directory.
    ///
    /// Examples:
    ///   taxus check
    ///   taxus check --dir ./my-site --links
    ///   taxus check --links=all --output json
    Check {
        /// Root directory of the site (must contain site.toml).
        #[arg(short, long, default_value = ".", value_name = "PATH")]
        dir: PathBuf,

        /// Check links in Markdown content.
        ///
        /// Pass `--links` (or `--links=internal`) to validate internal links
        /// against Site Tree membership. Pass `--links=all` to also probe
        /// external HTTP/HTTPS links with timeouts.
        #[arg(
            long,
            value_enum,
            num_args = 0..=1,
            default_missing_value = "internal",
            require_equals = true,
            value_name = "MODE"
        )]
        links: Option<LinkCheckMode>,

        /// Output format for check findings (`text` or `json`).
        #[arg(long, value_enum, default_value_t = CheckOutputFormat::Text)]
        output: CheckOutputFormat,

        /// Include pages marked `draft = true` in validation.
        #[arg(long)]
        include_drafts: bool,

        /// Per-request timeout in seconds for external links (`--links=all`).
        #[arg(long, default_value_t = 10, value_name = "SECONDS")]
        timeout: u64,
    },

    /// Remove all generated files from the output directory.
    ///
    /// Deletes the output directory configured in site.toml (default: dist/).
    /// Does not affect content, templates, or styles.
    ///
    /// Examples:
    ///   taxus clean
    ///   taxus clean --dir ./my-site
    Clean {
        /// Root directory of the site (must contain site.toml).
        #[arg(short, long, default_value = ".", value_name = "PATH")]
        dir: PathBuf,
    },

    /// Initialize a new site with a default directory structure.
    ///
    /// Creates a layout in PATH (defaults to the current directory). The table at
    /// the end of this help is generated from the scaffold manifest, so it always
    /// matches what `taxus init` actually writes (#111).
    ///
    /// Examples:
    ///   taxus init
    ///   taxus init my-site
    ///   taxus init my-site --name "My Blog" --base-url `<https://myblog.com>`
    ///   taxus init my-site --force
    #[command(after_help = init_layout())]
    Init {
        /// Directory to initialize (defaults to the current directory).
        ///
        /// The directory will be created if it does not exist.
        #[arg(default_value = ".", value_name = "PATH")]
        path: PathBuf,

        /// Site name used in templates and site.toml.
        ///
        /// Defaults to the directory name, or "My Site" when initializing
        /// the current directory.
        #[arg(short, long, value_name = "NAME")]
        name: Option<String>,

        /// Base URL for the site (must start with http:// or https://).
        ///
        /// Used in site.toml and available as `{{ site.base_url }}` in templates.
        /// Defaults to <https://example.com>.
        #[arg(short = 'u', long, value_name = "URL")]
        base_url: Option<String>,

        /// Initialize even if the directory is not empty.
        ///
        /// Without this flag, taxus will prompt for confirmation before
        /// initializing a non-empty directory. Existing files are never
        /// overwritten.
        #[arg(short, long)]
        force: bool,

        /// Disable islands support for a plain Tera/Markdown scaffold.
        ///
        /// By default, taxus initializes a site with WASM islands enabled: the
        /// generated `base.html` includes the WASM hydration script and the
        /// section template demonstrates a `Counter` island. Pass this flag to
        /// generate a plain scaffold with no Yew/WASM hydration.
        #[arg(long)]
        no_islands: bool,

        /// Omit the scaffolded `AGENTS.md` file.
        ///
        /// By default, taxus writes an `AGENTS.md` at the site root teaching
        /// AI coding agents the build/verify loop and site conventions. Pass
        /// this flag to skip creating it.
        #[arg(long)]
        no_agents: bool,

        /// Enable the bundled TypeScript type-check and browser-JS compile step.
        #[arg(long)]
        typescript: bool,
    },

    /// List all routes that would be discovered from the content directory.
    ///
    /// Reads site.toml and walks the content directory to show which URL paths
    /// would be generated, which content files they map to, and which output
    /// files they would produce. No files are written.
    ///
    /// Examples:
    ///   taxus routes
    ///   taxus routes --dir ./my-site
    Routes {
        /// Root directory of the site (must contain site.toml).
        #[arg(short, long, default_value = ".", value_name = "PATH")]
        dir: PathBuf,
    },

    /// Start a development server with live reload.
    ///
    /// Serves the output directory and watches for file changes. When content,
    /// templates, styles, or configuration files change, the site is rebuilt
    /// and connected browsers are automatically reloaded via WebSocket.
    ///
    /// By default the server listens on 127.0.0.1 only, so it is reachable
    /// from this machine and nothing else. Pass --host 0.0.0.0 to expose it
    /// on your local network, e.g. to test the site on a phone.
    ///
    /// Examples:
    ///   taxus serve
    ///   taxus serve --dir ./my-site
    ///   taxus serve --port 8080
    ///   taxus serve --host 0.0.0.0
    ///   taxus serve --dir ./my-site --open
    Serve {
        /// Root directory of the site (must contain site.toml).
        #[arg(short, long, default_value = ".", value_name = "PATH")]
        dir: PathBuf,

        /// IP address to listen on.
        ///
        /// Defaults to loopback (127.0.0.1) so the server is only reachable
        /// from this machine. Use 0.0.0.0 (or :: for IPv6) to accept
        /// connections from other devices on your network.
        #[arg(long, default_value = "127.0.0.1", value_name = "ADDR")]
        host: IpAddr,

        /// Port to listen on.
        #[arg(short, long, default_value = "3000")]
        port: u16,

        /// Print detailed progress for each build stage.
        #[arg(short, long, conflicts_with = "quiet")]
        verbose: bool,

        /// Suppress all output except errors.
        #[arg(short, long, conflicts_with = "verbose")]
        quiet: bool,

        /// Open the site in a browser after starting the server.
        #[arg(short, long)]
        open: bool,

        /// Include draft pages in every rebuild — the dev server is the
        /// place to preview drafts before publishing.
        #[arg(long)]
        include_drafts: bool,
    },
}

/// The file table printed at the end of `taxus init --help`.
///
/// Built from [`crate::init::manifest`], the same source the scaffolder walks
/// when writing files. The hardcoded list this replaces was already wrong: it
/// named eight of the seventeen files `init` writes, and none of the six taxonomy
/// templates. Deriving it makes the table correct by construction.
///
/// Clap evaluates `after_help` at runtime. A doc comment could not, because the
/// manifest is assembled from `include_str!` and a `const` list — neither of
/// which can be expanded into a doc comment.
fn init_layout() -> String {
    let layout = crate::init::manifest::layout();

    // Compute the column width rather than hardcoding it, so a newly added file
    // cannot silently break the alignment.
    let width = layout.iter().map(|(path, _)| path.len()).max().unwrap_or(0);

    let mut out = String::from("\nCreates the following files:\n\n");
    for (path, description) in &layout {
        out.push_str(&format!("  {path:<width$}  {description}\n", width = width));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn parse_serve(args: &[&str]) -> Result<(IpAddr, u16), clap::Error> {
        let cli = Cli::try_parse_from(args)?;
        match cli.command {
            Commands::Serve { host, port, .. } => Ok((host, port)),
            _ => panic!("expected the serve subcommand"),
        }
    }

    #[test]
    fn serve_defaults_to_loopback_host() {
        let (host, port) = parse_serve(&["taxus", "serve"]).unwrap();
        assert_eq!(host, IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert_eq!(port, 3000);
    }

    #[test]
    fn serve_accepts_explicit_host() {
        let (host, _) = parse_serve(&["taxus", "serve", "--host", "0.0.0.0"]).unwrap();
        assert_eq!(host, IpAddr::V4(Ipv4Addr::UNSPECIFIED));

        let (host, port) =
            parse_serve(&["taxus", "serve", "--host", "::1", "--port", "8080"]).unwrap();
        assert_eq!(host, "::1".parse::<IpAddr>().unwrap());
        assert_eq!(port, 8080);
    }

    #[test]
    fn serve_rejects_invalid_host() {
        let err = parse_serve(&["taxus", "serve", "--host", "not-an-ip"]).unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::ValueValidation);
    }

    #[test]
    fn init_defaults_include_islands_and_agents() {
        let cli = Cli::try_parse_from(["taxus", "init", "my-site"]).unwrap();
        match cli.command {
            Commands::Init {
                no_islands,
                no_agents,
                typescript,
                ..
            } => {
                assert!(!no_islands);
                assert!(!no_agents);
                assert!(!typescript);
            }
            _ => panic!("expected the init subcommand"),
        }
    }

    #[test]
    fn init_accepts_no_agents_and_no_islands_flags() {
        let cli = Cli::try_parse_from(["taxus", "init", "my-site", "--no-agents", "--no-islands"])
            .unwrap();
        match cli.command {
            Commands::Init {
                no_islands,
                no_agents,
                ..
            } => {
                assert!(no_islands);
                assert!(no_agents);
            }
            _ => panic!("expected the init subcommand"),
        }
    }

    #[test]
    fn build_report_flags_default_and_parse() {
        let cli = Cli::try_parse_from(["taxus", "build"]).unwrap();
        match cli.command {
            Commands::Build {
                report,
                report_file,
                ..
            } => {
                assert_eq!(report, ReportFormat::Human);
                assert!(report_file.is_none());
            }
            _ => panic!("expected the build subcommand"),
        }

        let cli = Cli::try_parse_from([
            "taxus",
            "build",
            "--report",
            "json",
            "--report-file",
            "build-report.json",
            "--dry-run",
        ])
        .unwrap();
        match cli.command {
            Commands::Build {
                report,
                report_file,
                dry_run,
                ..
            } => {
                assert_eq!(report, ReportFormat::Json);
                assert_eq!(report_file, Some(PathBuf::from("build-report.json")));
                assert!(dry_run);
            }
            _ => panic!("expected the build subcommand"),
        }

        let err = Cli::try_parse_from(["taxus", "build", "--report", "xml"])
            .err()
            .unwrap();
        assert_eq!(err.kind(), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn check_flags_default_and_parse_links_variants() {
        let cli = Cli::try_parse_from(["taxus", "check"]).unwrap();
        match cli.command {
            Commands::Check {
                links,
                output,
                include_drafts,
                timeout,
                ..
            } => {
                assert!(links.is_none());
                assert_eq!(output, CheckOutputFormat::Text);
                assert!(!include_drafts);
                assert_eq!(timeout, 10);
            }
            _ => panic!("expected the check subcommand"),
        }

        let cli = Cli::try_parse_from(["taxus", "check", "--links", "--output", "json"]).unwrap();
        match cli.command {
            Commands::Check { links, output, .. } => {
                assert_eq!(links, Some(LinkCheckMode::Internal));
                assert_eq!(output, CheckOutputFormat::Json);
            }
            _ => panic!("expected the check subcommand"),
        }

        let cli = Cli::try_parse_from([
            "taxus",
            "check",
            "--links=all",
            "--output",
            "json",
            "--timeout",
            "5",
        ])
        .unwrap();
        match cli.command {
            Commands::Check {
                links,
                output,
                timeout,
                ..
            } => {
                assert_eq!(links, Some(LinkCheckMode::All));
                assert_eq!(output, CheckOutputFormat::Json);
                assert_eq!(timeout, 5);
            }
            _ => panic!("expected the check subcommand"),
        }
    }
}
