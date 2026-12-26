use anyhow::Result;
use assert_cmd::Command;
use predicates::prelude::*;
use pretty_assertions::assert_eq;
use std::fs;
use std::fs::File;
use std::io::Read;

const PRG: &str = "headr";
const EMPTY: &str = "./tests/inputs/empty.txt";
const ONE: &str = "./tests/inputs/one.txt";
const TWO: &str = "./tests/inputs/two.txt";
const THREE: &str = "./tests/inputs/three.txt";
const TWELVE: &str = "./tests/inputs/twelve.txt";
const ALL: [&str; 5] = [EMPTY, ONE, TWO, THREE, TWELVE];
const PROTECTED: &str = "./tests/inputs/protected.txt";

#[test]
fn usage() {
    for flag in ["-h", "--help"] {
        Command::cargo_bin(PRG)
            .unwrap()
            .arg(flag)
            .assert()
            .success()
            .stdout(predicate::str::contains("Usage"));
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
    let expected = fs::read_to_string("tests/expected/all.txt").unwrap();
    let non_existant = ["non_existant.txt"];
    let args = [&ALL[..], &non_existant[..]].concat();
    Command::cargo_bin(PRG)
        .unwrap()
        .args(args)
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
        ["-c", "1", "-n", "1"],
        ["-c", "1", "--lines", "1"],
        ["--bytes", "1", "-n", "1"],
        ["--bytes", "1", "--lines", "1"],
    ] {
        Command::cargo_bin(PRG)
            .unwrap()
            .args(args)
            .assert()
            .success()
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
    let expected = fs::read_to_string("tests/expected/all.txt").unwrap();
    let expected_err = format!("headr: cannot open '{PROTECTED}' for reading: Permission denied");
    let args = [&[PROTECTED], &ALL[..]].concat();
    Command::cargo_bin(PRG)
        .unwrap()
        .args(args)
        .assert()
        .success()
        .stderr(predicate::str::is_match(expected_err).unwrap())
        .stdout(expected);
}

#[test]
fn illegal_line_count_1() {
    for arg in ["-n", "--lines"] {
        let illegal_arg = "abc";
        let expected = format!("headr: illegal line count -- {}", illegal_arg);
        Command::cargo_bin(PRG)
            .unwrap()
            .args([TWELVE, arg, illegal_arg])
            .assert()
            .success()
            .stderr(predicate::str::contains(expected));
    }
}

#[test]
fn illegal_line_count_2() {
    for arg in ["-n", "--lines"] {
        let illegal_arg = "0";
        let expected = format!("headr: illegal line count -- {}", illegal_arg);
        Command::cargo_bin(PRG)
            .unwrap()
            .args([TWELVE, arg, illegal_arg])
            .assert()
            .success()
            .stderr(predicate::str::contains(expected));
    }
}

#[test]
fn illegal_line_count_3() {
    for arg in ["-n", "--lines"] {
        let illegal_arg = "-1";
        let expected = format!("headr: illegal line count -- {}", illegal_arg);
        Command::cargo_bin(PRG)
            .unwrap()
            .args([TWELVE, arg, illegal_arg])
            .assert()
            .success()
            .stderr(predicate::str::contains(expected));
    }
}

#[test]
fn illegal_byte_count_1() {
    for arg in ["-c", "--bytes"] {
        let illegal_arg = "abc";
        let expected = format!("headr: illegal byte count -- {}", illegal_arg);
        Command::cargo_bin(PRG)
            .unwrap()
            .args([TWELVE, arg, illegal_arg])
            .assert()
            .success()
            .stderr(predicate::str::contains(expected));
    }
}

#[test]
fn illegal_byte_count_2() {
    for arg in ["-c", "--bytes"] {
        let illegal_arg = "0";
        let expected = format!("headr: illegal byte count -- {}", illegal_arg);
        Command::cargo_bin(PRG)
            .unwrap()
            .args([TWELVE, arg, illegal_arg])
            .assert()
            .success()
            .stderr(predicate::str::contains(expected));
    }
}

#[test]
fn illegal_byte_count_3() {
    for arg in ["-c", "--bytes"] {
        let illegal_arg = "-1";
        let expected = format!("headr: illegal byte count -- {}", illegal_arg);
        Command::cargo_bin(PRG)
            .unwrap()
            .args([TWELVE, arg, illegal_arg])
            .assert()
            .success()
            .stderr(predicate::str::contains(expected));
    }
}

fn run(arguments: &[&str], expected_path: &str) {
    let expected = fs::read_to_string(expected_path)
        .expect(format!("failed to read {}", expected_path).as_str());
    let output = Command::cargo_bin(PRG)
        .unwrap()
        .args(arguments)
        .output()
        .unwrap();

    println!("Status: {}", output.status);
    println!("stdout: {}", String::from_utf8_lossy(&output.stdout));
    println!("stderr: {}", String::from_utf8_lossy(&output.stderr));

    assert!(output.status.success());
    let output = String::from_utf8(output.stdout).expect("invalid UTF-8");
    assert_eq!(output, expected);

    // let mut cmd = Command::cargo_bin(PRG).unwrap();
    // cmd.args(arguments)
    //     .assert()
    //     .success()
    //     .stdout(predicate::str::contains(expected));
}

fn run_stdin(file: &str, arguments: &[&str], expected_path: &str) {
    let expected = fs::read_to_string(expected_path)
        .expect(format!("failed to read {}", expected_path).as_str());
    //let stdin = fs::read_to_string(file).expect(format!("failed to read {}", file).as_str());
    //let stdin = file;
    let mut stdin = String::new();
    let files = file.split(" ");
    for path in files {
        let mut buff = String::new();
        let mut f = fs::File::open(path).unwrap();
        f.read_to_string(&mut buff).unwrap();
        stdin.push_str(buff.as_str());
    }

    let output = Command::cargo_bin(PRG)
        .unwrap()
        .args(arguments)
        .write_stdin(stdin)
        .output()
        .unwrap();
    println!("Status: {}", output.status);
    println!("stdout: {}", String::from_utf8_lossy(&output.stdout));
    println!("stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("invalid UTF-8");
    assert_eq!(stdout, expected);
}
//empty
#[test]
fn test_empty() {
    run(&[EMPTY], "tests/expected/empty.txt");
}

#[test]
fn test_empty_c_3() {
    run(&[EMPTY, "-c", "3"], "tests/expected/empty.txt.c.3");
}

#[test]
fn test_empty_c_300() {
    run(&[EMPTY, "-c", "300"], "tests/expected/empty.txt.c.300");
}

#[test]
fn test_empty_bytes_3() {
    run(&[EMPTY, "--bytes", "3"], "tests/expected/empty.txt.bytes.3");
}

#[test]
fn test_empty_bytes_300() {
    run(
        &[EMPTY, "--bytes", "300"],
        "tests/expected/empty.txt.bytes.300",
    );
}

#[test]
fn test_empty_n_1() {
    run(&[EMPTY, "-n", "1"], "tests/expected/empty.txt.n.1");
}

#[test]
fn test_empty_n_20() {
    run(&[EMPTY, "-n", "20"], "tests/expected/empty.txt.n.20");
}

#[test]
fn test_empty_lines_1() {
    run(&[EMPTY, "--lines", "1"], "tests/expected/empty.txt.lines.1");
}

#[test]
fn test_empty_lines_20() {
    run(
        &[EMPTY, "--lines", "20"],
        "tests/expected/empty.txt.lines.20",
    );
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
fn test_one_n_1() {
    run(&[ONE, "-n", "1"], "tests/expected/one.txt.n.1");
}

#[test]
fn test_one_n_20() {
    run(&[ONE, "-n", "20"], "tests/expected/one.txt.n.20");
}

#[test]
fn test_one_lines_1() {
    run(&[ONE, "--lines", "1"], "tests/expected/one.txt.lines.1");
}

#[test]
fn test_one_lines_20() {
    run(&[ONE, "--lines", "20"], "tests/expected/one.txt.lines.20");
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
fn test_two_n_1() {
    run(&[TWO, "-n", "1"], "tests/expected/two.txt.n.1");
}

#[test]
fn test_two_n_20() {
    run(&[TWO, "-n", "20"], "tests/expected/two.txt.n.20");
}

#[test]
fn test_two_lines_1() {
    run(&[TWO, "--lines", "1"], "tests/expected/two.txt.lines.1");
}

#[test]
fn test_two_lines_20() {
    run(&[TWO, "--lines", "20"], "tests/expected/two.txt.lines.20");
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
fn test_three_n_1() {
    run(&[THREE, "-n", "1"], "tests/expected/three.txt.n.1");
}

#[test]
fn test_three_n_20() {
    run(&[THREE, "-n", "20"], "tests/expected/three.txt.n.20");
}

#[test]
fn test_three_lines_1() {
    run(&[THREE, "--lines", "1"], "tests/expected/three.txt.lines.1");
}

#[test]
fn test_three_lines_20() {
    run(
        &[THREE, "--lines", "20"],
        "tests/expected/three.txt.lines.20",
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
fn test_twelve_n_1() {
    run(&[TWELVE, "-n", "1"], "tests/expected/twelve.txt.n.1");
}

#[test]
fn test_twelve_n_20() {
    run(&[TWELVE, "-n", "20"], "tests/expected/twelve.txt.n.20");
}

#[test]
fn test_twelve_lines_1() {
    run(
        &[TWELVE, "--lines", "1"],
        "tests/expected/twelve.txt.lines.1",
    );
}

#[test]
fn test_twelve_lines_20() {
    run(
        &[TWELVE, "--lines", "20"],
        "tests/expected/twelve.txt.lines.20",
    );
}

//stdin
//empty
#[test]
fn test_empty_stdin() {
    run_stdin(EMPTY, &[], "tests/expected/empty.txt.stdin");
}

#[test]
fn test_empty_stdin_dash() {
    run_stdin(EMPTY, &["-"], "tests/expected/empty.txt.stdin");
}

#[test]
fn test_empty_stdin_c_3() {
    run_stdin(EMPTY, &["-c", "3"], "tests/expected/empty.txt.c.3.stdin");
}

#[test]
fn test_empty_stdin_dash_c_3() {
    run_stdin(
        EMPTY,
        &["-", "-c", "3"],
        "tests/expected/empty.txt.c.3.stdin",
    );
}

#[test]
fn test_empty_stdin_c_300() {
    run_stdin(
        EMPTY,
        &["-c", "300"],
        "tests/expected/empty.txt.c.300.stdin",
    );
}

#[test]
fn test_empty_stdin_dash_c_300() {
    run_stdin(
        EMPTY,
        &["-", "-c", "300"],
        "tests/expected/empty.txt.c.300.stdin",
    );
}

#[test]
fn test_empty_stdin_bytes_3() {
    run_stdin(
        EMPTY,
        &["--bytes", "3"],
        "tests/expected/empty.txt.bytes.3.stdin",
    );
}

#[test]
fn test_empty_stdin_dash_bytes_3() {
    run_stdin(
        EMPTY,
        &["-", "--bytes", "3"],
        "tests/expected/empty.txt.bytes.3.stdin",
    );
}

#[test]
fn test_empty_stdin_bytes_300() {
    run_stdin(
        EMPTY,
        &["--bytes", "300"],
        "tests/expected/empty.txt.bytes.300.stdin",
    );
}

#[test]
fn test_empty_stdin_dash_bytes_300() {
    run_stdin(
        EMPTY,
        &["-", "--bytes", "300"],
        "tests/expected/empty.txt.bytes.300.stdin",
    );
}

#[test]
fn test_empty_stdin_n_20() {
    run_stdin(EMPTY, &["-n", "20"], "tests/expected/empty.txt.n.20.stdin");
}

#[test]
fn test_empty_stdin_dash_n_20() {
    run_stdin(
        EMPTY,
        &["-", "-n", "20"],
        "tests/expected/empty.txt.n.20.stdin",
    );
}

#[test]
fn test_empty_stdin_lines_20() {
    run_stdin(
        EMPTY,
        &["--lines", "20"],
        "tests/expected/empty.txt.lines.20.stdin",
    );
}

#[test]
fn test_empty_stdin_dash_lines_20() {
    run_stdin(
        EMPTY,
        &["-", "--lines", "20"],
        "tests/expected/empty.txt.lines.20.stdin",
    );
}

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
fn test_one_stdin_n_20() {
    run_stdin(ONE, &["-n", "20"], "tests/expected/one.txt.n.20.stdin");
}

#[test]
fn test_one_stdin_dash_n_20() {
    run_stdin(ONE, &["-", "-n", "20"], "tests/expected/one.txt.n.20.stdin");
}

#[test]
fn test_one_stdin_lines_20() {
    run_stdin(
        ONE,
        &["--lines", "20"],
        "tests/expected/one.txt.lines.20.stdin",
    );
}

#[test]
fn test_one_stdin_dash_lines_20() {
    run_stdin(
        ONE,
        &["-", "--lines", "20"],
        "tests/expected/one.txt.lines.20.stdin",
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
fn test_two_stdin_n_20() {
    run_stdin(TWO, &["-n", "20"], "tests/expected/two.txt.n.20.stdin");
}

#[test]
fn test_two_stdin_dash_n_20() {
    run_stdin(TWO, &["-", "-n", "20"], "tests/expected/two.txt.n.20.stdin");
}

#[test]
fn test_two_stdin_lines_20() {
    run_stdin(
        TWO,
        &["--lines", "20"],
        "tests/expected/two.txt.lines.20.stdin",
    );
}

#[test]
fn test_two_stdin_dash_lines_20() {
    run_stdin(
        TWO,
        &["-", "--lines", "20"],
        "tests/expected/two.txt.lines.20.stdin",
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
fn test_three_stdin_n_20() {
    run_stdin(THREE, &["-n", "20"], "tests/expected/three.txt.n.20.stdin");
}

#[test]
fn test_three_stdin_dash_n_20() {
    run_stdin(
        THREE,
        &["-", "-n", "20"],
        "tests/expected/three.txt.n.20.stdin",
    );
}

#[test]
fn test_three_stdin_lines_20() {
    run_stdin(
        THREE,
        &["--lines", "20"],
        "tests/expected/three.txt.lines.20.stdin",
    );
}

#[test]
fn test_three_stdin_dash_lines_20() {
    run_stdin(
        THREE,
        &["-", "--lines", "20"],
        "tests/expected/three.txt.lines.20.stdin",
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
fn test_twelve_stdin_n_20() {
    run_stdin(
        TWELVE,
        &["-n", "20"],
        "tests/expected/twelve.txt.n.20.stdin",
    );
}

#[test]
fn test_twelve_stdin_dash_n_20() {
    run_stdin(
        TWELVE,
        &["-", "-n", "20"],
        "tests/expected/twelve.txt.n.20.stdin",
    );
}

#[test]
fn test_twelve_stdin_lines_20() {
    run_stdin(
        TWELVE,
        &["--lines", "20"],
        "tests/expected/twelve.txt.lines.20.stdin",
    );
}

#[test]
fn test_twelve_stdin_dash_lines_20() {
    run_stdin(
        TWELVE,
        &["-", "--lines", "20"],
        "tests/expected/twelve.txt.lines.20.stdin",
    );
}

//all
#[test]
fn test_all() {
    run(&ALL, "tests/expected/all.txt");
}

#[test]
fn test_all_c_3() {
    let arg = ["-c", "3"];
    run(&[&ALL[..], &arg[..]].concat(), "tests/expected/all.txt.c.3");
}

#[test]
fn test_all_c_300() {
    let arg = ["-c", "300"];
    run(
        &[&ALL[..], &arg[..]].concat(),
        "tests/expected/all.txt.c.300",
    );
}

#[test]
fn test_all_bytes_3() {
    //let arg = ["--byte", "3"];
    let mut args = ALL.to_vec();
    args.push("--bytes");
    args.push("3");
    run(&args, "tests/expected/all.txt.bytes.3");
}

#[test]
fn test_all_bytes_300() {
    let arg = ["--bytes", "300"];
    run(
        &[&ALL[..], &arg[..]].concat(),
        "tests/expected/all.txt.bytes.300",
    );
}

#[test]
fn test_all_n_1() {
    let args = ["-n", "1"];
    run(
        &[&ALL[..], &args[..]].concat(),
        "tests/expected/all.txt.n.1",
    );
}

#[test]
fn test_all_n_20() {
    let args = ["-n", "20"];
    run(
        &[&ALL[..], &args[..]].concat(),
        "tests/expected/all.txt.n.20",
    );
}

#[test]
fn test_all_lines_1() {
    let args = ["--lines", "1"];
    run(
        &[&ALL, &args[..]].concat(),
        "tests/expected/all.txt.lines.1",
    );
}

#[test]
fn test_all_lines_20() {
    let args = ["--lines", "20"];
    run(
        &[&ALL[..], &args[..]].concat(),
        "tests/expected/all.txt.lines.20",
    );
}

//all stdin
#[test]
fn test_all_stdin() {
    run_stdin(ALL.join(" ").as_str(), &[], "tests/expected/all.txt.stdin");
}

#[test]
fn test_all_stdin_dash() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-"],
        "tests/expected/all.txt.stdin",
    );
}

#[test]
fn test_all_stdin_c_3() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-c", "3"],
        "tests/expected/all.txt.c.3.stdin",
    );
}

#[test]
fn test_all_stdin_dash_c_3() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-", "-c", "3"],
        "tests/expected/all.txt.c.3.stdin",
    );
}

#[test]
fn test_all_stdin_c_300() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-c", "300"],
        "tests/expected/all.txt.c.300.stdin",
    );
}

#[test]
fn test_all_stdin_dash_c_300() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-", "-c", "300"],
        "tests/expected/all.txt.c.300.stdin",
    );
}

#[test]
fn test_all_stdin_bytes_3() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["--bytes", "3"],
        "tests/expected/all.txt.bytes.3.stdin",
    );
}

#[test]
fn test_all_stdin_dash_bytes_3() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-", "--bytes", "3"],
        "tests/expected/all.txt.bytes.3.stdin",
    );
}

