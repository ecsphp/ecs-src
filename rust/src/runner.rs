use std::cmp::Reverse;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::fixer::{Fixer, apply, apply_some};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::CodingError;
use crate::stream::Stream;
use crate::{diff, lint};

pub struct FileResult {
    pub path: PathBuf,
    pub applied_rules: Vec<&'static str>,
    /// Unified diff of the original and the fixed source, when asked for.
    pub diff: Vec<u8>,
    /// By line.
    pub errors: Vec<CodingError>,
    /// The source holds bytes that are no UTF-8, which the error messages
    /// carry as replacement characters.
    pub invalid_utf8: bool,
}

pub struct RunOptions<'a> {
    pub write: bool,
    pub diffs: bool,
    pub indent: &'static str,
    /// Lints each fixed file before it is written.
    pub php: Option<&'a Path>,
}

/// Fixes one source and returns the result with the rules that changed it.
/// Rules that fight to a draw report nothing, like PHP-CS-Fixer.
pub fn fix_source(fixers: &[Box<dyn Fixer>], src: &[u8]) -> (Vec<u8>, Vec<&'static str>) {
    fix_stream(fixers, src, Stream::from_source(src))
}

/// Like fix_source(), for rules that also look at the path or the indent.
pub fn fix_source_of(
    fixers: &[Box<dyn Fixer>],
    src: &[u8],
    path: &Path,
    indent: &'static str,
) -> (Vec<u8>, Vec<&'static str>) {
    if fixers.iter().all(|f| f.is_report_only()) {
        return (src.to_vec(), Vec::new());
    }
    let mut s = Stream::from_source(src);
    s.path = Some(path.to_path_buf());
    s.set_indent(indent);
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

/// Fixes files in parallel; results come back in input order.
pub fn run(
    fixers: &[Box<dyn Fixer>],
    files: &[PathBuf],
    options: &RunOptions,
    progress: &(dyn Fn() + Sync),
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
                    *slots[i].lock().unwrap() = Some(fix_file(fixers, path, options));
                    progress();
                }
            });
        }
    });
    slots
        .into_iter()
        .map(|m| m.into_inner().unwrap().unwrap())
        .collect()
}

fn is_sniff(f: &dyn Fixer) -> bool {
    f.name().ends_with("Sniff")
}

fn fix_file(
    fixers: &[Box<dyn Fixer>],
    path: &Path,
    options: &RunOptions,
) -> io::Result<FileResult> {
    let src = fs::read(path)?;
    let new_stream = || {
        let mut s = Stream::from_source(&src);
        s.path = Some(path.to_path_buf());
        s.set_indent(options.indent);
        s
    };
    // the lines are those of the file as the run leaves it: with --fix, ECS takes
    // the errors from the last run of the sniffs, when nothing is left to fix
    let mut errors = if options.write
        && fixers
            .iter()
            .any(|f| f.is_report_only() && f.reports_on(path))
        && fixers
            .iter()
            .any(|f| is_sniff(f.as_ref()) && !f.is_report_only())
    {
        let mut s = new_stream();
        apply_some(fixers, &mut s, is_sniff);
        find_errors(fixers, &s.render(), path)
    } else {
        find_errors(fixers, &src, path)
    };
    let (mut after, mut applied_rules) = fix_source_of(fixers, &src, path, options.indent);
    if !applied_rules.is_empty()
        && options.write
        && let Some(php) = options.php
        && lint::is_broken(php, &src)
        && lint::is_broken(php, &after)
    {
        // PHP-CS-Fixer cannot tokenize a file that does not parse, so ECS
        // applies only the sniffs to it
        let mut s = new_stream();
        applied_rules = apply_some(fixers, &mut s, is_sniff);
        after = s.render();
        if after == src {
            applied_rules.clear();
        }
    }
    let mut diff = Vec::new();
    if !applied_rules.is_empty() {
        if options.diffs {
            diff = diff::unified(&src, &after);
        }
        if options.write {
            match options
                .php
                .and_then(|php| lint::lint_fixed(php, &src, &after, &applied_rules))
            {
                Some(error) => {
                    errors.push(error);
                    applied_rules.clear();
                    diff.clear();
                }
                // an existing file keeps its mode
                None => fs::write(path, &after)?,
            }
        }
    }
    Ok(FileResult {
        path: path.to_path_buf(),
        applied_rules,
        diff,
        errors,
        invalid_utf8: str::from_utf8(&src).is_err(),
    })
}
