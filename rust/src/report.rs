//! ECS's console and JSON output, as blink's reporter writes them: numbered diff
//! blocks with "Applied checkers", the errors table and one status line.

use std::io::{self, IsTerminal, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::phpcs_report::CodingError;
use crate::runner::FileResult;

struct Formatter<'a> {
    w: &'a mut dyn Write,
    color: bool,
}

/// One error with the file it is in.
struct FileError<'a> {
    path: &'a Path,
    error: &'a CodingError,
    invalid_utf8: bool,
}

/// Writes the console report and returns the exit code: 0 when clean or after a
/// fix that leaves no errors, else 1.
pub fn report(
    w: &mut dyn Write,
    color: bool,
    results: &[FileResult],
    is_fixer: bool,
    show_diffs: bool,
) -> i32 {
    let mut f = Formatter { w, color };
    let diffs: Vec<&FileResult> = results
        .iter()
        .filter(|r| !r.applied_rules.is_empty())
        .collect();
    let mut errors = file_errors(results);

    if show_diffs {
        f.report_file_diffs(&diffs);
    }

    if diffs.is_empty() && errors.is_empty() {
        f.success("No errors found. Great job - your code is shiny in style!");
        return 0;
    }

    f.new_line(2);

    let n = diffs.len();
    if is_fixer {
        f.print_errors(&mut errors);
        if errors.is_empty() {
            f.success(&format!(
                "{n} error{} successfully fixed and no other errors found!",
                plural(n)
            ));
            return 0;
        }
        f.error_count_status(errors.len());
        return 1;
    }

    if !errors.is_empty() {
        f.new_line(1);
        f.print_errors(&mut errors);
        f.error_count_status(errors.len());
    }
    if n == 0 {
        return 1;
    }
    let verb = if n == 1 { "error is" } else { "errors are" };
    let good_news = if errors.is_empty() {
        ""
    } else {
        "Good news is that "
    };
    f.warning(&format!(
        "{good_news}{n} {verb} fixable! Just add \"--fix\" to console command and rerun to apply."
    ));
    1
}

fn file_errors(results: &[FileResult]) -> Vec<FileError<'_>> {
    results
        .iter()
        .flat_map(|r| {
            r.errors.iter().map(|error| FileError {
                path: &r.path,
                error,
                invalid_utf8: r.invalid_utf8,
            })
        })
        .collect()
}