#[test]
fn test_all_stdin_bytes_300() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["--bytes", "300"],
        "tests/expected/all.txt.bytes.300.stdin",
    );
}

#[test]
fn test_all_stdin_dash_bytes_300() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-", "--bytes", "300"],
        "tests/expected/all.txt.bytes.300.stdin",
    );
}

#[test]
fn test_all_stdin_n_20() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-n", "20"],
        "tests/expected/all.txt.n.20.stdin",
    );
}

#[test]
fn test_all_stdin_dash_n_20() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-", "-n", "20"],
        "tests/expected/all.txt.n.20.stdin",
    );
}

#[test]
fn test_all_stdin_lines_20() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["--lines", "20"],
        "tests/expected/all.txt.lines.20.stdin",
    );
}

#[test]
fn test_all_stdin_dash_lines_20() {
    run_stdin(
        ALL.join(" ").as_str(),
        &["-", "--lines", "20"],
        "tests/expected/all.txt.lines.20.stdin",
    );
}

// from book
//------------------------------------------------------------------

// --------------------------------------------------

fn execute(args: &[&str], expected_file: &str) -> Result<()> {
    // Extra work here due to lossy UTF
    let mut file = File::open(expected_file)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    let expected = String::from_utf8_lossy(&buffer);

    let output = Command::cargo_bin(PRG)?.args(args).output().expect("fail");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    Ok(())
}

