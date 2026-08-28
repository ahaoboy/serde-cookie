//! A simple command-line tool to parse and inspect Netscape cookie files.

use std::io::Read;
use std::path::PathBuf;
use std::str::FromStr;

use clap::{Parser, Subcommand};

use serde_cookie::{Cookie, CookieJar, Result};

#[derive(Debug, Parser)]
#[command(
    name = "serde-cookie",
    version,
    about = "Parse and inspect Netscape HTTP Cookie Files"
)]
struct Cli {
    /// The cookie file to process (reads from stdin if omitted).
    input: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print a summary of the parsed cookies.
    List,
    /// Emit the parsed cookies as JSON.
    Json,
    /// Filter cookies for a specific domain (substring match).
    Domain { domain: String },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let jar = if let Some(path) = &cli.input {
        CookieJar::from_path(path)?
    } else {
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf)?;
        CookieJar::from_str(&buf)?
    };

    match cli.command {
        None | Some(Command::List) => print_summary(&jar),
        Some(Command::Json) => print_json(&jar)?,
        Some(Command::Domain { domain }) => print_domain(&jar, &domain),
    }

    Ok(())
}

/// Print a human-readable summary of the jar.
fn print_summary(jar: &CookieJar) {
    println!("{} cookie(s)\n", jar.len());
    for cookie in jar.iter() {
        println!("{cookie}");
    }
}

/// Print the jar as JSON (a single string in Netscape format).
fn print_json(jar: &CookieJar) -> Result<()> {
    let json = serde_json::to_string_pretty(jar)?;
    println!("{json}");
    Ok(())
}

/// Print only cookies whose domain contains the given substring.
fn print_domain(jar: &CookieJar, needle: &str) {
    let matches: Vec<&Cookie> = jar
        .iter()
        .filter(|c| c.domain.contains(needle))
        .collect();

    println!("{} cookie(s) matching `{needle}`\n", matches.len());
    for cookie in matches {
        println!("{cookie}");
    }
}

