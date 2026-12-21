use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process;
use keywrapr_audit::rules::catalog;
use keywrapr_audit::sarif;
use keywrapr_audit::{audit_path, AuditOptions};
use keywrapr_audit::report::Severity;

#[derive(Parser)]
#[command(name = "keywrapr", version, about = "Keywrapr security toolkit")]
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
    /// Print documentation for a rule ID (e.g. CRYPTO-001)
    Explain {
        rule_id: String,
    },
}

#[derive(Clone, clap::ValueEnum)]
enum OutputFormat {
    Text,
    Json,
    Sarif,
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
                        OutputFormat::Json => match report.to_json_pretty() {
                            Ok(json) => println!("{json}"),
                            Err(e) => {
                                eprintln!("JSON error: {e}");
                                process::exit(2);
                            }
                        },
                        OutputFormat::Sarif => match sarif::report_to_sarif(&report) {
                            Ok(s) => println!("{s}"),
                            Err(e) => {
                                eprintln!("SARIF error: {e}");
                                process::exit(2);
                            }
                        },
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
        Commands::Explain { rule_id } => {
            match catalog::explain(&rule_id) {
                Some(doc) => {
                    println!("{} — {}", doc.id, doc.title);
                    println!("Severity: {}", doc.severity);
                    println!();
                    println!("{}", doc.description);
                    println!();
                    println!("Remediation: {}", doc.remediation);
                }
                None => {
                    eprintln!("Unknown rule: {rule_id}. See docs/AUDIT_RULES.md");
                    process::exit(2);
                }
            }
        }
    }
}