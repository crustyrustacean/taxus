// generator/src/bin/taxus/main.rs

//! Taxus - A static site generator with Tera and Yew.
//!
//! This is the CLI binary for the static site generator.
//! It uses the generator library to build static sites from Markdown content.

use clap::Parser;
use std::path::Path;
use std::process::ExitCode;
use taxus_cli::cli::{Cli, Commands};
use taxus_cli::commands::{
    BuildArgs, InitArgs, ServeArgs, run_build, run_clean, run_init, run_routes, run_serve,
};
use taxus_cli::error::{render_command_error, render_error};
use taxus_cli::telemetry::{init, init_tracing};
use tracing::info;

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    setup_tracing(&cli.command);
    dispatch(cli.command).await
}

fn setup_tracing(command: &Commands) {
    match command {
        Commands::Build { verbose, quiet, .. } | Commands::Serve { verbose, quiet, .. } => {
            init_tracing(*verbose, *quiet);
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
        ),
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

fn handle_build(args: BuildArgs, quiet: bool) -> ExitCode {
    match run_build(&args) {
        Ok(report) => {
            if !quiet {
                report.print_summary();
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
