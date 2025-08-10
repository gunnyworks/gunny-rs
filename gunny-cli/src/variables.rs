//! Gunny CLI variable parsing.

use std::sync::LazyLock;

use regex::Regex;

use crate::errors::VariableParseError;

const VARIABLE_REGEX_STR: &str = r"(?<name>[a-zA-Z_][a-zA-Z0-9_]+)=(?<value>.*)";

static VARIABLE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(VARIABLE_REGEX_STR).expect("Failed to parse variable regular expression")
});

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
pub struct NamedVariableRef<'a> {
    pub name: &'a str,
    pub value: &'a str,
}

impl<'a> TryFrom<&'a str> for NamedVariableRef<'a> {
    type Error = VariableParseError;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        let captures = VARIABLE_REGEX
            .captures(value)
            .ok_or(VariableParseError::InvalidSyntax)?;
        let name = captures
            .name("name")
            .ok_or(VariableParseError::MissingName)?
            .as_str();
        let value = captures.name("value").map(|v| v.as_str()).unwrap_or("");
        Ok(NamedVariableRef { name, value })
    }
}
