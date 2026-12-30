// SPDX-License-Identifier: GPL-3.0-only

//! The desktop entry of a copy of Nikomiru kept anywhere (APP-002, APP-004).

use std::path::Path;

/// The desktop entry with `bin` as its program: the session's `PATH` may
/// not hold `DIR/bin`.
pub fn installed_entry(entry: &str, bin: &Path) -> String {
    let program = quote(&bin.to_string_lossy());
    entry
        .lines()
        .map(|line| {
            if line.starts_with("Exec=") {
                format!("Exec={program} %U")
            } else if line.starts_with("TryExec=") {
                format!("TryExec={}", bin.display())
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// A program path as the desktop entry specification wants it in `Exec`:
/// quoted when it holds a reserved character, with `" ` $ \` escaped; then
/// written as a string value, whose escapes are undone first when the file
/// is read (so a `$` in quotes is `\\$` in the file).
fn quote(path: &str) -> String {
    let reserved = |c: char| c.is_whitespace() || "\"'\\><~|&;$*?#()`".contains(c);
    let quoted = if path.contains(reserved) {
        let mut out = String::from("\"");
        for c in path.chars() {
            if matches!(c, '"' | '`' | '$' | '\\') {
                out.push('\\');
            }
            out.push(c);
        }
        out.push('"');
        out
    } else {
        path.to_string()
    };
    let mut value = String::with_capacity(quoted.len());
    for c in quoted.chars() {
        match c {
            '\\' => value.push_str("\\\\"),
            '\n' => value.push_str("\\n"),
            '\t' => value.push_str("\\t"),
            '\r' => value.push_str("\\r"),
            c => value.push(c),
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_installed_entry_names_the_program() {
        let entry = "[Desktop Entry]\nName=Nikomiru\nExec=nikomiru %U\nTryExec=nikomiru\n";
        assert_eq!(
            installed_entry(entry, Path::new("/home/u/.local/bin/nikomiru")),
            "[Desktop Entry]\nName=Nikomiru\nExec=/home/u/.local/bin/nikomiru %U\nTryExec=/home/u/.local/bin/nikomiru\n"
        );
        assert_eq!(
            installed_entry("Exec=nikomiru %U", Path::new("/home/my user/bin/nikomiru")),
            "Exec=\"/home/my user/bin/nikomiru\" %U\n"
        );
        // the quoting escapes, then the string escapes: `\\$` for `$`, four
        // backslashes for one
        assert_eq!(quote(r#"/a"$b"#), r#""/a\\"\\$b""#);
        assert_eq!(quote(r"/a b\c`"), r#""/a b\\\\c\\`""#);
        assert_eq!(quote("/a\tb"), r#""/a\tb""#);
    }
}