// --------------------------------------------------
fn execute_stdin(args: &[&str], input_file: &str, expected_file: &str) -> Result<()> {
    // Extra work here due to lossy UTF
    let mut file = File::open(expected_file)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    let expected = String::from_utf8_lossy(&buffer);
    let input = fs::read_to_string(input_file)?;

    let output = Command::cargo_bin(PRG)?
        .write_stdin(input)
        .args(args)
        .output()
        .expect("fail");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    Ok(())
}

// --------------------------------------------------
#[test]
fn empty() -> Result<()> {
    execute(&[EMPTY], "tests/expected/empty.txt.out")
}

// --------------------------------------------------
#[test]
fn empty_n2() -> Result<()> {
    execute(&[EMPTY, "-n", "2"], "tests/expected/empty.txt.n2.out")
}

// --------------------------------------------------
#[test]
fn empty_n4() -> Result<()> {
    execute(&[EMPTY, "-n", "4"], "tests/expected/empty.txt.n4.out")
}

// --------------------------------------------------
#[test]
fn empty_c2() -> Result<()> {
    execute(&[EMPTY, "-c", "2"], "tests/expected/empty.txt.c2.out")
}

// --------------------------------------------------
#[test]
fn empty_c4() -> Result<()> {
    execute(&[EMPTY, "-c", "4"], "tests/expected/empty.txt.c4.out")
}