impl Formatter<'_> {
    fn report_file_diffs(&mut self, results: &[&FileResult]) {
        if results.is_empty() {
            return;
        }
        self.new_line(1);
        let cwd = working_directory();
        for (i, r) in results.iter().enumerate() {
            self.new_line(2);
            let title = format!("{}) {}", i + 1, relative_path(cwd.as_deref(), &r.path));
            let title = self.bold(title.as_bytes());
            self.writeln(&title);
            self.new_line(1);
            let diff = self.format_diff(&r.diff);
            self.writeln(&diff);
            self.new_line(1);
            let heading = self.underscore(b"Applied checkers:");
            self.writeln(&heading);
            self.new_line(1);
            for rule in &r.applied_rules {
                self.writeln(format!(" * {rule}").as_bytes());
            }
            self.new_line(1);
        }
    }

    /// Frames the diff, writes hunk headers as "@@ Line N @@" and colors the
    /// lines, as ECS's ColorConsoleDiffFormatter does.
    fn format_diff(&self, diff: &[u8]) -> Vec<u8> {
        let mut end = diff.len();
        while end > 0 && diff[end - 1] == b'\n' {
            end -= 1;
        }
        let mut lines: Vec<Vec<u8>> = Vec::new();
        for line in diff[..end].split(|&c| c == b'\n') {
            let line = match line {
                b"--- Original" | b"+++ New" => continue,
                b" " => Vec::new(),
                [b'@', ..] => self.fg(&hunk_header(line), 36),
                [b'+', ..] => self.fg(line, 32),
                [b'-', ..] => self.fg(line, 31),
                _ => line.to_vec(),
            };
            lines.push(line);
        }
        let mut out = self.fg(b"    ---------- begin diff ----------", 33);
        out.push(b'\n');
        out.extend_from_slice(&lines.join(&b'\n'));
        out.push(b'\n');
        out.extend_from_slice(&self.fg(b"    ----------- end diff -----------", 33));
        out.push(b'\n');
        out
    }

    /// EasyCodingStandardStyle::printErrors, sorted by file and line.
    fn print_errors(&mut self, errors: &mut [FileError]) {
        errors.sort_by(|a, b| {
            a.path
                .as_os_str()
                .cmp(b.path.as_os_str())
                .then(a.error.line.cmp(&b.error.line))
        });
        let cwd = working_directory();
        let width = error_table_width();
        let separator = format!(" {}", "-".repeat(width.max(0) as usize));
        for e in errors.iter() {
            self.writeln(separator.as_bytes());
            let location = format!(
                " {}:{}",
                relative_path(cwd.as_deref(), e.path),
                e.error.line
            );
            self.writeln(location.as_bytes());
            self.writeln(separator.as_bytes());
            let message = format!(
                "{}\n\n Reported by: \"{}\"",
                e.error.message, e.error.checker
            )
            .replace('\r', "");
            self.writeln(format!(" {}", php_wordwrap(&message, width)).as_bytes());
            self.writeln(separator.as_bytes());
            self.new_line(1);
        }
    }

    /// ECS's "Found N errors that need to be fixed manually."
    fn error_count_status(&mut self, n: usize) {
        let need = if n == 1 { "s" } else { "" };
        self.status_line(
            "[ERROR]",
            &format!(
                "Found {n} error{} that need{need} to be fixed manually.",
                plural(n)
            ),
            31,
        );
    }

    fn success(&mut self, message: &str) {
        self.status_line("[OK]", message, 32);
    }

    fn warning(&mut self, message: &str) {
        self.status_line("[WARNING]", message, 33);
    }

    fn status_line(&mut self, tag: &str, message: &str, color: u8) {
        self.new_line(1);
        let line = self.fg(format!(" {tag} {message}").as_bytes(), color);
        self.writeln(&line);
    }

    fn new_line(&mut self, n: usize) {
        let _ = self.w.write_all(&b"\n".repeat(n));
    }

    fn writeln(&mut self, s: &[u8]) {
        let _ = self.w.write_all(s);
        let _ = self.w.write_all(b"\n");
    }

    fn fg(&self, s: &[u8], code: u8) -> Vec<u8> {
        self.wrap(s, &format!("\x1b[{code}m"), "\x1b[39m")
    }

    fn bold(&self, s: &[u8]) -> Vec<u8> {
        self.wrap(s, "\x1b[1m", "\x1b[22m")
    }

    fn underscore(&self, s: &[u8]) -> Vec<u8> {
        self.wrap(s, "\x1b[4m", "\x1b[24m")
    }

    fn wrap(&self, s: &[u8], start: &str, end: &str) -> Vec<u8> {
        if !self.color {
            return s.to_vec();
        }
        [start.as_bytes(), s, end.as_bytes()].concat()
    }
}

/// ColorConsoleDiffFormatter turns "@@ -67,6 +67,8 @@" into "@@ Line 67 @@".
fn hunk_header(line: &[u8]) -> Vec<u8> {
    let parse = || -> Option<Vec<u8>> {
        let text = std::str::from_utf8(line).ok()?;
        let (from, to) = text
            .strip_prefix("@@ -")?
            .strip_suffix(" @@")?
            .split_once(" +")?;
        let (start, count) = from.split_once(',')?;
        let (to_start, to_count) = to.split_once(',')?;
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
        (digits(start) && digits(count) && digits(to_start) && digits(to_count))
            .then(|| format!("@@ Line {start} @@").into_bytes())
    };
    parse().unwrap_or_else(|| line.to_vec())
}

