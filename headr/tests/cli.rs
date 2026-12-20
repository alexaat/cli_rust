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

fn run(arguments: &[&str], expected_path: &str) {
    let expected = fs::read_to_string(expected_path).unwrap();
    let output = Command::cargo_bin(PRG)
        .unwrap()
        .args(arguments)
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("invalid UTF-8");
    assert_eq!(stdout, expected);
}

fn run_stdin(file: &str, arguments: &[&str], expected_path: &str) {
    let expected = fs::read_to_string(expected_path).unwrap();
    let stdin = fs::read_to_string(file).unwrap();
    let output = Command::cargo_bin(PRG)
        .unwrap()
        .args(arguments)
        .write_stdin(stdin)
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("invalid UTF-8");
    assert_eq!(stdout, expected);
}

//one
#[test]
fn test_one() {
    run(&[ONE], "tests/expected/one.txt");
}

#[test]
fn test_one_c_3() {
    run(&[ONE, "-c", "3"], "tests/expected/one.txt.c.3");
}

#[test]
fn test_one_c_300() {
    run(&[ONE, "-c", "300"], "tests/expected/one.txt.c.300");
}

#[test]
fn test_one_bytes_3() {
    run(&[ONE, "--bytes", "3"], "tests/expected/one.txt.bytes.3");
}

#[test]
fn test_one_bytes_300() {
    run(&[ONE, "--bytes", "300"], "tests/expected/one.txt.bytes.300");
}

#[test]
fn test_one_n_3() {
    run(&[ONE, "-n", "3"], "tests/expected/one.txt.n.3");
}

#[test]
fn test_one_n_300() {
    run(&[ONE, "-n", "300"], "tests/expected/one.txt.n.300");
}

#[test]
fn test_one_lines_3() {
    run(&[ONE, "--lines", "3"], "tests/expected/one.txt.lines.3");
}

#[test]
fn test_one_lines_300() {
    run(&[ONE, "--lines", "300"], "tests/expected/one.txt.lines.300");
}

// two

#[test]
fn test_two() {
    run(&[TWO], "tests/expected/two.txt");
}

#[test]
fn test_two_c_3() {
    run(&[TWO, "-c", "3"], "tests/expected/two.txt.c.3");
}

#[test]
fn test_two_c_300() {
    run(&[TWO, "-c", "300"], "tests/expected/two.txt.c.300");
}

#[test]
fn test_two_bytes_3() {
    run(&[TWO, "--bytes", "3"], "tests/expected/two.txt.bytes.3");
}

#[test]
fn test_two_bytes_300() {
    run(&[TWO, "--bytes", "300"], "tests/expected/two.txt.bytes.300");
}

#[test]
fn test_two_n_3() {
    run(&[TWO, "-n", "3"], "tests/expected/two.txt.n.3");
}

#[test]
fn test_two_n_300() {
    run(&[TWO, "-n", "300"], "tests/expected/two.txt.n.300");
}

#[test]
fn test_two_lines_3() {
    run(&[TWO, "--lines", "3"], "tests/expected/two.txt.lines.3");
}

#[test]
fn test_two_lines_300() {
    run(&[TWO, "--lines", "300"], "tests/expected/two.txt.lines.300");
}

//three
#[test]
fn test_three() {
    run(&[THREE], "tests/expected/three.txt");
}

#[test]
fn test_three_c_3() {
    run(&[THREE, "-c", "3"], "tests/expected/three.txt.c.3");
}

#[test]
fn test_three_c_300() {
    run(&[THREE, "-c", "300"], "tests/expected/three.txt.c.300");
}

#[test]
fn test_three_bytes_3() {
    run(&[THREE, "--bytes", "3"], "tests/expected/three.txt.bytes.3");
}

#[test]
fn test_three_bytes_300() {
    run(
        &[THREE, "--bytes", "300"],
        "tests/expected/three.txt.bytes.300",
    );
}

#[test]
fn test_three_n_3() {
    run(&[THREE, "-n", "3"], "tests/expected/three.txt.n.3");
}

