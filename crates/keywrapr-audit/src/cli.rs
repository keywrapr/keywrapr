//! Point d'entrée CLI partagé (`keywrapr-audit` et crate façade `keywrapr`).

use crate::report::Severity;
use crate::rules::catalog;
use crate::sarif;
use crate::sign_cmd;
use crate::profile::AuditProfile;
use crate::fix::{fix_path, FixOptions, FixOutputFormat};
use crate::{audit_path, AuditOptions};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process;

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
        /// Profil d'audit : default (hygiène), nist-2027, cnsa2 (audit CNSA 2.0, pas la suite Enterprise).
        #[arg(long, default_value = "default")]
        profile: String,
        /// Suite ouverte. `aes256gcm` et `cnsa2` sont refusées dans ce dépôt.
        #[arg(long, default_value = "standard")]
        suite: String,
        /// Seed ML-DSA-65 (32 octets) pour signer le JSON écrit sur stdout.
        #[arg(long)]
        sign_seed: Option<PathBuf>,
        /// Fichier de signature `mldsa65.` (obligatoire avec --sign-seed).
        #[arg(long)]
        signature_out: Option<PathBuf>,
    },
    /// Remédiation 2027 (dry-run par défaut ; --apply = Niveau A uniquement)
    Fix {
        path: PathBuf,
        #[arg(long, default_value = "nist-2027")]
        profile: String,
        /// Applique uniquement les patchs déterministes (Niveau A).
        #[arg(long)]
        apply: bool,
        #[arg(long, default_value = "text")]
        format: FixFormat,
    },
    /// Print documentation for a rule ID (e.g. CRYPTO-001)
    Explain { rule_id: String },
    /// Génère une seed de signature et la clé publique `.pub`.
    Keygen {
        /// Fichier seed à créer (32 octets). La clé publique est `<out>.pub`.
        #[arg(long)]
        out: PathBuf,
    },
    /// Vérifie une signature ML-DSA-65 sur les octets exacts d'un rapport JSON.
    Verify {
        #[arg(long)]
        report: PathBuf,
        #[arg(long)]
        signature: PathBuf,
        #[arg(long)]
        public_key: PathBuf,
    },
    /// Liste les suites. Seule `standard` est livrée ici.
    Suites,
}

#[derive(Clone, clap::ValueEnum)]
enum FixFormat {
    Text,
    Patch,
    Json,
}

impl From<FixFormat> for FixOutputFormat {
    fn from(v: FixFormat) -> Self {
        match v {
            FixFormat::Text => FixOutputFormat::Text,
            FixFormat::Patch => FixOutputFormat::Patch,
            FixFormat::Json => FixOutputFormat::Json,
        }
    }
}

#[derive(Clone, clap::ValueEnum)]
enum OutputFormat {
    Text,
    Json,
    Sarif,
}

/// Exécute la CLI `keywrapr` (parse argv, puis `process::exit` selon le code de sortie).
pub fn run() -> ! {
    let cli = Cli::parse();
    match cli.command {
        Commands::Audit {
            path,
            format,
            severity,
            profile,
            suite,
            sign_seed,
            signature_out,
        } => {
            if let Err(e) = sign_cmd::require_suite(&suite) {
                eprintln!("{e}");
                process::exit(2);
            }
            if sign_seed.is_some() != signature_out.is_some() {
                eprintln!("--sign-seed and --signature-out are required together");
                process::exit(2);
            }
            if sign_seed.is_some() && !matches!(format, OutputFormat::Json) {
                eprintln!("--sign-seed requires --format json");
                process::exit(2);
            }
            let audit_profile = match AuditProfile::parse(&profile) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(2);
                }
            };
            let options = AuditOptions {
                severities: Severity::parse_list(&severity),
                profile: audit_profile,
            };
            match audit_path(&path, &options) {
                Ok(report) => {
                    let code = report.exit_code();
                    match format {
                        OutputFormat::Json => match report.to_json_pretty() {
                            Ok(json) => {
                                let bytes = format!("{json}\n");
                                if let (Some(seed), Some(sig_path)) = (sign_seed, signature_out) {
                                    match sign_cmd::sign_json(&seed, bytes.as_bytes()) {
                                        Ok(signature) => {
                                            if let Err(e) = std::fs::write(&sig_path, signature) {
                                                eprintln!("signature write: {e}");
                                                process::exit(2);
                                            }
                                        }
                                        Err(error) => {
                                            eprintln!("{error}");
                                            process::exit(error.exit_code());
                                        }
                                    }
                                }
                                print!("{bytes}");
                            }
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
        Commands::Fix {
            path,
            profile,
            apply,
            format,
        } => {
            let audit_profile = match AuditProfile::parse(&profile) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(2);
                }
            };
            let options = FixOptions {
                profile: audit_profile,
                apply,
            };
            match fix_path(&path, &options, format.into()) {
                Ok(plan) => process::exit(plan.audit_exit_code),
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(2);
                }
            }
        }
        Commands::Explain { rule_id } => match catalog::explain(&rule_id) {
            Some(doc) => {
                print!("{}", catalog::format_explain(doc));
            }
            None => {
                eprintln!("Unknown rule: {rule_id}. See docs/AUDIT_RULES.md");
                process::exit(2);
            }
        },
        Commands::Keygen { out } => match sign_cmd::write_keygen(&out) {
            Ok(public_path) => {
                println!("{}", public_path.display());
            }
            Err(error) => {
                eprintln!("{error}");
                process::exit(error.exit_code());
            }
        },
        Commands::Verify {
            report,
            signature,
            public_key,
        } => match sign_cmd::verify_files(&report, &signature, &public_key) {
            Ok(()) => {}
            Err(error) => {
                let code = error.exit_code();
                eprintln!("{error}");
                process::exit(code);
            }
        },
        Commands::Suites => {
            print!("{}", sign_cmd::suites_text());
        }
    }
    process::exit(0);
}