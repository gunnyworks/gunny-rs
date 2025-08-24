# Changelog

## v0.3.0

_Aug 24th, 2025_

### BREAKING

- Gunny no longer accepts templates by default via stdin - instead, variables
  are expected by default, and if you want to supply a template instead you
  will have to use the `--stdin template` argument.

## v0.2.0

_Aug 17th, 2025_

### Features

- Supply variables via JSON files.
- Supply Handlebars template files from the CLI (in addition to being able to
  pipe them in via stdin and raw via CLI argument).

## v0.1.0

_Aug 10th, 2025_

First release! At present, Gunny effectively just provides a way to inject
variables into Handlebars templates from the CLI.
