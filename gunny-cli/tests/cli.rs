use std::io::Write;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::NamedTempFile;

#[test]
fn supply_template_as_arg_simple() {
    let mut cmd = Command::cargo_bin("gunny").expect("should be able to run gunny");

    cmd.arg("-t")
        .arg(r#"Hello {{name}}!"#)
        .arg("-v")
        .arg("name=Michael")
        .arg("--verbose")
        .arg("--no-color")
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello Michael!"));
}

#[test]
fn supply_template_via_stdin_simple() {
    let mut cmd = Command::cargo_bin("gunny").expect("should be able to run gunny");

    cmd.arg("-v")
        .arg("name=Michael")
        .arg("--stdin")
        .arg("template")
        .arg("--verbose")
        .arg("--no-color")
        .write_stdin(r#"Hello {{name}}!"#)
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello Michael!"));
}

#[test]
fn supply_template_from_file_simple() {
    let mut cmd = Command::cargo_bin("gunny").expect("should be able to run gunny");
    let mut template_file =
        NamedTempFile::new().expect("should be able to create a temporary file");
    write!(template_file, r#"Hello {{{{name}}}}!"#)
        .expect("should be able to write to the temporary file");
    template_file.flush().expect("should flush temporary file");

    cmd.arg("-v")
        .arg("name=Michael")
        .arg("--template-file")
        .arg(template_file.path())
        .arg("--verbose")
        .arg("--no-color")
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello Michael!"));

    template_file
        .close()
        .expect("should be able to close and clean up temporary file");
}

#[test]
fn supply_variables_from_json_file() {
    let mut cmd = Command::cargo_bin("gunny").expect("should be able to run gunny");
    let mut json_variables_file =
        NamedTempFile::new().expect("should be able to create a temporary file");
    write!(json_variables_file, r#"{{"name": "Michael", "age": 24}}"#)
        .expect("should be able to write to the temporary file");
    json_variables_file
        .flush()
        .expect("should flush temporary file");

    cmd.arg("-t")
        .arg(r#"Hello {{name}}! I see you are {{age}} years old!"#)
        .arg("--variable-file")
        .arg(json_variables_file.path())
        .arg("--verbose")
        .arg("--no-color")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Hello Michael! I see you are 24 years old!",
        ));

    json_variables_file
        .close()
        .expect("should be able to close and clean up temporary file");
}

#[test]
fn supply_variables_from_stdin() {
    let mut cmd = Command::cargo_bin("gunny").expect("should be able to run gunny");

    cmd.arg("-t")
        .arg(r#"Hello {{name}}!"#)
        .arg("--verbose")
        .arg("--no-color")
        .write_stdin(r#"{"name": "Michael"}"#)
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello Michael!"));
}