#[test]
fn test_three_n_300() {
    run(&[THREE, "-n", "300"], "tests/expected/three.txt.n.300");
}

#[test]
fn test_three_lines_3() {
    run(&[THREE, "--lines", "3"], "tests/expected/three.txt.lines.3");
}

#[test]
fn test_three_lines_300() {
    run(
        &[THREE, "--lines", "300"],
        "tests/expected/three.txt.lines.300",
    );
}

//twelve
#[test]
fn test_twelve() {
    run(&[TWELVE], "tests/expected/twelve.txt");
}

#[test]
fn test_twelve_c_3() {
    run(&[TWELVE, "-c", "3"], "tests/expected/twelve.txt.c.3");
}

#[test]
fn test_twelve_c_300() {
    run(&[TWELVE, "-c", "300"], "tests/expected/twelve.txt.c.300");
}

#[test]
fn test_twelve_bytes_3() {
    run(
        &[TWELVE, "--bytes", "3"],
        "tests/expected/twelve.txt.bytes.3",
    );
}

#[test]
fn test_twelve_bytes_300() {
    run(
        &[TWELVE, "--bytes", "300"],
        "tests/expected/twelve.txt.bytes.300",
    );
}

#[test]
fn test_twelve_n_3() {
    run(&[TWELVE, "-n", "3"], "tests/expected/twelve.txt.n.3");
}

#[test]
fn test_twelve_n_300() {
    run(&[TWELVE, "-n", "300"], "tests/expected/twelve.txt.n.300");
}

#[test]
fn test_twelve_lines_3() {
    run(
        &[TWELVE, "--lines", "3"],
        "tests/expected/twelve.txt.lines.3",
    );
}

#[test]
fn test_twelve_lines_300() {
    run(
        &[TWELVE, "--lines", "300"],
        "tests/expected/twelve.txt.lines.300",
    );
}

//stdin
//one

#[test]
fn test_one_stdin() {
    run_stdin(ONE, &[], "tests/expected/one.txt.stdin");
}

#[test]
fn test_one_stdin_dash() {
    run_stdin(ONE, &["-"], "tests/expected/one.txt.stdin");
}

#[test]
fn test_one_stdin_c_3() {
    run_stdin(ONE, &["-c", "3"], "tests/expected/one.txt.c.3.stdin");
}

#[test]
fn test_one_stdin_dash_c_3() {
    run_stdin(ONE, &["-", "-c", "3"], "tests/expected/one.txt.c.3.stdin");
}

#[test]
fn test_one_stdin_c_300() {
    run_stdin(ONE, &["-c", "300"], "tests/expected/one.txt.c.300.stdin");
}

#[test]
fn test_one_stdin_dash_c_300() {
    run_stdin(
        ONE,
        &["-", "-c", "300"],
        "tests/expected/one.txt.c.300.stdin",
    );
}

#[test]
fn test_one_stdin_bytes_3() {
    run_stdin(
        ONE,
        &["--bytes", "3"],
        "tests/expected/one.txt.bytes.3.stdin",
    );
}

#[test]
fn test_one_stdin_dash_bytes_3() {
    run_stdin(
        ONE,
        &["-", "--bytes", "3"],
        "tests/expected/one.txt.bytes.3.stdin",
    );
}

#[test]
fn test_one_stdin_bytes_300() {
    run_stdin(
        ONE,
        &["--bytes", "300"],
        "tests/expected/one.txt.bytes.300.stdin",
    );
}

#[test]
fn test_one_stdin_dash_bytes_300() {
    run_stdin(
        ONE,
        &["-", "--bytes", "300"],
        "tests/expected/one.txt.bytes.300.stdin",
    );
}

#[test]
fn test_one_stdin_n_300() {
    run_stdin(ONE, &["-n", "300"], "tests/expected/one.txt.n.300.stdin");
}

#[test]
fn test_one_stdin_dash_n_300() {
    run_stdin(
        ONE,
        &["-", "-n", "300"],
        "tests/expected/one.txt.n.300.stdin",
    );
}

