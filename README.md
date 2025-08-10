# Gunny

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
