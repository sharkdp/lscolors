use std::env;
use std::io;
use std::io::prelude::*;
use std::path::Path;

use lscolors::{LsColors, Style};

#[cfg(all(
    not(feature = "nu-ansi-term"),
    not(feature = "gnu_legacy"),
    not(feature = "ansi_term"),
    not(feature = "crossterm"),
    not(feature = "owo-colors")
))]
compile_error!(
    "one feature must be enabled: ansi_term, nu-ansi-term, crossterm, gnu_legacy, owo-colors"
);

fn write_path(handle: &mut dyn Write, ls_colors: &LsColors, path: &str) -> io::Result<()> {
    for (component, style) in ls_colors.style_for_path_components(Path::new(path)) {
        #[cfg(any(feature = "nu-ansi-term", feature = "gnu_legacy"))]
        {
            let ansi_style = style.map(Style::to_nu_ansi_term_style).unwrap_or_default();
            write!(handle, "{}", ansi_style.paint(component.to_string_lossy()))?;
        }

        #[cfg(feature = "ansi_term")]
        {
            let ansi_style = style.map(Style::to_ansi_term_style).unwrap_or_default();
            write!(handle, "{}", ansi_style.paint(component.to_string_lossy()))?;
        }

        #[cfg(feature = "crossterm")]
        {
            let ansi_style = style.map(Style::to_crossterm_style).unwrap_or_default();
            write!(handle, "{}", ansi_style.apply(component.to_string_lossy()))?;
        }
        #[cfg(feature = "owo-colors")]
        {
            use owo_colors::OwoColorize;
            let ansi_style = style.map(Style::to_owo_colors_style).unwrap_or_default();
            write!(handle, "{}", component.to_string_lossy().style(ansi_style))?;
        }
    }
    Ok(())
}

fn write_input_path(handle: &mut dyn Write, ls_colors: &LsColors, line: &str) -> io::Result<()> {
    let after_indent = line.trim_start_matches([' ', '\t']);
    let trimmed = after_indent.trim_end_matches([' ', '\t']);
    if trimmed.is_empty() || trimmed == line {
        return write_path(handle, ls_colors, line);
    }

    // Keep an existing literal path, including a symlink with a missing target.
    let original = Path::new(line).symlink_metadata();
    if original.is_ok()
        || original.is_err_and(|error| error.kind() == io::ErrorKind::PermissionDenied)
        || Path::new(trimmed).symlink_metadata().is_err()
    {
        return write_path(handle, ls_colors, line);
    }

    let indent_len = line.len() - after_indent.len();
    handle.write_all(&line.as_bytes()[..indent_len])?;
    write_path(handle, ls_colors, trimmed)?;
    // Path components omit trailing separators and current-directory
    // components. Keep that text before restoring the trailing whitespace.
    let mut end = trimmed;
    while let Some(shorter) = end
        .strip_suffix(std::path::is_separator)
        .or_else(|| end.strip_suffix('.'))
    {
        if Path::new(shorter) != Path::new(end) {
            break;
        }
        end = shorter;
    }
    handle.write_all(&after_indent.as_bytes()[end.len()..])
}

fn run() -> io::Result<()> {
    let ls_colors = LsColors::from_env().unwrap_or_default();

    let stdout = io::stdout();
    let mut stdout = stdout.lock();

    let mut args = env::args();

    if args.len() >= 2 {
        // Skip program name
        args.next();

        for arg in args {
            write_path(&mut stdout, &ls_colors, &arg)?;
            writeln!(stdout)?;
        }
    } else {
        let stdin = io::stdin();
        let mut buf = vec![];

        while let Ok(size) = stdin.lock().read_until(b'\n', &mut buf) {
            if size == 0 {
                break;
            }

            let path_str = String::from_utf8_lossy(&buf[..(buf.len() - 1)]);
            #[cfg(windows)]
            let path_str = path_str.trim_end_matches('\r');
            write_input_path(&mut stdout, &ls_colors, path_str.as_ref())?;
            writeln!(stdout)?;

            buf.clear();
        }
    }

    Ok(())
}

fn main() {
    run().ok();
}
