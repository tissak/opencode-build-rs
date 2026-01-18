// CLI argument parsing using clap derive API
use crate::commands::{build, init, interactive, list, new, validate};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "opencode-builder")]
#[command(about = "A Rust CLI tool that manages OpenCode configurations through filesystem-based templates", long_about = None)]
#[command(version)]
#[command(author)]
pub struct Cli {
    /// Enable verbose logging
    #[arg(short, long, global = true)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create master configuration folder structure
    Init(init::InitArgs),

    /// Create stub files for new components
    New(new::NewArgs),

    /// Show available components in master config
    List(list::ListArgs),

    /// Check configuration consistency
    Validate(validate::ValidateArgs),

    /// Generate OpenCode configuration from template
    Build(build::BuildArgs),

    /// Interactive template builder
    Interactive(interactive::InteractiveArgs),
}
