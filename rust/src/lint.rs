//! Lints fixed code with "php -l" before it is written, as blink does: a fixed
//! file that no longer parses is left unchanged.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use regex::Regex;

use crate::phpcs_report::CodingError;

/// The checker named on a file left unfixed because the fixed code does not parse.
pub const LINT_CHECKER: &str = "blink";

static PARSE_ERROR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"Parse error:\s+(.+?) in Standard input code on line (\d+)").unwrap()
});

/// $BLINK_PHP (ECS sets it to its own PHP), else php on PATH, else no lint.
pub fn resolve_php_binary() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("BLINK_PHP").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(explicit));
    }
    let name = if cfg!(windows) { "php.exe" } else { "php" };
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// The error to report when the fixed code does not parse but the original does;
/// an original that does not parse either is not the rules' fault.
pub fn lint_fixed(
    php: &Path,
    original: &[u8],
    after: &[u8],
    applied_rules: &[&str],
) -> Option<CodingError> {
    let (message, line) = lint(php, after)?;
    if lint(php, original).is_some() {
        return None;
    }
    Some(CodingError {
        line,
        message: format!(
            "File left unchanged: the fixed code does not parse ({message}). Applied checkers: {}",
            applied_rules.join(", ")
        ),
        checker: LINT_CHECKER.to_string(),
    })
}

/// "php -l" finds a parse error in the code, which PHP-CS-Fixer cannot tokenize;
/// a compile error like a closure in a constant expression does not count.
pub fn is_broken(php: &Path, code: &[u8]) -> bool {
    lint(php, code).is_some_and(|(_, line)| line > 0)
}

/// The parse error and its line when "php -l" fails; a PHP binary that cannot
/// run counts as a pass, so it never blocks fixing. "-n" skips php.ini and the
/// extensions, which take most of the time; "<?" is inline HTML, as in the lexer.
fn lint(php: &Path, code: &[u8]) -> Option<(String, usize)> {
    let mut child = Command::new(php)
        .args(["-n", "-d", "short_open_tag=0", "-l"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        // php may exit before it reads all of a broken file
        let _ = stdin.write_all(code);
    }
    let output = child.wait_with_output().ok()?;
    if output.status.success() {
        return None;
    }
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    match PARSE_ERROR.captures(&text) {
        Some(m) => Some((m[1].to_string(), m[2].parse().unwrap_or(0))),
        None => Some((text.trim().to_string(), 0)),
    }
}