#[test]
fn test_one_stdin_lines_300() {
    run_stdin(
        ONE,
        &["--lines", "300"],
        "tests/expected/one.txt.lines.300.stdin",
    );
}

#[test]
fn test_one_stdin_dash_lines_300() {
    run_stdin(
        ONE,
        &["-", "--lines", "300"],
        "tests/expected/one.txt.lines.300.stdin",
    );
}

//two
#[test]
fn test_two_stdin() {
    run_stdin(TWO, &[], "tests/expected/two.txt.stdin");
}

#[test]
fn test_two_stdin_dash() {
    run_stdin(TWO, &["-"], "tests/expected/two.txt.stdin");
}

#[test]
fn test_two_stdin_c_3() {
    run_stdin(TWO, &["-c", "3"], "tests/expected/two.txt.c.3.stdin");
}

#[test]
fn test_two_stdin_dash_c_3() {
    run_stdin(TWO, &["-", "-c", "3"], "tests/expected/two.txt.c.3.stdin");
}

#[test]
fn test_two_stdin_c_300() {
    run_stdin(TWO, &["-c", "300"], "tests/expected/two.txt.c.300.stdin");
}

#[test]
fn test_two_stdin_dash_c_300() {
    run_stdin(
        TWO,
        &["-", "-c", "300"],
        "tests/expected/two.txt.c.300.stdin",
    );
}

#[test]
fn test_two_stdin_bytes_3() {
    run_stdin(
        TWO,
        &["--bytes", "3"],
        "tests/expected/two.txt.bytes.3.stdin",
    );
}

#[test]
fn test_two_stdin_dash_bytes_3() {
    run_stdin(
        TWO,
        &["-", "--bytes", "3"],
        "tests/expected/two.txt.bytes.3.stdin",
    );
}

#[test]
fn test_two_stdin_bytes_300() {
    run_stdin(
        TWO,
        &["--bytes", "300"],
        "tests/expected/two.txt.bytes.300.stdin",
    );
}

#[test]
fn test_two_stdin_dash_bytes_300() {
    run_stdin(
        TWO,
        &["-", "--bytes", "300"],
        "tests/expected/two.txt.bytes.300.stdin",
    );
}

#[test]
fn test_two_stdin_n_300() {
    run_stdin(TWO, &["-n", "300"], "tests/expected/two.txt.n.300.stdin");
}

#[test]
fn test_two_stdin_dash_n_300() {
    run_stdin(
        TWO,
        &["-", "-n", "300"],
        "tests/expected/two.txt.n.300.stdin",
    );
}

#[test]
fn test_two_stdin_lines_300() {
    run_stdin(
        TWO,
        &["--lines", "300"],
        "tests/expected/two.txt.lines.300.stdin",
    );
}

#[test]
fn test_two_stdin_dash_lines_300() {
    run_stdin(
        TWO,
        &["-", "--lines", "300"],
        "tests/expected/two.txt.lines.300.stdin",
    );
}

//three
#[test]
fn test_three_stdin() {
    run_stdin(THREE, &[], "tests/expected/three.txt.stdin");
}

#[test]
fn test_three_stdin_dash() {
    run_stdin(THREE, &["-"], "tests/expected/three.txt.stdin");
}

#[test]
fn test_three_stdin_c_3() {
    run_stdin(THREE, &["-c", "3"], "tests/expected/three.txt.c.3.stdin");
}

#[test]
fn test_three_stdin_dash_c_3() {
    run_stdin(
        THREE,
        &["-", "-c", "3"],
        "tests/expected/three.txt.c.3.stdin",
    );
}

#[test]
fn test_three_stdin_c_300() {
    run_stdin(
        THREE,
        &["-c", "300"],
        "tests/expected/three.txt.c.300.stdin",
    );
}

#[test]
fn test_three_stdin_dash_c_300() {
    run_stdin(
        THREE,
        &["-", "-c", "300"],
        "tests/expected/three.txt.c.300.stdin",
    );
}

#[test]
fn test_three_stdin_bytes_3() {
    run_stdin(
        THREE,
        &["--bytes", "3"],
        "tests/expected/three.txt.bytes.3.stdin",
    );
}

