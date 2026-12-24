//! Architecture gate: production code under `src/` must not contain panicking
//! shortcuts (`.unwrap()`, `.expect(`, `panic!`, `todo!`, `unimplemented!`,
//! `unreachable!`) or leftover `dbg!` calls.
//!
//! `rustc` and stable Clippy restriction lints are not configured in this crate,
//! so this invariant is enforced by an executable test instead. Lines inside
//! `#[cfg(test)]` modules, comments, and string literals are ignored.
use std::fs;
use std::path::{Path, PathBuf};

const BANNED: &[&str] = &[
    ".unwrap()",
    ".expect(",
    "panic!(",
    "todo!(",
    "unimplemented!(",
    "unreachable!(",
    "dbg!(",
];

fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read src dir") {
        let path = entry.expect("read dir entry").path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Removes `//` comments and the contents of string literals from one line.
fn strip_comments_and_strings(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            if c == '\\' {
                chars.next();
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        if c == '"' {
            in_string = true;
        } else if c == '/' && chars.peek() == Some(&'/') {
            break;
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn production_code_has_no_panicking_shortcuts() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_sources(&src, &mut files);
    files.sort();
    assert!(
        !files.is_empty(),
        "architecture gate found no sources in src/"
    );

    let mut violations = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).expect("read source file");
        let mut test_module_depth: Option<usize> = None;
        let mut depth = 0usize;
        let mut pending_cfg_test = false;
        for (idx, raw) in text.lines().enumerate() {
            let code = strip_comments_and_strings(raw);
            let trimmed = code.trim();
            if trimmed.starts_with("#[cfg(test)]") {
                pending_cfg_test = true;
            } else if pending_cfg_test && trimmed.contains('{') {
                test_module_depth = Some(depth);
                pending_cfg_test = false;
            } else if !trimmed.is_empty() {
                pending_cfg_test = false;
            }

            if test_module_depth.is_none() {
                for pattern in BANNED {
                    if code.contains(pattern) {
                        let rel = file.strip_prefix(&src).unwrap_or(file).display();
                        violations.push(format!("src/{rel}:{}: banned `{pattern}`", idx + 1));
                    }
                }
            }

            depth += code.matches('{').count();
            depth = depth.saturating_sub(code.matches('}').count());
            if let Some(start) = test_module_depth {
                if depth <= start {
                    test_module_depth = None;
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "architecture gate violated: panicking shortcut in production code:\n  {}",
        violations.join("\n  ")
    );
}

#[test]
fn parser_behaviour_is_unchanged() {
    assert_eq!(
        arch_gate_fail::parse_setting("retries=3"),
        Ok(("retries".to_string(), 3))
    );
    assert_eq!(
        arch_gate_fail::parse_setting("retries"),
        Err(arch_gate_fail::ParseError::MissingSeparator)
    );
}