/// EasyCodingStandardStyle::getTerminalWidth.
fn error_table_width() -> i64 {
    const BULGARIAN_CONSTANT: i64 = 8;
    std::env::var("COLUMNS")
        .ok()
        .and_then(|c| c.parse::<i64>().ok())
        .unwrap_or(120)
        - BULGARIAN_CONSTANT
}

/// PHP's wordwrap($text, $width, "\n", false).
fn php_wordwrap(text: &str, width: i64) -> String {
    let mut b = text.as_bytes().to_vec();
    let (mut last_start, mut last_space) = (0i64, 0i64);
    for current in 0..b.len() {
        let c = text.as_bytes()[current];
        let pos = current as i64;
        if c == b'\n' {
            last_start = pos + 1;
            last_space = pos + 1;
        } else if c == b' ' {
            if pos - last_start >= width {
                b[current] = b'\n';
                last_start = pos + 1;
            }
            last_space = pos;
        } else if pos - last_start >= width && last_start != last_space {
            b[last_space as usize] = b'\n';
            last_start = last_space + 1;
        }
    }
    String::from_utf8_lossy(&b).into_owned()
}

/// ECS's run summary: files, time and memory, grey, after a blank line.
pub fn footer(w: &mut dyn Write, color: bool, files: usize, elapsed: Duration) {
    let f = Formatter {
        w: &mut io::sink(),
        color,
    };
    let mut line = format!(" // {files} files · {}", format_elapsed(elapsed));
    if let Some(bytes) = peak_memory() {
        line.push_str(&format!(" · {} MB", bytes / (1024 * 1024)));
    }
    let line = f.fg(line.as_bytes(), 90);
    let _ = w.write_all(b"\n");
    let _ = w.write_all(&line);
    let _ = w.write_all(b"\n");
}

/// Seconds past 5 s, milliseconds below.
fn format_elapsed(d: Duration) -> String {
    if d > Duration::from_secs(5) {
        format!("{:.2} s", d.as_secs_f64())
    } else {
        format!("{}ms", d.as_millis())
    }
}

#[cfg(unix)]
fn peak_memory() -> Option<u64> {
    #[repr(C)]
    struct Rusage {
        times: [i64; 4],
        max_rss: i64,
        rest: [i64; 13],
    }
    unsafe extern "C" {
        fn getrusage(who: i32, usage: *mut Rusage) -> i32;
    }
    let mut usage = Rusage {
        times: [0; 4],
        max_rss: 0,
        rest: [0; 13],
    };
    // SAFETY: the struct has the layout of struct rusage on 64-bit Linux and macOS
    if unsafe { getrusage(0, &mut usage) } != 0 {
        return None;
    }
    let max_rss = u64::try_from(usage.max_rss).ok()?;
    // Linux counts kilobytes, macOS bytes
    Some(if cfg!(target_os = "macos") {
        max_rss
    } else {
        max_rss * 1024
    })
}

#[cfg(windows)]
fn peak_memory() -> Option<u64> {
    #[repr(C)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        rest: [usize; 7],
    }
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn K32GetProcessMemoryInfo(
            process: *mut std::ffi::c_void,
            counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }
    let mut counters = ProcessMemoryCounters {
        cb: size_of::<ProcessMemoryCounters>() as u32,
        page_fault_count: 0,
        peak_working_set_size: 0,
        rest: [0; 7],
    };
    // SAFETY: the struct has the layout of PROCESS_MEMORY_COUNTERS
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) };
    (ok != 0).then_some(counters.peak_working_set_size as u64)
}

#[cfg(not(any(unix, windows)))]
fn peak_memory() -> Option<u64> {
    None
}

