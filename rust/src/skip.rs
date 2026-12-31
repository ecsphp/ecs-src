//! Which files ECS skip paths leave out, and the walk that finds the files: a
//! port of blink's finder, which mirrors ECS's FileInfoMatcher and Symfony
//! Finder. Paths are compared as strings, so they stay as the caller built them.

use std::fs;
use std::io;
use std::path::Path;

/// Dependency directories never worth scanning.
const ALWAYS_SKIP_DIRS: &[&str] = &["vendor", "node_modules", ".git"];

/// Matches file paths against ECS skip paths: a path is skipped when it equals
/// a pattern, starts or ends with it, matches it with fnmatch (where "*"
/// crosses "/"), or, after realpath, lies under it or matches it with fnmatch.
pub struct PathMatcher {
    patterns: Vec<SkipPattern>,
}

struct SkipPattern {
    /// As configured, for the exact-equality check.
    raw: String,
    /// After FnMatchPathNormalizer; "" matches nothing more.
    normalized: String,
    /// normalized with "\" as "/", for fnmatch.
    glob: String,
    /// Realpath of normalized, "/"-separated; "" if it does not resolve.
    real: String,
    real_is_file: bool,
    real_is_dir: bool,
}

impl PathMatcher {
    pub fn new(patterns: &[String]) -> Self {
        let patterns = patterns
            .iter()
            .map(|raw| {
                let normalized = normalize_for_fnmatch(raw);
                let mut p = SkipPattern {
                    raw: raw.clone(),
                    glob: String::new(),
                    real: String::new(),
                    real_is_file: false,
                    real_is_dir: false,
                    normalized,
                };
                if !p.normalized.is_empty() {
                    p.glob = slashed(&p.normalized);
                    if let Some(real) = realpath(&p.normalized) {
                        p.real = slashed(&real);
                        if let Ok(meta) = fs::metadata(&p.real) {
                            p.real_is_file = meta.is_file();
                            p.real_is_dir = meta.is_dir();
                        }
                    }
                }
                p
            })
            .collect();
        PathMatcher { patterns }
    }

    /// The path is skipped by any of the patterns.
    pub fn matches(&self, path: &Path) -> bool {
        self.matches_str(&path.to_string_lossy())
    }

    fn matches_str(&self, path: &str) -> bool {
        let glob = slashed(path);
        let mut resolved = false;
        let mut real: Option<String> = None;
        for p in &self.patterns {
            if path == p.raw {
                return true;
            }
            if p.normalized.is_empty() {
                continue;
            }
            if path.starts_with(&p.normalized) || path.ends_with(&p.normalized) {
                return true;
            }
            if fnmatch(&p.glob, &glob) || fnmatch(&format!("*/{}", p.glob), &glob) {
                return true;
            }
            if !resolved {
                resolved = true;
                real = realpath(path).map(|r| slashed(&r));
            }
            let Some(real) = &real else {
                continue;
            };
            if p.real.is_empty() {
                // a glob has no realpath, so match it against the file's: the
                // file may be given relative to cwd
                if fnmatch(&p.glob, real) {
                    return true;
                }
                continue;
            }
            if p.real_is_file {
                if *real == p.real {
                    return true;
                }
                continue;
            }
            let prefix = if p.real_is_dir {
                // a directory covers what is below it, not a sibling it prefixes
                format!("{}/", p.real.trim_end_matches('/'))
            } else {
                p.real.clone()
            };
            if real.starts_with(&prefix) {
                return true;
            }
        }
        false
    }
}

/// ECS's FnMatchPathNormalizer.
fn normalize_for_fnmatch(path: &str) -> String {
    if path.starts_with('*') || path.ends_with('*') {
        return format!("*{}*", path.trim_matches('*'));
    }
    if path.contains("..") {
        return realpath(path).unwrap_or_default();
    }
    path.to_string()
}

/// PHP's realpath(): the path is joined to the working directory without
/// cleaning, so a ".." resolves after the symlink in front of it.
fn realpath(path: &str) -> Option<String> {
    let abs = if Path::new(path).is_absolute() {
        path.to_string()
    } else {
        let wd = std::env::current_dir().ok()?;
        format!("{}/{path}", wd.to_string_lossy())
    };
    let real = fs::canonicalize(abs).ok()?;
    Some(real.to_string_lossy().into_owned())
}

