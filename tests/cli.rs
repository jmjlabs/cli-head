use std::io::Write;
use assert_cmd::Command;
use tempfile::NamedTempFile;

fn tmp(content: &str) -> NamedTempFile {
    let mut f = NamedTempFile::new().unwrap();
    f.write_all(content.as_bytes()).unwrap();
    f
}

#[test]
fn defaults_to_ten_lines() {
    let text = (1..=15).map(|i| format!("line {i}\n")).collect::<String>();
    let expected = (1..=10).map(|i| format!("line {i}\n")).collect::<String>();
    Command::cargo_bin("cli-head")
        .unwrap()
        .write_stdin(text)
        .assert()
        .success()
        .stdout(expected);
}

#[test]
fn supports_bytes_and_multi_file_headers() {
    let f1 = tmp("abcdef\n");
    let f2 = tmp("123456\n");
    let p1 = f1.path().to_str().unwrap();
    let p2 = f2.path().to_str().unwrap();

    Command::cargo_bin("cli-head")
        .unwrap()
        .args(["-c", "3", p1, p2])
        .assert()
        .success()
        .stdout(format!("==> {p1} <==\nabc\n==> {p2} <==\n123"));
}