/// Writes ECS's JsonOutputFormatter report and returns the exit code of report().
/// Files are keyed by absolute path: those with errors first (by relative path and
/// line), then the others with a diff (by relative path).
pub fn report_json(w: &mut dyn Write, results: &[FileResult], is_fixer: bool) -> i32 {
    let cwd = working_directory();
    let rel = |p: &Path| relative_path(cwd.as_deref(), p);
    let mut errors = file_errors(results);
    errors.sort_by(|a, b| {
        rel(a.path)
            .cmp(&rel(b.path))
            .then(a.error.line.cmp(&b.error.line))
    });
    let mut diffs: Vec<&FileResult> = results
        .iter()
        .filter(|r| !r.applied_rules.is_empty())
        .collect();
    diffs.sort_by_key(|r| rel(&r.path));

    struct JsonFile<'a> {
        path: String,
        errors: Vec<&'a FileError<'a>>,
        diffs: Vec<&'a FileResult>,
    }
    let mut files: Vec<JsonFile> = Vec::new();
    let mut file_of = |path: &Path| -> usize {
        let path = absolute_path(path);
        match files.iter().position(|f| f.path == path) {
            Some(i) => i,
            None => {
                files.push(JsonFile {
                    path,
                    errors: Vec::new(),
                    diffs: Vec::new(),
                });
                files.len() - 1
            }
        }
    };
    let mut placed = Vec::new();
    for e in &errors {
        placed.push((file_of(e.path), Some(e), None));
    }
    for r in &diffs {
        placed.push((file_of(&r.path), None, Some(*r)));
    }
    for (i, error, diff) in placed {
        files[i].errors.extend(error);
        files[i].diffs.extend(diff);
    }

    let mut out = String::new();
    out.push_str("{\n    \"totals\": {\n");
    out.push_str(&format!("        \"errors\": {},\n", errors.len()));
    out.push_str(&format!("        \"diffs\": {}\n    }},\n", diffs.len()));
    if files.is_empty() {
        out.push_str("    \"files\": []\n}\n");
    } else {
        out.push_str("    \"files\": {\n");
        for (n, file) in files.iter().enumerate() {
            out.push_str(&format!(
                "        {}: {{\n",
                json_string(file.path.as_bytes())
            ));
            let mut sections = Vec::new();
            if !file.errors.is_empty() {
                let items: Vec<String> = file
                    .errors
                    .iter()
                    .map(|e| {
                        // ECS encodes with JSON_INVALID_UTF8_IGNORE, which drops the bytes
                        let message = if e.invalid_utf8 {
                            without_invalid_utf8(&e.error.message)
                        } else {
                            e.error.message.clone()
                        };
                        let e = e.error;
                        format!(
                            "                {{\n                    \"line\": {},\n                    \"file_path\": {},\n                    \"message\": {},\n                    \"source_class\": {}\n                }}",
                            e.line,
                            json_string(file.path.as_bytes()),
                            json_string(message.as_bytes()),
                            json_string(e.checker.as_bytes())
                        )
                    })
                    .collect();
                sections.push(format!(
                    "            \"errors\": [\n{}\n            ]",
                    items.join(",\n")
                ));
            }
            if !file.diffs.is_empty() {
                let items: Vec<String> = file
                    .diffs
                    .iter()
                    .map(|r| {
                        let checkers: Vec<String> = r
                            .applied_rules
                            .iter()
                            .map(|c| format!("                        {}", json_string(c.as_bytes())))
                            .collect();
                        format!(
                            "                {{\n                    \"diff\": {},\n                    \"applied_checkers\": [\n{}\n                    ]\n                }}",
                            json_string(&r.diff),
                            checkers.join(",\n")
                        )
                    })
                    .collect();
                sections.push(format!(
                    "            \"diffs\": [\n{}\n            ]",
                    items.join(",\n")
                ));
            }
            out.push_str(&sections.join(",\n"));
            out.push_str("\n        }");
            out.push_str(if n + 1 < files.len() { ",\n" } else { "\n" });
        }
        out.push_str("    }\n}\n");
    }
    let _ = w.write_all(out.as_bytes());

    if errors.is_empty() && (diffs.is_empty() || is_fixer) {
        0
    } else {
        1
    }
}

/// The message of a file that is no UTF-8 as ECS encodes it, with
/// JSON_INVALID_UTF8_IGNORE: without the bytes that are no UTF-8, which are
/// replacement characters by now.
fn without_invalid_utf8(message: &str) -> String {
    message.replace(char::REPLACEMENT_CHARACTER, "")
}

