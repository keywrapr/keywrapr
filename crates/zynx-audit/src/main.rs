use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process;
use zynx_audit::{audit_path, AuditOptions};
use zynx_audit::report::Severity;

#[derive(Parser)]
#[command(name = "zynx", version, about = "Zynx security toolkit")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Read-only crypto hygiene scan
    Audit {
        /// Root directory to scan
        path: PathBuf,
        #[arg(long, default_value = "text")]
        format: OutputFormat,
        #[arg(
            long,
            default_value = "critical,high,medium,low,info",
            help = "Comma-separated severities to include"
        )]
        severity: String,
    },
}

#[derive(Clone, clap::ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Audit {
            path,
            format,
            severity,
        } => {
            let options = AuditOptions {
                severities: Severity::parse_list(&severity),
            };
            match audit_path(&path, &options) {
                Ok(report) => {
                    let code = report.exit_code();
                    match format {
                        OutputFormat::Json => {
                            match report.to_json_pretty() {
                                Ok(json) => println!("{json}"),
                                Err(e) => {
                                    eprintln!("JSON error: {e}");
                                    process::exit(2);
                                }
                            }
                        }
                        OutputFormat::Text => print!("{}", report.to_text()),
                    }
                    process::exit(code);
                }
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(2);
                }
            }
        }
    }
}