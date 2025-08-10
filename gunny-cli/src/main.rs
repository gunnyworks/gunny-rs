mod errors;
mod variables;

use std::{
    io::{IsTerminal, Read},
    process::ExitCode,
};

use clap::Parser;
use gunny::{PipelineConfig, TemplateEngine, Variables};
use time::{UtcOffset, macros::format_description};
use tracing::{debug, error};
use tracing_subscriber::fmt::time::OffsetTime;

use crate::variables::NamedVariableRef;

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

    let mut variable_parsing_failed = false;
    let mut variables = Variables::new();
    for var_str in &cli.variable {
        match NamedVariableRef::try_from(var_str.as_str()) {
            Ok(named_var) => {
                debug!("Parsed variable: {} = {}", named_var.name, named_var.value);
                variables.set(named_var.name, named_var.value.into());
            }
            Err(e) => {
                error!("Failed to parse variable \"{}\": {}", var_str, e);
                variable_parsing_failed = true;
            }
        };
    }
    if variable_parsing_failed {
        return ExitCode::FAILURE;
    }

    debug!(template, "Using template");

    let mut template_engine = TemplateEngine::new_handlebars_engine();
    if let Err(e) = template_engine.register_default_template_string(&template) {
        error!("Failed to set up template engine: {}", e);
        return ExitCode::FAILURE;
    }
    let pipeline_config = PipelineConfig {
        template_engine: &template_engine,
        maybe_template_name: None,
        variables,
    };
    match pipeline_config.render() {
        Ok(rendered) => println!("{}", rendered),
        Err(e) => {
            error!("Failed to render pipeline: {}", e);
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