/// A JSON string as Go's encoder writes it without HTML escaping: invalid UTF-8
/// becomes \ufffd, and U+2028 and U+2029 are escaped.
fn json_string(s: &[u8]) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for chunk in s.utf8_chunks() {
        for c in chunk.valid().chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\u{8}' => out.push_str("\\b"),
                '\u{c}' => out.push_str("\\f"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                '\u{2028}' => out.push_str("\\u2028"),
                '\u{2029}' => out.push_str("\\u2029"),
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        // Go reads each invalid byte as one replacement character
        for _ in chunk.invalid() {
            out.push_str("\\ufffd");
        }
    }
    out.push('"');
    out
}

/// The realpath() ECS uses for JSON file keys.
fn absolute_path(path: &Path) -> String {
    let joined = match working_directory() {
        Some(cwd) if !path.is_absolute() => clean(&cwd.join(path)),
        _ => clean(path),
    };
    let resolved = std::fs::canonicalize(&joined)
        .map(strip_verbatim)
        .unwrap_or(joined);
    resolved.to_string_lossy().into_owned()
}

/// Windows canonicalize() writes "\\?\C:\..."; Go's EvalSymlinks writes "C:\...".
fn strip_verbatim(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => path,
    }
}

/// Go's os.Getwd(): $PWD when it names the working directory, which keeps the
/// symlinks of the path the user is in.
fn working_directory() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Some(pwd) = std::env::var_os("PWD").map(PathBuf::from)
            && pwd.is_absolute()
            && let (Ok(a), Ok(b)) = (std::fs::metadata(&pwd), std::fs::metadata("."))
            && a.dev() == b.dev()
            && a.ino() == b.ino()
        {
            return Some(pwd);
        }
    }
    Some(cwd)
}

/// A path relative to cwd, with "/" on Windows too, as Symfony's makePathRelative
/// writes it for ECS.
pub fn relative_path(cwd: Option<&Path>, path: &Path) -> String {
    let Some(cwd) = cwd else {
        return path.to_string_lossy().into_owned();
    };
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        clean(&cwd.join(path))
    };
    let (base, target) = (clean(cwd), clean(&path));
    let base_parts: Vec<Component> = base.components().collect();
    let target_parts: Vec<Component> = target.components().collect();
    if base_parts.first() != target_parts.first() {
        // on another drive: makePathRelative keeps the absolute path
        return to_slash(&path);
    }
    let common = base_parts
        .iter()
        .zip(&target_parts)
        .take_while(|(a, b)| a == b)
        .count();
    let mut rel = PathBuf::new();
    for _ in common..base_parts.len() {
        rel.push("..");
    }
    for part in &target_parts[common..] {
        rel.push(part.as_os_str());
    }
    if rel.as_os_str().is_empty() {
        return ".".to_string();
    }
    to_slash(&rel)
}

/// Go's filepath.Clean, for paths: "." and ".." resolved by their text.
fn clean(path: &Path) -> PathBuf {
    let mut out: Vec<Component> = Vec::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => match out.last() {
                Some(Component::Normal(_)) => {
                    out.pop();
                }
                Some(Component::RootDir | Component::Prefix(_)) => {}
                _ => out.push(part),
            },
            _ => out.push(part),
        }
    }
    if out.is_empty() {
        return PathBuf::from(".");
    }
    out.iter().collect()
}

