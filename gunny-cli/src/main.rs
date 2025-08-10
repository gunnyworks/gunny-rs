mod errors;

use std::{
    collections::HashMap,
    io::{IsTerminal, Read},
    process::ExitCode,
};

use clap::Parser;
use regex::Regex;
use time::{UtcOffset, macros::format_description};
use tracing::{error, info};
use tracing_subscriber::fmt::time::OffsetTime;

use crate::errors::VariableParseError;

const VARIABLE_REGEX: &str = r"(?<name>[a-zA-Z_][a-zA-Z0-9_]+)=(?<value>.*)";

#[derive(Debug, Parser)]
struct Cli {
    /// Increase output logging verbosity
    #[arg(long)]
    verbose: bool,

    /// Inline template string
    #[arg(short, long)]
    template: Option<String>,

    /// Inline variables to substitute into the template
    #[arg(short, long)]
    variable: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let offset =
        UtcOffset::current_local_offset().expect("Failed to obtain local time zone offset");
    let timer = OffsetTime::new(
        offset,
        format_description!("[year]-[month]-[day] [hour]:[minute]:[second]"),
    );
    let var_regex =
        Regex::new(VARIABLE_REGEX).expect("Failed to parse variable regular expression");

    tracing_subscriber::fmt()
        .with_max_level(if cli.verbose {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .with_writer(std::io::stderr)
        .with_target(false)
        .with_timer(timer)
        .init();

    let mut template = String::new();
    let mut stdin = std::io::stdin();

    if stdin.is_terminal() {
        template = match cli.template {
            Some(t) => t,
            None => {
                error!("A template must either be piped in via stdin or via CLI arguments");
                return ExitCode::FAILURE;
            }
        }
    } else {
        if let Err(e) = stdin.read_to_string(&mut template) {
            error!(error = e.to_string(), "Failed to read template from stdin");
            return ExitCode::FAILURE;
        }
    }

    info!(template, "Got template");

    let mut variable_parse_errors = vec![];
    let variables = cli
        .variable
        .iter()
        .map(|var| parse_variable(var, &var_regex))
        .filter_map(|r| r.map_err(|e| variable_parse_errors.push(e)).ok())
        .fold(HashMap::new(), |mut acc, (name, value)| {
            acc.insert(name.to_string(), value.to_string());
            acc
        });
    for (var_name, var_value) in variables {
        info!("Got variable {} = {}", var_name, var_value);
    }

    ExitCode::SUCCESS
}

fn parse_variable<'a>(v: &'a str, r: &'a Regex) -> Result<(&'a str, &'a str), VariableParseError> {
    let captures = r.captures(v).ok_or(VariableParseError::InvalidSyntax)?;
    let name = captures
        .name("name")
        .ok_or(VariableParseError::MissingName)?
        .as_str();
    let value = captures.name("value").map(|v| v.as_str()).unwrap_or("");
    Ok((name, value))
}
