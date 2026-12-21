use std::cmp::Reverse;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::fixer::{Fixer, apply};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::CodingError;
use crate::stream::Stream;

pub struct FileResult {
    pub path: PathBuf,
    pub applied_rules: Vec<&'static str>,
    /// By line.
    pub errors: Vec<CodingError>,
}

/// Fixes one source and returns the result with the rules that changed it.
/// Rules that fight to a draw report nothing, like PHP-CS-Fixer.
pub fn fix_source(fixers: &[Box<dyn Fixer>], src: &[u8]) -> (Vec<u8>, Vec<&'static str>) {
    fix_stream(fixers, src, Stream::from_source(src))
}

/// Like fix_source(), for rules that also look at the path.
pub fn fix_source_of(
    fixers: &[Box<dyn Fixer>],
    src: &[u8],
    path: &Path,
) -> (Vec<u8>, Vec<&'static str>) {
    if fixers.iter().all(|f| f.is_report_only()) {
        return (src.to_vec(), Vec::new());
    }
    let mut s = Stream::from_source(src);
    s.path = Some(path.to_path_buf());
    fix_stream(fixers, src, s)
}

fn fix_stream(
    fixers: &[Box<dyn Fixer>],
    src: &[u8],
    mut s: Stream,
) -> (Vec<u8>, Vec<&'static str>) {
    let applied = apply(fixers, &mut s);
    let after = s.render();
    if after == src {
        return (after, Vec::new());
    }
    (after, applied)
}

/// What the rules find in a source and cannot fix, by line.
pub fn find_errors(fixers: &[Box<dyn Fixer>], src: &[u8], path: &Path) -> Vec<CodingError> {
    let reporting: Vec<_> = fixers
        .iter()
        .filter(|f| f.is_report_only() && f.reports_on(path))
        .collect();
    if reporting.is_empty() {
        return Vec::new();
    }
    let file = PhpcsFile::new(src.to_vec());
    let mut errors: Vec<_> = reporting
        .iter()
        .flat_map(|f| f.errors(&file, path))
        .collect();
    errors.sort_by_key(|e| e.line);
    errors
}

/// Collects .php files under paths, sorted.
pub fn find_files(paths: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for p in paths {
        walk(p, &mut out)?;
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// Dependency directories never worth scanning, as in blink's finder.
const ALWAYS_SKIP_DIRS: &[&str] = &["vendor", "node_modules", ".git"];

fn walk(p: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    if p.is_dir() {
        for entry in fs::read_dir(p)? {
            let path = entry?.path();
            if path.is_dir()
                && path
                    .file_name()
                    .is_some_and(|n| ALWAYS_SKIP_DIRS.iter().any(|d| n == *d))
            {
                continue;
            }
            walk(&path, out)?;
        }
    } else if p.extension().is_some_and(|e| e == "php") {
        out.push(p.to_path_buf());
    }
    Ok(())
}

/// Fixes files in parallel; results come back in input order.
pub fn run(
    fixers: &[Box<dyn Fixer>],
    files: &[PathBuf],
    write: bool,
) -> io::Result<Vec<FileResult>> {
    let next = AtomicUsize::new(0);
    let slots: Vec<Mutex<Option<io::Result<FileResult>>>> =
        files.iter().map(|_| Mutex::new(None)).collect();
    let workers = thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(files.len().max(1));
    // largest files first, so no core is left with a big one at the end
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by_cached_key(|&i| Reverse(fs::metadata(&files[i]).map_or(0, |m| m.len())));
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&i) = order.get(n) else { break };
                    let path = &files[i];
                    *slots[i].lock().unwrap() = Some(fix_file(fixers, path, write));
                }
            });
        }
    });
    slots
        .into_iter()
        .map(|m| m.into_inner().unwrap().unwrap())
        .collect()
}

fn fix_file(fixers: &[Box<dyn Fixer>], path: &Path, write: bool) -> io::Result<FileResult> {
    let src = fs::read(path)?;
    let errors = find_errors(fixers, &src, path);
    let (after, applied_rules) = fix_source_of(fixers, &src, path);
    if write && !applied_rules.is_empty() {
        fs::write(path, after)?;
    }
    Ok(FileResult {
        path: path.to_path_buf(),
        applied_rules,
        errors,
    })
}
