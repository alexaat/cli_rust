use assert_cmd::Command;
use predicates::prelude::*;
use std::error::Error;
use std::fs;

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn die_no_args() -> TestResult {
    let mut cmd = Command::cargo_bin("echor")?;
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Usage"));
    Ok(())
}

#[test]
fn hello1() -> TestResult {
    run_test(&["Hello There"], "tests/expected/hello1.txt")
}

#[test]
fn hello2() -> TestResult {
    run_test(&["Hello", "There"], "tests/expected/hello2.txt")
}

#[test]
fn hello1_n() -> TestResult {
    run_test(&["Hello There", "-n"], "tests/expected/hello1.n.txt")
}

#[test]
fn hello2_n() -> TestResult {
    run_test(&["-n", "Hello", "There"], "tests/expected/hello2.n.txt")
}

fn run_test(arguments: &[&str], expected_path: &str) -> TestResult {
    let mut cmd = Command::cargo_bin("echor")?;
    let expected = fs::read_to_string(expected_path)?;
    cmd.args(arguments).assert().success().stdout(expected);
    Ok(())
}
