# Gunny

[![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/gunnyworks/gunny/rust.yaml)](https://github.com/gunnyworks/gunny/actions/workflows/rust.yaml)
[![Crates.io Version](https://img.shields.io/crates/v/gunny-cli)](https://crates.io/crates/gunny-cli)
![Crates.io License](https://img.shields.io/crates/l/gunny-cli)

Fast, simple text-based content generation from templates.

## Usage

### Inline Templating and Variable Substitution

```bash
# Inline template variable substitution with output to stdout. Useful when
# subtituting either templates or variable values from environment variables.
gunny -t "Hello {{name}}!" -v name="Michael"
# Hello Michael!

# Inline template with multiple variable substitution.
gunny -t "Hello {{name}}! Today is {{date}}" -v name="Michael" -v date="2025-08-04"
# Hello Michael! Today is 2025-08-04
```

### Piping Templates through Stdin

```bash
echo 'Hello {{name}}!' | gunny -v name=Michael
# Hello Michael!
```

## License

Licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