#[test]
fn test_three_stdin_dash_bytes_3() {
    run_stdin(
        THREE,
        &["-", "--bytes", "3"],
        "tests/expected/three.txt.bytes.3.stdin",
    );
}

#[test]
fn test_three_stdin_bytes_300() {
    run_stdin(
        THREE,
        &["--bytes", "300"],
        "tests/expected/three.txt.bytes.300.stdin",
    );
}

#[test]
fn test_three_stdin_dash_bytes_300() {
    run_stdin(
        THREE,
        &["-", "--bytes", "300"],
        "tests/expected/three.txt.bytes.300.stdin",
    );
}

#[test]
fn test_three_stdin_n_300() {
    run_stdin(
        THREE,
        &["-n", "300"],
        "tests/expected/three.txt.n.300.stdin",
    );
}

#[test]
fn test_three_stdin_dash_n_300() {
    run_stdin(
        THREE,
        &["-", "-n", "300"],
        "tests/expected/three.txt.n.300.stdin",
    );
}

#[test]
fn test_three_stdin_lines_300() {
    run_stdin(
        THREE,
        &["--lines", "300"],
        "tests/expected/three.txt.lines.300.stdin",
    );
}

#[test]
fn test_three_stdin_dash_lines_300() {
    run_stdin(
        THREE,
        &["-", "--lines", "300"],
        "tests/expected/three.txt.lines.300.stdin",
    );
}

//twelve
#[test]
fn test_twelve_stdin() {
    run_stdin(TWELVE, &[], "tests/expected/twelve.txt.stdin");
}

#[test]
fn test_twelve_stdin_dash() {
    run_stdin(TWELVE, &["-"], "tests/expected/twelve.txt.stdin");
}

#[test]
fn test_twelve_stdin_c_3() {
    run_stdin(TWELVE, &["-c", "3"], "tests/expected/twelve.txt.c.3.stdin");
}

#[test]
fn test_twelve_stdin_dash_c_3() {
    run_stdin(
        TWELVE,
        &["-", "-c", "3"],
        "tests/expected/twelve.txt.c.3.stdin",
    );
}

#[test]
fn test_twelve_stdin_c_300() {
    run_stdin(
        TWELVE,
        &["-c", "300"],
        "tests/expected/twelve.txt.c.300.stdin",
    );
}

#[test]
fn test_twelve_stdin_dash_c_300() {
    run_stdin(
        TWELVE,
        &["-", "-c", "300"],
        "tests/expected/twelve.txt.c.300.stdin",
    );
}

#[test]
fn test_twelve_stdin_bytes_3() {
    run_stdin(
        TWELVE,
        &["--bytes", "3"],
        "tests/expected/twelve.txt.bytes.3.stdin",
    );
}

#[test]
fn test_twelve_stdin_dash_bytes_3() {
    run_stdin(
        TWELVE,
        &["-", "--bytes", "3"],
        "tests/expected/twelve.txt.bytes.3.stdin",
    );
}

#[test]
fn test_twelve_stdin_bytes_300() {
    run_stdin(
        TWELVE,
        &["--bytes", "300"],
        "tests/expected/twelve.txt.bytes.300.stdin",
    );
}

#[test]
fn test_twelve_stdin_dash_bytes_300() {
    run_stdin(
        TWELVE,
        &["-", "--bytes", "300"],
        "tests/expected/twelve.txt.bytes.300.stdin",
    );
}

#[test]
fn test_twelve_stdin_n_300() {
    run_stdin(
        TWELVE,
        &["-n", "300"],
        "tests/expected/twelve.txt.n.300.stdin",
    );
}

#[test]
fn test_twelve_stdin_dash_n_300() {
    run_stdin(
        TWELVE,
        &["-", "-n", "300"],
        "tests/expected/twelve.txt.n.300.stdin",
    );
}

#[test]
fn test_twelve_stdin_lines_300() {
    run_stdin(
        TWELVE,
        &["--lines", "300"],
        "tests/expected/twelve.txt.lines.300.stdin",
    );
}

