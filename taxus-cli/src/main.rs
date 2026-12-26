// generator/src/bin/taxus/main.rs

//! Taxus - A static site generator with Tera and Yew.
//!
//! This is the CLI binary for the static site generator.
//! It uses the generator library to build static sites from Markdown content.

use clap::Parser;
use std::path::Path;
use std::process::ExitCode;
use taxus_cli::check::format_check_report_text;
use taxus_cli::cli::{CheckOutputFormat, Cli, Commands, ReportFormat};
use taxus_cli::commands::{
    BuildArgs, CheckArgs, InitArgs, ServeArgs, run_build, run_check, run_clean, run_init,
    run_routes, run_serve, write_report_file,
};
use taxus_cli::error::{render_command_error, render_error};
use taxus_cli::telemetry::{init, init_tracing, init_tracing_to_stderr};
use tracing::info;

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    setup_tracing(&cli.command);
    dispatch(cli.command).await
}

fn setup_tracing(command: &Commands) {
    match command {
        Commands::Build {
            verbose,
            quiet,
            report: ReportFormat::Json,
            ..
        } => {
            init_tracing_to_stderr(*verbose, *quiet);
        }
        Commands::Build { verbose, quiet, .. } | Commands::Serve { verbose, quiet, .. } => {
            init_tracing(*verbose, *quiet);
        }
        Commands::Check { .. } => {
            init_tracing_to_stderr(false, true);
        }
        Commands::Clean { .. } | Commands::Init { .. } | Commands::Routes { .. } => {
            init();
        }
    }
}

async fn dispatch(command: Commands) -> ExitCode {
    match command {
        Commands::Build {
            dir,
            verbose,
            quiet,
            include_drafts,
            dry_run,
            clean,
            output,
            report,
            report_file,
        } => handle_build(
            BuildArgs {
                dir,
                verbose,
                include_drafts,
                dry_run,
                clean,
                output,
            },
            quiet,
            report,
            report_file.as_deref(),
        ),
        Commands::Check {
            dir,
            links,
            output,
            include_drafts,
            timeout,
        } => {
            handle_check(
                CheckArgs {
                    dir,
                    links,
                    include_drafts,
                    timeout_secs: timeout,
                },
                output,
            )
            .await
        }
        Commands::Clean { dir } => handle_clean(&dir),
        Commands::Init {
            path,
            name,
            base_url,
            force,
            no_islands,
            no_agents,
            typescript,
        } => handle_init(InitArgs {
            path,
            name,
            base_url,
            force,
            islands: !no_islands,
            agents: !no_agents,
            typescript,
        }),
        Commands::Routes { dir } => handle_routes(&dir),
        Commands::Serve {
            dir,
            host,
            port,
            verbose,
            quiet,
            open,
            include_drafts,
        } => {
            handle_serve(ServeArgs {
                dir,
                host,
                port,
                quiet,
                open,
                include_drafts,
                verbose,
            })
            .await
        }
    }
}

fn handle_build(
    args: BuildArgs,
    quiet: bool,
    report_format: ReportFormat,
    report_file: Option<&Path>,
) -> ExitCode {
    match run_build(&args) {
        Ok(report) => {
            if let Some(path) = report_file
                && let Err(e) = write_report_file(&report, path)
            {
                render_error(&e);
                return ExitCode::FAILURE;
            }
            match report_format {
                ReportFormat::Human => {
                    if !quiet {
                        report.print_summary();
                    }
                }
                ReportFormat::Json => match report.to_json() {
                    Ok(json) => println!("{json}"),
                    Err(e) => {
                        eprintln!("Failed to serialize build report: {e}");
                        return ExitCode::FAILURE;
                    }
                },
            }
            if report.is_failure() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            render_error(&e);
            ExitCode::FAILURE
        }
    }
}

async fn handle_check(args: CheckArgs, output: CheckOutputFormat) -> ExitCode {
    let report = run_check(&args).await;
    match output {
        CheckOutputFormat::Text => print!("{}", format_check_report_text(&report)),
        CheckOutputFormat::Json => match report.to_json() {
            Ok(json) => println!("{json}"),
            Err(e) => {
                eprintln!("Failed to serialize check report: {e}");
                return ExitCode::FAILURE;
            }
        },
    }
    if report.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn handle_clean(dir: &Path) -> ExitCode {
    match run_clean(dir) {
        Ok(()) => {
            info!("✓ Output directory cleaned.");
            ExitCode::SUCCESS
        }
        Err(e) => {
            render_error(&e);
            ExitCode::FAILURE
        }
    }
}

fn handle_init(args: InitArgs) -> ExitCode {
    match run_init(&args) {
        Ok(report) => {
            report.print_summary();
            ExitCode::SUCCESS
        }
        Err(e) => {
            render_command_error(&e);
            ExitCode::FAILURE
        }
    }
}

fn handle_routes(dir: &Path) -> ExitCode {
    match run_routes(dir) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            render_error(&e);
            ExitCode::FAILURE
        }
    }
}

async fn handle_serve(args: ServeArgs) -> ExitCode {
    match run_serve(&args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            render_command_error(&e);
            ExitCode::FAILURE
        }
    }
}
