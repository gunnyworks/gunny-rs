# Gunny

[![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/gunnyworks/gunny/rust.yaml)](https://github.com/gunnyworks/gunny/actions/workflows/rust.yaml)
[![Crates.io Version](https://img.shields.io/crates/v/gunny-cli)](https://crates.io/crates/gunny-cli)
![Crates.io License](https://img.shields.io/crates/l/gunny-cli)

Fast, simple text-based content generation from templates.

## Usage

### Inline templating and variable substitution

```bash
# Inline template variable substitution with output to stdout. Useful when
# subtituting either templates or variable values from environment variables.
gunny -t 'Hello {{name}}!' -v name=Michael
# Hello Michael!

# Inline template with multiple variable substitution.
gunny -t 'Hello {{name}}! Today is {{date}}' -v name=Michael -v date="$(date)"
# Hello Michael! Today is 2025-08-04
```

### Supplying templates from a file

```bash
echo 'Hello {{name}}!' > ./template.hbs
gunny --template-file template.hbs -v name=Michael
# Hello Michael!
```

### Piping templates through stdin

```bash
echo 'Hello {{name}}!' | gunny -v name=Michael --stdin template
# Hello Michael!
```

### Supplying variables from a file

At present only JSON files are supported.

```bash
echo '{"name": "Michael"}' ./vars.json
gunny -t 'Hello {{name}}!' --variable-file vars.json
```

### Supplying variables via stdin

At present only JSON-formatted data is supported.

```bash
echo '{"name": "Michael"}' | gunny -t 'Hello {{name}}!'
```

## Templates

At present, only the [Handlebars](https://github.com/sunng87/handlebars-rust)
template engine is supported. In future, more template engines will be
supported.

## License

Licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