// --------------------------------------------------
#[test]
fn one() -> Result<()> {
    execute(&[ONE], "tests/expected/one.txt.out")
}

#[test]
fn one_n2() -> Result<()> {
    execute(&[ONE, "-n", "2"], "tests/expected/one.txt.n2.out")
}

#[test]
fn one_n4() -> Result<()> {
    execute(&[ONE, "-n", "4"], "tests/expected/one.txt.n4.out")
}

#[test]
fn one_c1() -> Result<()> {
    execute(&[ONE, "-c", "1"], "tests/expected/one.txt.c1.out")
}

#[test]
fn one_c2() -> Result<()> {
    execute(&[ONE, "-c", "2"], "tests/expected/one.txt.c2.out")
}

#[test]
fn one_c4() -> Result<()> {
    execute(&[ONE, "-c", "4"], "tests/expected/one.txt.c4.out")
}

#[test]
fn one_stdin() -> Result<()> {
    execute_stdin(&[], ONE, "tests/expected/one.txt.out")
}

#[test]
fn one_n2_stdin() -> Result<()> {
    execute_stdin(&["-n", "2"], ONE, "tests/expected/one.txt.n2.out")
}

#[test]
fn one_n4_stdin() -> Result<()> {
    execute_stdin(&["-n", "4"], ONE, "tests/expected/one.txt.n4.out")
}

