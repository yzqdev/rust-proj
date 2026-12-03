use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new(name: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("json2toml-cli-{name}-{nanos}"));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }

    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.path(name);
        fs::write(&path, contents).unwrap();
        path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn binary() -> PathBuf {
    env!("CARGO_BIN_EXE_json2toml").into()
}

fn run(args: &[&str], stdin: Option<&str>) -> std::process::Output {
    let mut command = Command::new(binary());
    command
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if stdin.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.spawn().unwrap();
    if let Some(input) = stdin {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
    }
    child.wait_with_output().unwrap()
}

fn stdout(output: &std::process::Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn converts_file_to_stdout() {
    let dir = TestDir::new("file-stdout");
    let input = dir.write("input with spaces.json", r#"{"name":"示例","ok":true}"#);
    let output = run(&[input.to_str().unwrap(), "--stdout"], None);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("\"name\" = \"示例\""));
    assert!(text.contains("\"ok\" = true"));
}

#[test]
fn writes_output_file() {
    let dir = TestDir::new("output-file");
    let input = dir.write("input.json", r#"{"a":1}"#);
    let output_path = dir.path("nested/output.toml");
    let output = run(
        &[
            input.to_str().unwrap(),
            "-o",
            output_path.to_str().unwrap(),
            "--quiet",
        ],
        None,
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).is_empty());
    assert_eq!(fs::read_to_string(&output_path).unwrap(), "\"a\" = 1\n");
}

#[test]
fn reads_stdin_and_writes_stdout() {
    let output = run(&[], Some(r#"{"value":"hello"}"#));
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("\"value\" = \"hello\""));
}

#[test]
fn reports_missing_file() {
    let dir = TestDir::new("missing-file");
    let output = run(&[dir.path("missing.json").to_str().unwrap()], None);
    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("failed to open"));
}

#[test]
fn reports_invalid_json() {
    let output = run(&[], Some("{invalid"));
    assert!(!output.status.success());
    assert!(stderr(&output).contains("invalid JSON"));
}

#[test]
fn refuses_to_overwrite_without_force() {
    let dir = TestDir::new("overwrite");
    let input = dir.write("input.json", r#"{"a":2}"#);
    let target = dir.write("output.toml", "existing");
    let output = run(
        &[input.to_str().unwrap(), "-o", target.to_str().unwrap()],
        None,
    );
    assert!(!output.status.success());
    assert!(stderr(&output).contains("already exists"));
    assert_eq!(fs::read_to_string(&target).unwrap(), "existing");
}

#[test]
fn force_overwrites_existing_file() {
    let dir = TestDir::new("force");
    let input = dir.write("input.json", r#"{"a":2}"#);
    let target = dir.write("output.toml", "existing");
    let output = run(
        &[
            input.to_str().unwrap(),
            "-o",
            target.to_str().unwrap(),
            "--force",
            "--quiet",
        ],
        None,
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(fs::read_to_string(&target).unwrap(), "\"a\" = 2\n");
}

#[test]
fn compatible_mode_skips_null() {
    let output = run(&["--compatible"], Some(r#"{"a":1,"b":null}"#));
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("\"a\" = 1"));
    assert!(!text.contains("\"b\""));
}

#[test]
fn strict_mode_rejects_null() {
    let output = run(&["--strict"], Some(r#"{"a":null}"#));
    assert!(!output.status.success());
    assert!(stderr(&output).contains("TOML has no null type"));
}

#[test]
fn help_and_version_are_available() {
    let help = run(&["--help"], None);
    assert!(help.status.success());
    assert!(stdout(&help).contains("Usage: json2toml"));

    let version = run(&["--version"], None);
    assert!(version.status.success());
    assert!(stdout(&version).contains("json2toml"));
}