fn slashed(path: &str) -> String {
    path.replace('\\', "/")
}

/// PHP's fnmatch() with no flags: "*" and "?" also match "/". Backslash escapes
/// are not handled: ECS turns "\" into "/" in skip paths.
pub fn fnmatch(pattern: &str, name: &str) -> bool {
    let (pattern, name) = (pattern.as_bytes(), name.as_bytes());
    let (mut px, mut nx) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while px < pattern.len() || nx < name.len() {
        if px < pattern.len() {
            match pattern[px] {
                b'*' => {
                    star = Some((px, nx));
                    px += 1;
                    continue;
                }
                b'?' => {
                    if nx < name.len() {
                        px += 1;
                        nx += 1;
                        continue;
                    }
                }
                b'[' => {
                    if nx < name.len() {
                        match match_bracket(&pattern[px..], name[nx]) {
                            Some((true, width)) => {
                                px += width;
                                nx += 1;
                                continue;
                            }
                            Some((false, _)) => {}
                            None if name[nx] == b'[' => {
                                px += 1;
                                nx += 1;
                                continue;
                            }
                            None => {}
                        }
                    }
                }
                c => {
                    if nx < name.len() && name[nx] == c {
                        px += 1;
                        nx += 1;
                        continue;
                    }
                }
            }
        }
        // backtrack: let the last "*" swallow one more byte
        if let Some((star_px, star_nx)) = star.filter(|&(_, n)| n < name.len()) {
            star = Some((star_px, star_nx + 1));
            px = star_px + 1;
            nx = star_nx + 1;
            continue;
        }
        return false;
    }
    true
}

/// Matches ch against the bracket expression that opens p: whether ch matched
/// and the width of the expression, None when it is unterminated (the "[" is
/// then a literal).
fn match_bracket(p: &[u8], ch: u8) -> Option<(bool, usize)> {
    let mut i = 1;
    let mut negate = false;
    if i < p.len() && (p[i] == b'!' || p[i] == b'^') {
        negate = true;
        i += 1;
    }
    let mut matched = false;
    let mut first = true;
    loop {
        if i >= p.len() {
            return None;
        }
        let c = p[i];
        if c == b']' && !first {
            i += 1;
            break;
        }
        first = false;
        if c == b'['
            && i + 1 < p.len()
            && p[i + 1] == b':'
            && let Some(end) = p[i + 2..].windows(2).position(|w| w == b":]")
        {
            if in_char_class(&p[i + 2..i + 2 + end], ch) {
                matched = true;
            }
            i += 2 + end + 2;
            continue;
        }
        i += 1;
        if i + 1 < p.len() && p[i] == b'-' && p[i + 1] != b']' {
            if c <= ch && ch <= p[i + 1] {
                matched = true;
            }
            i += 2;
            continue;
        }
        if ch == c {
            matched = true;
        }
    }
    Some((matched != negate, i))
}

/// ch is in the POSIX class name, in the C locale.
fn in_char_class(name: &[u8], ch: u8) -> bool {
    let upper = ch.is_ascii_uppercase();
    let lower = ch.is_ascii_lowercase();
    let digit = ch.is_ascii_digit();
    let graph = ch > b' ' && ch < 0x7f;
    match name {
        b"alpha" => upper || lower,
        b"digit" => digit,
        b"alnum" => upper || lower || digit,
        b"upper" => upper,
        b"lower" => lower,
        b"xdigit" => ch.is_ascii_hexdigit(),
        b"space" => ch == b' ' || (b'\t'..=b'\r').contains(&ch),
        b"blank" => ch == b' ' || ch == b'\t',
        b"punct" => graph && !upper && !lower && !digit,
        b"graph" => graph,
        b"print" => graph || ch == b' ',
        b"cntrl" => ch < b' ' || ch == 0x7f,
        _ => false,
    }
}

/// Skip paths as ECS's SkippedCriteriaResolver reads withSkip(): a path
/// without "*" is kept only if it exists, then each one is normalized.
pub fn resolve_skip_paths(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|path| path.contains('*') || fs::metadata(path.as_str()).is_ok())
        .map(|path| normalize_path(path))
        .collect()
}