#[test]
fn one_c1_stdin() -> Result<()> {
    execute_stdin(&["-c", "1"], ONE, "tests/expected/one.txt.c1.out")
}

#[test]
fn one_c2_stdin() -> Result<()> {
    execute_stdin(&["-c", "2"], ONE, "tests/expected/one.txt.c2.out")
}

#[test]
fn one_c4_stdin() -> Result<()> {
    execute_stdin(&["-c", "4"], ONE, "tests/expected/one.txt.c4.out")
}

// --------------------------------------------------
#[test]
fn two() -> Result<()> {
    execute(&[TWO], "tests/expected/two.txt.out")
}

#[test]
fn two_n2() -> Result<()> {
    execute(&[TWO, "-n", "2"], "tests/expected/two.txt.n2.out")
}

#[test]
fn two_n4() -> Result<()> {
    execute(&[TWO, "-n", "4"], "tests/expected/two.txt.n4.out")
}

#[test]
fn two_c2() -> Result<()> {
    execute(&[TWO, "-c", "2"], "tests/expected/two.txt.c2.out")
}

#[test]
fn two_c4() -> Result<()> {
    execute(&[TWO, "-c", "4"], "tests/expected/two.txt.c4.out")
}

#[test]
fn two_stdin() -> Result<()> {
    execute_stdin(&[], TWO, "tests/expected/two.txt.out")
}