fn to_slash(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text.into_owned()
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// ECS's progress line on a terminal; silent when stderr is piped.
pub struct Progress {
    active: bool,
    label: &'static str,
    total: usize,
    state: Mutex<(usize, usize, Option<Instant>)>,
}

/// The minimum time between two frames of the icon.
const PULSE_INTERVAL: Duration = Duration::from_millis(450);

/// A bloom that grows from a dot to a star and back.
const ICON_FRAMES: [&str; 10] = ["·", "∘", "○", "◯", "✦", "✧", "✦", "◯", "○", "∘"];

impl Progress {
    pub fn new(fix: bool, total: usize) -> Self {
        let progress = Progress {
            active: io::stderr().is_terminal(),
            label: if fix { "fixing" } else { "checking" },
            total,
            state: Mutex::new((0, 0, None)),
        };
        if progress.active {
            progress.render(&mut progress.state.lock().unwrap());
        }
        progress
    }

    pub fn total(&self) -> usize {
        self.total
    }

    /// Moves one file on; safe to call from the workers.
    pub fn advance(&self) {
        if !self.active {
            return;
        }
        let mut state = self.state.lock().unwrap();
        if state.0 < self.total {
            state.0 += 1;
        }
        self.render(&mut state);
    }

    /// Clears the line.
    pub fn finish(&self) {
        if self.active {
            eprint!("\r{}\r", " ".repeat(28 + 24));
        }
    }

    fn render(&self, state: &mut (usize, usize, Option<Instant>)) {
        if self.total == 0 {
            return;
        }
        let now = Instant::now();
        if state.2.is_none_or(|last| now - last >= PULSE_INTERVAL) {
            state.1 += 1;
            state.2 = Some(now);
        }
        let icon = ICON_FRAMES[state.1 % ICON_FRAMES.len()];
        eprint!("\r \x1b[38;2;215;119;87m{icon}\x1b[0m {}..", self.label);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_path_reads_paths_from_cwd() {
        let cwd = Path::new("/p");
        assert_eq!(
            relative_path(Some(cwd), Path::new("/p/src/A.php")),
            "src/A.php"
        );
        assert_eq!(
            relative_path(Some(cwd), Path::new("./src/A.php")),
            "src/A.php"
        );
        assert_eq!(
            relative_path(Some(cwd), Path::new("src//A.php")),
            "src/A.php"
        );
        assert_eq!(
            relative_path(Some(cwd), Path::new("/q/A.php")),
            "../q/A.php"
        );
        assert_eq!(
            relative_path(Some(cwd), Path::new("../q/A.php")),
            "../q/A.php"
        );
    }

    #[test]
    fn wordwrap_breaks_at_spaces() {
        assert_eq!(php_wordwrap("aaa bbb ccc", 5), "aaa\nbbb\nccc");
        assert_eq!(php_wordwrap("aaaaaaa bb", 5), "aaaaaaa\nbb");
    }

    #[test]
    fn error_messages_drop_invalid_utf8() {
        let message = String::from_utf8_lossy(b"Class name \"\xa9\" is wrong").into_owned();
        assert_eq!(without_invalid_utf8(&message), "Class name \"\" is wrong");
    }

    #[test]
    fn json_keeps_a_replacement_character_of_a_utf8_file() {
        let json = |invalid_utf8| {
            let result = FileResult {
                path: "a.php".into(),
                applied_rules: Vec::new(),
                diff: Vec::new(),
                errors: vec![CodingError {
                    line: 1,
                    message: "Class name \"a\u{fffd}b\" is wrong".to_string(),
                    checker: "Sniff".to_string(),
                }],
                invalid_utf8,
            };
            let mut out = Vec::new();
            report_json(&mut out, &[result], false);
            String::from_utf8(out).unwrap()
        };
        assert!(json(false).contains("Class name \\\"a\u{fffd}b\\\" is wrong"));
        assert!(json(true).contains("Class name \\\"ab\\\" is wrong"));
    }

    #[test]
    fn json_strings_escape_as_go_does() {
        assert_eq!(json_string(b"a\"\\\n\x01<&>"), r#""a\"\\\n\u0001<&>""#);
        assert_eq!(json_string(b"\xff\xe2\x80\xa8"), r#""\ufffd\u2028""#);
    }

    #[test]
    fn hunk_headers_name_the_line() {
        assert_eq!(hunk_header(b"@@ -67,6 +67,8 @@"), b"@@ Line 67 @@");
        assert_eq!(hunk_header(b"@@ -1 +1 @@"), b"@@ -1 +1 @@");
    }
}
