use anyhow::Result;
use clap::{Parser, Subcommand};
use console::Term;
use indicatif::{ProgressBar, ProgressStyle};
use iro_core::{archiver, ProgressCallback};
use obfstr::obfstr;
use std::path::PathBuf;
use zeroize::Zeroize;

struct CliProgress {
    pb: ProgressBar,
}

impl CliProgress {
    fn new() -> Self {
        let pb = ProgressBar::new(0);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")
                .unwrap()
                .progress_chars("#>-"),
        );
        Self { pb }
    }
}

impl ProgressCallback for CliProgress {
    fn on_progress(&self, current: u64, total: u64, message: String) {
        self.pb.set_length(total);
        self.pb.set_position(current);
        if !message.is_empty() {
            self.pb.set_message(message);
        }
    }
}

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Pack a file or directory into an encrypted .iro archive
    Pack {
        /// Input file or directory
        input: PathBuf,

        /// Output .iro file
        output: PathBuf,

        /// Password (optional, will prompt if not provided)
        #[arg(short, long)]
        password: Option<String>,

        /// Compression level (store, fast, normal, best) or 1-21
        #[arg(short, long, default_value = "normal")]
        level: String,
    },
    /// Unpack an encrypted .iro archive
    Unpack {
        /// Input .iro file
        input: PathBuf,

        /// Output directory
        output: PathBuf,

        /// Password (optional, will prompt if not provided)
        #[arg(short, long)]
        password: Option<String>,
    },
    /// Verify the integrity of an encrypted .iro archive
    Verify {
        /// Input .iro file
        input: PathBuf,

        /// Password (optional, will prompt if not provided)
        #[arg(short, long)]
        password: Option<String>,
    },
    /// List contents of an encrypted .iro archive
    List {
        /// Input .iro file
        input: PathBuf,

        /// Password (optional, will prompt if not provided)
        #[arg(short, long)]
        password: Option<String>,
    },
}

fn get_password(arg_pass: Option<String>) -> Result<String> {
    if let Some(p) = arg_pass {
        return Ok(p);
    }

    let term = Term::stdout();
    term.write_line(&obfstr!("Enter password:").to_string())?;
    let pass = term.read_secure_line()?;
    if pass.is_empty() {
        return Err(anyhow::anyhow!(
            obfstr!("Password cannot be empty").to_string()
        ));
    }
    Ok(pass)
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Pack {
            input,
            output,
            password,
            level,
        } => {
            let mut pass = get_password(password)?;
            let level_int = match level.to_lowercase().as_str() {
                "store" => 1,
                "fast" => 3,
                "normal" => 10,
                "best" => 21,
                s => s.parse().unwrap_or(3).clamp(1, 21),
            };

            let progress = CliProgress::new();
            archiver::pack(&[input], &output, &pass, level_int, Some(&progress))?;
            progress.pb.finish_with_message("Done!");
            pass.zeroize();
        }
        Commands::Unpack {
            input,
            output,
            password,
        } => {
            let mut pass = get_password(password)?;
            let progress = CliProgress::new();
            archiver::unpack(&input, &output, &pass, Some(&progress))?;
            progress.pb.finish_with_message("Done!");
            pass.zeroize();
        }
        Commands::List { input, password } => {
            let mut pass = get_password(password)?;
            archiver::list(&input, &pass)?;
            pass.zeroize();
        }
        Commands::Verify { input, password } => {
            let mut pass = get_password(password)?;
            archiver::verify(&input, &pass)?;
            pass.zeroize();
        }
    }

    Ok(())
}