#[test]
fn two_n2_stdin() -> Result<()> {
    execute_stdin(&["-n", "2"], TWO, "tests/expected/two.txt.n2.out")
}

#[test]
fn two_n4_stdin() -> Result<()> {
    execute_stdin(&["-n", "4"], TWO, "tests/expected/two.txt.n4.out")
}

#[test]
fn two_c2_stdin() -> Result<()> {
    execute_stdin(&["-c", "2"], TWO, "tests/expected/two.txt.c2.out")
}

#[test]
fn two_c4_stdin() -> Result<()> {
    execute_stdin(&["-c", "4"], TWO, "tests/expected/two.txt.c4.out")
}

// --------------------------------------------------
#[test]
fn three() -> Result<()> {
    execute(&[THREE], "tests/expected/three.txt.out")
}

#[test]
fn three_n2() -> Result<()> {
    execute(&[THREE, "-n", "2"], "tests/expected/three.txt.n2.out")
}

#[test]
fn three_n4() -> Result<()> {
    execute(&[THREE, "-n", "4"], "tests/expected/three.txt.n4.out")
}

#[test]
fn three_c2() -> Result<()> {
    execute(&[THREE, "-c", "2"], "tests/expected/three.txt.c2.out")
}

#[test]
fn three_c4() -> Result<()> {
    execute(&[THREE, "-c", "4"], "tests/expected/three.txt.c4.out")
}

