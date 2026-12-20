use assert_cmd::Command;
use predicates::prelude::*;
use pretty_assertions::assert_eq;
use std::fs;

const PRG: &str = "headr";
const ONE: &str = "tests/inputs/one.txt";
const TWO: &str = "tests/inputs/two.txt";
const THREE: &str = "tests/inputs/three.txt";
const TWELVE: &str = "tests/inputs/twelve.txt";
const ALL: &str =
    "tests/inputs/one.txt tests/inputs/two.txt tests/inputs/three.txt tests/inputs/twelve.txt";
const PROTECTED: &str = "tests/inputs/protected.txt";

#[test]
fn usage() {
    for flag in ["-h", "--help"] {
        Command::cargo_bin(PRG)
            .unwrap()
            .arg(flag)
            .assert()
            .success()
            .stdout(predicate::str::contains("usage"));
    }
}

#[test]
fn skip_bad_file() {
    Command::cargo_bin(PRG)
        .unwrap()
        .args(["non_existant.txt"])
        .assert()
        .success()
        .stderr(predicate::str::contains(
            "headr: cannot open 'non_existant.txt' for reading: No such file or directory",
        ));
}

#[test]
fn skip_bad_file_all() {
    let expected = fs::read_to_string("expected/all.txt").unwrap();
    Command::cargo_bin(PRG)
        .unwrap()
        .args([ALL, "non_existant.txt"])
        .assert()
        .success()
        .stderr(predicate::str::contains(
            "headr: cannot open 'non_existant.txt' for reading: No such file or directory",
        ))
        .stdout(expected);
}

#[test]
fn argumenst_clash() {
    for args in [
        ["-c", "-n"],
        ["-c", "--lines"],
        ["--bytes", "-n"],
        ["--bytes", "--lines"],
    ] {
        Command::cargo_bin(PRG)
            .unwrap()
            .args(args)
            .assert()
            .stderr(predicate::str::contains(
                "headr: can't combine line and byte counts",
            ));
    }
}

#[test]
fn skip_protected_file() {
    let expected = format!("headr: cannot open '{PROTECTED}' for reading: Permission denied");
    Command::cargo_bin(PRG)
        .unwrap()
        .arg(PROTECTED)
        .assert()
        .success()
        .stderr(predicate::str::is_match(expected).unwrap());
}

#[test]
fn skip_protected_file_all() {
    let expected = fs::read_to_string("expected/all.txt").unwrap();
    let expected_err = format!("headr: cannot open '{PROTECTED}' for reading: Permission denied");
    Command::cargo_bin(PRG)
        .unwrap()
        .args([PROTECTED, ALL])
        .assert()
        .success()
        .stderr(predicate::str::is_match(expected_err).unwrap())
        .stdout(expected);
}
