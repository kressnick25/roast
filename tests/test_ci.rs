use assert_cmd::Command;
use std::fs;

const SORTED: &str = "{\n\t\"a\": 1,\n\t\"b\": 2\n}\n";
const UNSORTED: &str = "{\n\t\"b\": 2,\n\t\"a\": 1\n}\n";

#[test]
fn ci_checks_all_files_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first.json");
    let second = dir.path().join("second.json");
    fs::write(&first, SORTED).unwrap();
    fs::write(&second, UNSORTED).unwrap();

    let result = Command::cargo_bin("roast")
        .unwrap()
        .arg("--ci")
        .arg(&first)
        .arg(&second)
        .assert()
        .code(1)
        .stdout("");
    let output = String::from_utf8_lossy(&result.get_output().stderr);
    assert!(output.contains("first.json - OK"));
    assert!(output.contains("second.json - WouldChange"));
    assert_eq!(fs::read_to_string(&first).unwrap(), SORTED);
    assert_eq!(fs::read_to_string(&second).unwrap(), UNSORTED);

    Command::cargo_bin("roast")
        .unwrap()
        .arg(&second)
        .assert()
        .success();
    Command::cargo_bin("roast")
        .unwrap()
        .arg("--ci")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(fs::read_to_string(&second).unwrap(), SORTED);
}

#[test]
fn ci_respects_array_and_formatting_options() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("array.json");
    let input = "[\r\n  \"z\",\r\n  \"a\"\r\n]\r\n";
    fs::write(&file, input).unwrap();

    for (extra, code) in [
        (vec![], 0),
        (vec!["--arrays"], 1),
        (vec!["--lineEnding", "lf"], 1),
    ] {
        Command::cargo_bin("roast")
            .unwrap()
            .args(["--ci", "--silent", "--spaces"])
            .args(extra)
            .arg(&file)
            .assert()
            .code(code)
            .stdout("")
            .stderr("");
        assert_eq!(fs::read_to_string(&file).unwrap(), input);
    }
}

#[test]
fn ci_checks_stdin_without_printing_sorted_json() {
    for (input, code) in [(SORTED, 0), (UNSORTED, 1)] {
        Command::cargo_bin("roast")
            .unwrap()
            .arg("--ci")
            .write_stdin(input)
            .assert()
            .code(code)
            .stdout("");
    }
}

#[test]
fn ci_fails_on_invalid_json() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("invalid.json");
    fs::write(&file, "{").unwrap();
    Command::cargo_bin("roast")
        .unwrap()
        .arg("--ci")
        .arg(&file)
        .assert()
        .code(1);
    assert_eq!(fs::read_to_string(file).unwrap(), "{");
}

#[test]
fn dry_run_still_previews_changes_without_failing() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("input.json");
    fs::write(&file, UNSORTED).unwrap();
    Command::cargo_bin("roast")
        .unwrap()
        .arg("--dry")
        .arg(&file)
        .assert()
        .success();
    Command::cargo_bin("roast")
        .unwrap()
        .args(["--dry", "--ci"])
        .arg(&file)
        .assert()
        .code(2);
    assert_eq!(fs::read_to_string(file).unwrap(), UNSORTED);
}
