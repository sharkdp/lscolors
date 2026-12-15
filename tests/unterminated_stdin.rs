use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn render(dir: &Path, input: &[u8]) -> Vec<u8> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lscolors"))
        .current_dir(dir)
        .env("LS_COLORS", "di=34:fi=31")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    output.stdout
}

#[test]
fn preserves_the_complete_final_path_without_a_newline() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("café")).unwrap();
    std::fs::File::create(dir.path().join("plain")).unwrap();
    for prefix in ["", "plain\n"] {
        for final_path in ["plain", "café"] {
            let terminated = format!("{prefix}{final_path}\n");
            let unterminated = format!("{prefix}{final_path}");
            let expected = render(dir.path(), terminated.as_bytes());
            assert!(expected
                .windows(final_path.len())
                .any(|w| w == final_path.as_bytes()));
            assert_eq!(render(dir.path(), unterminated.as_bytes()), expected);
        }
    }
    assert!(render(dir.path(), b"").is_empty());
}

#[cfg(windows)]
#[test]
fn accepts_crlf_record_separators() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        render(dir.path(), b"foo\r\nbar\r\n"),
        render(dir.path(), b"foo\nbar\n")
    );
}
