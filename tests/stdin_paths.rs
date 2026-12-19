use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn lscolors(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_lscolors"));
    command.current_dir(dir).env("LS_COLORS", "di=34:fi=31");
    command
}

fn render_arg(dir: &Path, name: &str) -> Vec<u8> {
    let output = lscolors(dir).arg(name).output().unwrap();
    assert!(output.status.success());
    output.stdout
}

fn render_stdin(dir: &Path, line: &str) -> Vec<u8> {
    let mut child = lscolors(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{line}").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    output.stdout
}

#[test]
fn preserves_indentation_and_literal_paths_in_stdin() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::create_dir(dir.join("folder")).unwrap();
    std::fs::File::create(dir.join(" folder ")).unwrap();

    let rendered_folder = render_arg(dir, "folder");
    let expected = [
        b"\t  ",
        rendered_folder.strip_suffix(b"\n").unwrap(),
        b" \t\n",
    ]
    .concat();
    assert_eq!(render_stdin(dir, "\t  folder \t"), expected);
    for suffix in ["/", "/.", "/./", "//"] {
        let line = format!("\tfolder{suffix} ");
        let expected = [
            b"\t",
            rendered_folder.strip_suffix(b"\n").unwrap(),
            suffix.as_bytes(),
            b" \n",
        ]
        .concat();
        assert_eq!(render_stdin(dir, &line), expected);
    }
    assert_eq!(render_stdin(dir, " folder "), render_arg(dir, " folder "));
    assert_eq!(render_stdin(dir, " missing "), render_arg(dir, " missing "));
}
