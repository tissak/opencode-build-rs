use clap::Parser;
use tracing_subscriber::{EnvFilter, fmt};

mod cli;
mod commands;
mod config;
mod error;
mod fs;

use cli::{Cli, Commands};
use error::ConfigError;

fn init_logging(verbose: bool) {
    let filter = if verbose {
        EnvFilter::new("debug")
    } else {
        EnvFilter::try_from_default_env().unwrap_or(EnvFilter::new("info"))
    };

    fmt().with_env_filter(filter).with_target(false).init();
}

fn run() -> Result<(), ConfigError> {
    let cli = Cli::parse();
    init_logging(cli.verbose);

    tracing::info!("OpenCode Config Builder v{}", env!("CARGO_PKG_VERSION"));

    match cli.command {
        Commands::Init(args) => {
            commands::init::run(&args)?;
        }
        Commands::New(args) => {
            commands::new::run(&args)?;
        }
        Commands::List(args) => {
            commands::list::run(&args)?;
        }
        Commands::Validate(args) => {
            commands::validate::run(&args)?;
        }
        Commands::Build(args) => {
            commands::build::run(&args)?;
        }
        Commands::Interactive(args) => {
            commands::interactive::run(&args)?;
        }
    }

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(match e {
            ConfigError::MasterConfigNotFound(_) => 2,
            ConfigError::TemplateNotFound(_) => 2,
            ConfigError::InvalidJsonc(_, _) => 1,
            ConfigError::MissingDependency(_) => 2,
            ConfigError::FileExists(_) => 1,
            ConfigError::InvalidName(_) => 1,
            ConfigError::PermissionDenied(_) => 2,
            ConfigError::Io(_) => 1,
            ConfigError::ParseError(_) => 1,
        });
    }
}
