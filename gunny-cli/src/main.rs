mod errors;
mod variables;

use std::{io::Read, path::PathBuf, process::ExitCode};

use clap::{Parser, ValueEnum};
use gunny::{PipelineConfig, TemplateEngine, variables::Variables};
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

    /// Path to Handlebars template file
    #[arg(long)]
    template_file: Option<PathBuf>,

    /// Inline variables to substitute into the template
    #[arg(short, long)]
    variable: Vec<String>,

    /// Path to a file from which to load variables (supported formats: JSON)
    #[arg(long)]
    variable_file: Vec<PathBuf>,

    /// What to expect from stdin
    #[arg(long, default_value_t = StdinContent::Variables)]
    stdin: StdinContent,

    /// Turn off output logging color
    #[arg(long)]
    no_color: bool,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, ValueEnum)]
enum StdinContent {
    #[default]
    /// Expect variables to be passed via stdin
    Variables,
    /// Expect a template to be passed via stdin
    Template,
}

impl ToString for StdinContent {
    fn to_string(&self) -> String {
        match self {
            Self::Variables => "variables",
            Self::Template => "template",
        }
        .to_string()
    }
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
        .with_ansi(!cli.no_color)
        .init();

    if cli.template.is_some() && cli.template_file.is_some() {
        error!("Only a single template can be specified");
        return ExitCode::FAILURE;
    }

    // Load template
    let mut template = String::new();
    let mut stdin = std::io::stdin();

    if let Some(t) = cli.template {
        debug!("Got template via CLI arguments");
        template = t;
    } else if let Some(ref template_file) = cli.template_file {
        debug!("Reading template from file");
        template = match std::fs::read_to_string(template_file) {
            Ok(t) => t,
            Err(e) => {
                error!(
                    "Failed to load template from file \"{}\": {}",
                    template_file.to_string_lossy(),
                    e,
                );
                return ExitCode::FAILURE;
            }
        };
    } else if cli.stdin == StdinContent::Template {
        debug!("Reading template from stdin");
        if let Err(e) = stdin.read_to_string(&mut template) {
            error!(error = e.to_string(), "Failed to read template from stdin");
            return ExitCode::FAILURE;
        }
    }
    if template.is_empty() {
        error!("A template must either be piped in via stdin or via CLI arguments");
        return ExitCode::FAILURE;
    }
    debug!(template, "Using template");

    // Load variables
    let mut variables = Variables::new();
    for variable_file in &cli.variable_file {
        let file_contents = match std::fs::read_to_string(variable_file) {
            Ok(s) => s,
            Err(e) => {
                error!(
                    "Failed to read variable file \"{}\": {}",
                    variable_file.to_string_lossy(),
                    e
                );
                return ExitCode::FAILURE;
            }
        };
        let json_value = match serde_json::from_str::<serde_json::Value>(&file_contents) {
            Ok(v) => v,
            Err(e) => {
                error!(
                    "Failed to parse variable file \"{}\" as JSON: {}",
                    variable_file.to_string_lossy(),
                    e
                );
                return ExitCode::FAILURE;
            }
        };
        let file_variables = match Variables::try_from(json_value) {
            Ok(v) => v,
            Err(e) => {
                error!(
                    "Failed to extract JSON variables from file \"{}\": {}",
                    variable_file.to_string_lossy(),
                    e
                );
                return ExitCode::FAILURE;
            }
        };
        variables.merge(&file_variables);
    }

    if cli.stdin == StdinContent::Variables {
        let mut stdin_variables_str = String::new();
        debug!("Reading variables from stdin");
        if let Err(e) = stdin.read_to_string(&mut stdin_variables_str) {
            error!(error = e.to_string(), "Failed to read variables from stdin");
            return ExitCode::FAILURE;
        }
        if !stdin_variables_str.trim().is_empty() {
            let json_value = match serde_json::from_str::<serde_json::Value>(&stdin_variables_str) {
                Ok(v) => v,
                Err(e) => {
                    error!("Failed to parse variables from stdin as JSON: {}", e);
                    return ExitCode::FAILURE;
                }
            };
            let stdin_variables = match Variables::try_from(json_value) {
                Ok(v) => v,
                Err(e) => {
                    error!("Failed to extract JSON variables from stdin: {}", e);
                    return ExitCode::FAILURE;
                }
            };
            variables.merge(&stdin_variables);
        }
    }

    let mut variable_parsing_failed = false;
    for var_str in &cli.variable {
        match NamedVariableRef::try_from(var_str.as_str()) {
            Ok(named_var) => {
                debug!("Parsed variable: {} = {}", named_var.name, named_var.value);
                variables.set(named_var.name, named_var.value);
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
    debug!(
        variables = tracing::field::display(&variables),
        "Using variables"
    );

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
        Ok(rendered) => print!("{}", rendered),
        Err(e) => {
            error!("Failed to render pipeline: {}", e);
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