#[test]
fn three_stdin() -> Result<()> {
    execute_stdin(&[], THREE, "tests/expected/three.txt.out")
}

#[test]
fn three_n2_stdin() -> Result<()> {
    execute_stdin(&["-n", "2"], THREE, "tests/expected/three.txt.n2.out")
}

#[test]
fn three_n4_stdin() -> Result<()> {
    execute_stdin(&["-n", "4"], THREE, "tests/expected/three.txt.n4.out")
}

#[test]
fn three_c2_stdin() -> Result<()> {
    execute_stdin(&["-c", "2"], THREE, "tests/expected/three.txt.c2.out")
}

#[test]
fn three_c4_stdin() -> Result<()> {
    execute_stdin(&["-c", "4"], THREE, "tests/expected/three.txt.c4.out")
}

// --------------------------------------------------
#[test]
fn twelve() -> Result<()> {
    execute(&[TWELVE], "tests/expected/twelve.txt.out")
}

#[test]
fn twelve_n2() -> Result<()> {
    execute(&[TWELVE, "-n", "2"], "tests/expected/twelve.txt.n2.out")
}

#[test]
fn twelve_n4() -> Result<()> {
    execute(&[TWELVE, "-n", "4"], "tests/expected/twelve.txt.n4.out")
}

#[test]
fn twelve_c2() -> Result<()> {
    execute(&[TWELVE, "-c", "2"], "tests/expected/twelve.txt.c2.out")
}

#[test]
fn twelve_c4() -> Result<()> {
    execute(&[TWELVE, "-c", "4"], "tests/expected/twelve.txt.c4.out")
}

#[test]
fn twelve_stdin() -> Result<()> {
    execute_stdin(&[], TWELVE, "tests/expected/twelve.txt.out")
}

#[test]
fn twelve_n2_stdin() -> Result<()> {
    execute_stdin(&["-n", "2"], TWELVE, "tests/expected/twelve.txt.n2.out")
}

#[test]
fn twelve_n4_stdin() -> Result<()> {
    execute_stdin(&["-n", "4"], TWELVE, "tests/expected/twelve.txt.n4.out")
}

#[test]
fn twelve_c2_stdin() -> Result<()> {
    execute_stdin(&["-c", "2"], TWELVE, "tests/expected/twelve.txt.c2.out")
}

#[test]
fn twelve_c4_stdin() -> Result<()> {
    execute_stdin(&["-c", "4"], TWELVE, "tests/expected/twelve.txt.c4.out")
}

// --------------------------------------------------
#[test]
fn multiple_files() -> Result<()> {
    execute(&[EMPTY, ONE, TWO, THREE, TWELVE], "tests/expected/all.out")
}

#[test]
fn multiple_files_n2() -> Result<()> {
    execute(
        &[EMPTY, ONE, TWO, THREE, TWELVE, "-n", "2"],
        "tests/expected/all.n2.out",
    )
}

#[test]
fn multiple_files_n4() -> Result<()> {
    execute(
        &["-n", "4", EMPTY, ONE, TWO, THREE, TWELVE],
        "tests/expected/all.n4.out",
    )
}

#[test]
fn multiple_files_c1() -> Result<()> {
    execute(
        &[EMPTY, ONE, TWO, THREE, TWELVE, "-c", "1"],
        "tests/expected/all.c1.out",
    )
}

#[test]
fn multiple_files_c2() -> Result<()> {
    execute(
        &[EMPTY, ONE, TWO, THREE, TWELVE, "-c", "2"],
        "tests/expected/all.c2.out",
    )
}

#[test]
fn multiple_files_c4() -> Result<()> {
    execute(
        &["-c", "4", EMPTY, ONE, TWO, THREE, TWELVE],
        "tests/expected/all.c4.out",
    )
}