/// ECS's PathNormalizer: "\" becomes "/", runs of "/" collapse, "." segments
/// go and ".." drops the segment before it (textually), a leading "/" and a
/// "scheme://" prefix are kept, and a trailing "/" is not.
pub fn normalize_path(path: &str) -> String {
    let mut scheme = "";
    let mut path = path;
    if let Some(i) = path.find("://")
        && i > 0
        && path.len() > i + 3
        && path.as_bytes()[..i].iter().all(u8::is_ascii_lowercase)
    {
        scheme = &path[..i];
        path = &path[i + 3..];
    }
    let mut path = path.replace('\\', "/");
    while path.contains("//") {
        path = path.replace("//", "/");
    }
    let root = if path.starts_with('/') { "/" } else { "" };
    let mut parts: Vec<&str> = Vec::new();
    let mut scheme = scheme.to_string();
    for part in path.trim_matches('/').split('/') {
        match part {
            "." => {}
            ".." => {
                let removed = parts.pop().unwrap_or("");
                // stepping out of a .phar drops the phar:// scheme
                if scheme == "phar" && removed.ends_with(".phar") {
                    scheme.clear();
                }
            }
            _ => parts.push(part),
        }
    }
    let start = if scheme.is_empty() {
        String::new()
    } else {
        format!("{scheme}://")
    };
    format!("{start}{root}{}", parts.join("/"))
}

/// Every file with one of the extensions below paths that no skip path matches,
/// and how many there were before skipping, as ECS counts them. A path that is
/// a file itself counts with any extension, as in ECS. Skips match each
/// found file, never a directory while walking, so a caller with its own list
/// of files filters it with `PathMatcher::matches`. The paths are built as
/// Symfony Finder does: the source as typed, trailing "/" trimmed, then "/"
/// and the path below it.
pub fn find(
    paths: &[String],
    skip: &[String],
    extensions: &[String],
) -> io::Result<(Vec<String>, usize)> {
    let suffixes: Vec<String> = extensions.iter().map(|e| format!(".{e}")).collect();
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut discovered = 0;
    let skipped = PathMatcher::new(skip);
    let mut visit = |path: String| {
        if seen.contains(&path) {
            return;
        }
        seen.insert(path.clone());
        discovered += 1;
        if !skipped.matches_str(&path) {
            out.push(path);
        }
    };
    for p in paths {
        let meta = fs::metadata(p).map_err(|e| path_error("stat", p, e))?;
        if !meta.is_dir() {
            visit(p.clone());
            continue;
        }
        walk(&finder_base(p), &mut |path| {
            if suffixes.iter().any(|suffix| path.ends_with(suffix)) {
                visit(path);
            }
        })?;
    }
    Ok((out, discovered))
}

/// Names the path as Go's os package does: "stat foo: no such file or directory".
pub fn path_error(op: &str, path: &str, e: io::Error) -> io::Error {
    let text = e.to_string();
    let text = match text.find(" (os error ") {
        Some(end) => {
            let mut message = text[..end].to_string();
            if let Some(first) = message.get_mut(..1) {
                first.make_ascii_lowercase();
            }
            message
        }
        None => text,
    };
    io::Error::new(e.kind(), format!("{op} {path}: {text}"))
}

/// The prefix Symfony Finder puts before the paths below dir: dir with trailing
/// "/" trimmed (except the root "/" itself), then "/".
fn finder_base(dir: &str) -> String {
    if dir == "/" {
        return dir.to_string();
    }
    format!("{}/", dir.trim_end_matches('/'))
}

/// Visits every file below base (which ends in "/") in lexical order. Like
/// Finder without followLinks, it does not descend into symlinked directories,
/// and it never enters a dependency directory below the source.
fn walk(base: &str, visit: &mut impl FnMut(String)) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(base)?.collect::<io::Result<_>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let path = format!("{base}{name}");
        let kind = entry.file_type()?;
        if kind.is_dir() {
            if ALWAYS_SKIP_DIRS.contains(&name.as_ref()) {
                continue;
            }
            walk(&format!("{path}/"), visit)?;
            continue;
        }
        // Finder's files() keeps a link only when it resolves to a file
        if kind.is_symlink() && !fs::metadata(&path).is_ok_and(|m| m.is_file()) {
            continue;
        }
        visit(path);
    }
    Ok(())
}

/// The path matches any of the skip paths (see `PathMatcher`).
pub fn skipped(path: &Path, skip: &[String]) -> bool {
    PathMatcher::new(skip).matches(path)
}
