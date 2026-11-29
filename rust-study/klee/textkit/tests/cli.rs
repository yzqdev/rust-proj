use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("textkit-cli-{name}-{nanos}"));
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

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn binary() -> PathBuf {
    env!("CARGO_BIN_EXE_textkit").into()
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
fn reverse_from_argument() {
    let output = run(&["reverse", "Hello"], None);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "olleH\n");
}

#[test]
fn count_from_stdin() {
    let output = run(&["count"], Some("Hello 世界\nsecond line"));
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "chars: 20\nwords: 5\nlines: 2\n");
}

#[test]
fn count_json_from_stdin() {
    let output = run(&["count", "--json"], Some("one two"));
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "{\"chars\":7,\"words\":2,\"lines\":1}\n");
}

#[test]
fn slug_from_argument() {
    let output = run(&["slug", "  Hello, Rust 世界!  "], None);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "hello-rust\n");
}

#[test]
fn bytes_from_argument() {
    let output = run(&["bytes", "aa"], None);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "61: 2\n");
}

#[test]
fn reads_input_file() {
    let dir = TempDir::new("input");
    let input = dir.write("input with spaces.txt", "中文");
    let output = run(&["reverse", "--input", input.to_str().unwrap()], None);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "文中\n");
}

#[test]
fn writes_output_file() {
    let dir = TempDir::new("output");
    fs::create_dir_all(dir.path("nested")).unwrap();
    let output_path = dir.path("nested/out.txt");
    let output = run(
        &[
            "slug",
            "Hello World",
            "--output",
            output_path.to_str().unwrap(),
        ],
        None,
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(fs::read_to_string(&output_path).unwrap(), "hello-world\n");
}

#[test]
fn refuses_to_overwrite() {
    let dir = TempDir::new("overwrite");
    let target = dir.write("out.txt", "existing");
    let output = run(
        &["slug", "New Value", "--output", target.to_str().unwrap()],
        None,
    );
    assert!(!output.status.success());
    assert!(stderr(&output).contains("already exists"));
    assert_eq!(fs::read_to_string(&target).unwrap(), "existing");
}

#[test]
fn reports_missing_file() {
    let dir = TempDir::new("missing");
    let output = run(
        &[
            "reverse",
            "--input",
            dir.path("missing.txt").to_str().unwrap(),
        ],
        None,
    );
    assert!(!output.status.success());
    assert!(stderr(&output).contains("failed to open"));
}

#[test]
fn md5_file_from_argument() {
    let dir = TempDir::new("md5-file");
    let file = dir.write("hello.txt", "hello");
    let output = run(&["md5-file", file.to_str().unwrap()], None);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "5d41402abc4b2a76b9719d911017c592\n");
}

#[test]
fn md5_file_stats_go_to_stderr() {
    let dir = TempDir::new("md5-stats");
    let file = dir.write("hello.txt", "hello");
    let output = run(&["md5-file", file.to_str().unwrap(), "--stats"], None);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "5d41402abc4b2a76b9719d911017c592\n");
    let text = stderr(&output);
    assert!(text.contains("bytes: 5"));
    assert!(text.contains("mode: stream"));
}

#[test]
fn md5_file_json_output() {
    let dir = TempDir::new("md5-json");
    let file = dir.write("hello.txt", "hello");
    let output = run(&["md5-file", file.to_str().unwrap(), "--json"], None);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "{\"md5\":\"5d41402abc4b2a76b9719d911017c592\",\"bytes\":5,\"mmap\":false}\n"
    );
}

#[test]
fn md5_file_prints_elapsed_by_default() {
    let dir = TempDir::new("md5-elapsed");
    let file = dir.write("hello.txt", "hello");
    let output = run(&["md5-file", file.to_str().unwrap()], None);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "5d41402abc4b2a76b9719d911017c592\n");
    let text = stderr(&output);
    assert!(text.contains("elapsed:"));
    assert!(text.contains("stream"));
    assert!(text.contains("MiB/s"));
}

#[test]
fn help_and_version_are_available() {
    let help = run(&["--help"], None);
    assert!(help.status.success());
    assert!(stdout(&help).contains("Usage: textkit"));

    let version = run(&["--version"], None);
    assert!(version.status.success());
    assert!(stdout(&version).contains("textkit"));
}
