use assert_cmd::Command;
use predicates::prelude::*;
use pretty_assertions::assert_eq;
use std::{fs, io::stdout};

const PRG: &str = "headr";
const ONE: &str = "tests/inputs/one.txt";
const TWO: &str = "tests/inputs/two.txt";
const THREE: &str = "tests/inputs/three.txt";
const TWELVE: &str = "tests/inputs/twelve.txt";
const ALL: &str =
    "tests/inputs/one.txt tests/inputs/two.txt tests/inputs/three.txt tests/inputs/twelve.txt";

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
            "head: cannot open 'dwd' for reading: No such file or directory",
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
            "head: cannot open 'dwd' for reading: No such file or directory",
        ))
        .stdout(expected);
}