#[test]
fn test_twelve_stdin_dash_lines_300() {
    run_stdin(
        TWELVE,
        &["-", "--lines", "300"],
        "tests/expected/twelve.txt.lines.300.stdin",
    );
}

//all
#[test]
fn test_all() {
    run(&[ALL], "tests/expected/all.txt");
}

#[test]
fn test_all_c_3() {
    run(&[ALL, "-c", "3"], "tests/expected/all.txt.c.3");
}

#[test]
fn test_all_c_300() {
    run(&[ALL, "-c", "300"], "tests/expected/all.txt.c.300");
}

#[test]
fn test_all_bytes_3() {
    run(&[ALL, "--bytes", "3"], "tests/expected/all.txt.bytes.3");
}

#[test]
fn test_all_bytes_300() {
    run(&[ALL, "--bytes", "300"], "tests/expected/all.txt.bytes.300");
}

#[test]
fn test_all_n_3() {
    run(&[ALL, "-n", "3"], "tests/expected/all.txt.n.3");
}

#[test]
fn test_all_n_300() {
    run(&[ALL, "-n", "300"], "tests/expected/all.txt.n.300");
}

#[test]
fn test_all_lines_3() {
    run(&[ALL, "--lines", "3"], "tests/expected/all.txt.lines.3");
}

#[test]
fn test_all_lines_300() {
    run(&[ALL, "--lines", "300"], "tests/expected/all.txt.lines.300");
}

//all stdin
#[test]
fn test_all_stdin() {
    run_stdin(ALL, &[], "tests/expected/all.txt.stdin");
}

#[test]
fn test_all_stdin_dash() {
    run_stdin(ALL, &["-"], "tests/expected/all.txt.stdin");
}

#[test]
fn test_all_stdin_c_3() {
    run_stdin(ALL, &["-c", "3"], "tests/expected/all.txt.c.3.stdin");
}

#[test]
fn test_all_stdin_dash_c_3() {
    run_stdin(ALL, &["-", "-c", "3"], "tests/expected/all.txt.c.3.stdin");
}

#[test]
fn test_all_stdin_c_300() {
    run_stdin(ALL, &["-c", "300"], "tests/expected/all.txt.c.300.stdin");
}

#[test]
fn test_all_stdin_dash_c_300() {
    run_stdin(
        ALL,
        &["-", "-c", "300"],
        "tests/expected/all.txt.c.300.stdin",
    );
}

#[test]
fn test_all_stdin_bytes_3() {
    run_stdin(
        ALL,
        &["--bytes", "3"],
        "tests/expected/all.txt.bytes.3.stdin",
    );
}

#[test]
fn test_all_stdin_dash_bytes_3() {
    run_stdin(
        ALL,
        &["-", "--bytes", "3"],
        "tests/expected/all.txt.bytes.3.stdin",
    );
}

#[test]
fn test_all_stdin_bytes_300() {
    run_stdin(
        ALL,
        &["--bytes", "300"],
        "tests/expected/all.txt.bytes.300.stdin",
    );
}

#[test]
fn test_all_stdin_dash_bytes_300() {
    run_stdin(
        ALL,
        &["-", "--bytes", "300"],
        "tests/expected/all.txt.bytes.300.stdin",
    );
}

#[test]
fn test_all_stdin_n_300() {
    run_stdin(ALL, &["-n", "300"], "tests/expected/all.txt.n.300.stdin");
}

#[test]
fn test_all_stdin_dash_n_300() {
    run_stdin(
        ALL,
        &["-", "-n", "300"],
        "tests/expected/all.txt.n.300.stdin",
    );
}

#[test]
fn test_all_stdin_lines_300() {
    run_stdin(
        ALL,
        &["--lines", "300"],
        "tests/expected/all.txt.lines.300.stdin",
    );
}

#[test]
fn test_all_stdin_dash_lines_300() {
    run_stdin(
        ALL,
        &["-", "--lines", "300"],
        "tests/expected/all.txt.lines.300.stdin",
    );
}
