//! The command line, shared by ecs-rust and binaries with custom rules.

use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use crate::report::{self, Progress};
use crate::runner::{self, RunOptions};
use crate::{config, ecs_config, lint, rules, skip, toml_config};

const USAGE: &str = "ecs-rust - token-based PHP coding standard tool

Usage:
  ecs-rust [paths...]            check paths (default: .)
  ecs-rust --fix [paths...]      fix paths in place
  ecs-rust --no-diffs [paths...] hide per-file diffs
  ecs-rust --output-format json  report as ECS's JSON output (default: console)
  ecs-rust --config FILE ...     use a {\"rules\": [...]} config
  ecs-rust --ecs-config FILE ... use an ECS dump-config JSON (blink mode)
  ecs-rust list-checkers         list registered fixers and deprecated names
  ecs-rust list-checkers --all|--report-only|--opposite
                                 list those rules, one name per line
  ecs-rust list-checkers --ignored-options FILE
                                 list the options in an ECS dump-config JSON
                                 that ecs-rust does not have

\"check\" or \"fix\" as the first argument is the same as no option or --fix.
Without --config or --ecs-config, it reads blink.toml from the current directory.
With --fix, each fixed file is linted with $BLINK_PHP (default: php on PATH)
and left unchanged when it no longer parses.
Runs across all CPU cores by default.
";

/// Runs the command line of ecs-rust.
pub fn main() -> ExitCode {
    ExitCode::from(run(std::env::args().skip(1).collect()))
}

fn run(mut args: Vec<String>) -> u8 {
    let mut fix = false;
    match args.first().map(String::as_str) {
        Some("check") => {
            args.remove(0);
        }
        Some("fix") => {
            args.remove(0);
            fix = true;
        }
        Some("list-checkers") if args.get(1).is_some_and(|arg| arg == "--ignored-options") => {
            return list_ignored_options(args.get(2).map_or("", String::as_str));
        }
        Some("list-checkers") => {
            list_checkers(args.get(1).map(String::as_str));
            return 0;
        }
        _ => {}
    }

    let mut show_diffs = true;
    let mut config_path = None;
    let mut ecs_config_path = None;
    let mut output_format = "console".to_string();
    let mut paths = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--fix" => fix = true,
            "--no-diffs" => show_diffs = false,
            "list-checkers" => {
                list_checkers(None);
                return 0;
            }
            "-h" | "--help" => {
                print!("{USAGE}");
                return 0;
            }
            "--config" => config_path = args.next().or(config_path),
            "--ecs-config" => ecs_config_path = args.next().or(ecs_config_path),
            "--output-format" => output_format = args.next().unwrap_or(output_format),
            _ => {
                if let Some(value) = arg.strip_prefix("--config=") {
                    config_path = Some(value.to_string());
                } else if let Some(value) = arg.strip_prefix("--ecs-config=") {
                    ecs_config_path = Some(value.to_string());
                } else if let Some(value) = arg.strip_prefix("--output-format=") {
                    output_format = value.to_string();
                } else {
                    paths.push(arg);
                }
            }
        }
    }

    if output_format != "console" && output_format != "json" {
        eprintln!("error: unknown output format {output_format:?}, use \"console\" or \"json\"");
        return 2;
    }
    let json = output_format == "json";

    let mut skip = Vec::new();
    let mut config_paths: Vec<PathBuf> = Vec::new();
    let mut extensions = vec![ecs_config::DEFAULT_EXTENSION.to_string()];
    let mut indent = crate::stream::DEFAULT_INDENT;
    // without a config the rules only fix
    let mut reports_errors = true;
    let fixers = if let Some(path) = ecs_config_path {
        match read_ecs_config(&path) {
            Ok(config) => {
                report_unsupported(&config);
                if !config.ignored_options.is_empty() {
                    report_ignored_options(&config);
                    return 2;
                }
                skip = config.skip;
                config_paths = config.paths;
                extensions = config.extensions;
                indent = config.indent;
                config.fixers
            }
            Err(e) => {
                eprintln!("error: {e}");
                return 2;
            }
        }
    } else if let Some(path) = config_path {
        let config = std::fs::read_to_string(&path)
            .map_err(|e| skip::path_error("open", &path, e).to_string())
            .and_then(|json| config::fixers(&json).map_err(|e| format!("config {path}: {e}")));
        match config {
            Ok(fixers) => fixers,
            Err(e) => {
                eprintln!("error: {e}");
                return 2;
            }
        }
    } else if Path::new(toml_config::FILE_NAME).is_file() {
        let path = toml_config::FILE_NAME;
        let config = std::fs::read_to_string(path)
            .map_err(|e| skip::path_error("open", path, e).to_string())
            .and_then(|toml| toml_config::read(&toml).map_err(|e| format!("{path}: {e}")));
        match config {
            Ok(config) => {
                report_unsupported(&config);
                if !config.ignored_options.is_empty() {
                    report_ignored_options(&config);
                    return 2;
                }
                skip = config.skip;
                config_paths = config.paths;
                extensions = config.extensions;
                indent = config.indent;
                config.fixers
            }
            Err(e) => {
                eprintln!("error: {e}");
                return 2;
            }
        }
    } else {
        reports_errors = false;
        config::default_fixers()
    };
    // paths on the command line win over those of the config
    if paths.is_empty() {
        paths = config_paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
    }
    if paths.is_empty() {
        paths.push(".".to_string());
    }
    let php = lint::resolve_php_binary();

    let start = Instant::now();
    let (files, discovered) = match skip::find(&paths, &skip, &extensions) {
        Ok(found) => found,
        Err(e) => {
            eprintln!("error: {e}");
            return 2;
        }
    };
    let files: Vec<PathBuf> = files.into_iter().map(PathBuf::from).collect();
    // JSON output stays parseable: no progress and no footer, as in ECS
    let progress = (!json).then(|| Progress::new(fix, discovered));
    let options = RunOptions {
        write: fix,
        diffs: show_diffs || json,
        indent,
        php: php.as_deref(),
    };
    let results = runner::run(&fixers, &files, &options, &|| {
        if let Some(progress) = &progress {
            progress.advance();
        }
    });
    if let Some(progress) = &progress {
        progress.finish();
    }
    let mut results = match results {
        Ok(results) => results,
        Err(e) => {
            eprintln!("error: {e}");
            return 2;
        }
    };
    if !reports_errors {
        results.iter_mut().for_each(|r| r.errors.clear());
    }
    results.retain(|r| !r.applied_rules.is_empty() || !r.errors.is_empty());
    results.sort_by(|a, b| a.path.as_os_str().cmp(b.path.as_os_str()));

    let stdout = io::stdout();
    let color = stdout.is_terminal();
    let mut out = BufWriter::new(stdout.lock());
    let code = if json {
        report::report_json(&mut out, &results, fix)
    } else {
        let code = report::report(&mut out, color, &results, fix, show_diffs);
        let total = progress.as_ref().map_or(0, Progress::total);
        report::footer(&mut out, color, total, start.elapsed());
        code
    };
    let _ = out.flush();
    code as u8
}

/// Lists the rules as blink does; a kind lists only its rules, one name per line.
/// A closed pipe ends the list without an error, as it ends blink.
fn list_checkers(kind: Option<&str>) {
    let mut out = BufWriter::new(io::stdout().lock());
    let _ = write_checkers(&mut out, kind).and_then(|()| out.flush());
}

fn write_checkers(out: &mut impl Write, kind: Option<&str>) -> io::Result<()> {
    match kind {
        Some("--all") | Some("--report-only") | Some("--opposite") => {
            for f in rules::all() {
                if kind == Some("--all")
                    || (kind == Some("--report-only") && f.is_report_only())
                    || (kind == Some("--opposite") && f.is_opposite())
                {
                    writeln!(out, "{}", f.name())?;
                }
            }
        }
        _ => {
            writeln!(out, "Registered checkers:")?;
            for f in rules::all() {
                writeln!(out, "  - {}", f.name())?;
            }
            writeln!(out, "Deprecated names, run as their successor:")?;
            for name in config::deprecated_names() {
                writeln!(out, "  - {name}")?;
            }
        }
    }
    Ok(())
}

fn read_ecs_config(path: &str) -> Result<ecs_config::EcsConfig, String> {
    let json =
        std::fs::read_to_string(path).map_err(|e| skip::path_error("open", path, e).to_string())?;
    ecs_config::read(&json).map_err(|e| format!("ECS config {path}: {e}"))
}

/// Lets ECS pick the PHP engine before a run.
fn list_ignored_options(path: &str) -> u8 {
    match read_ecs_config(path) {
        Ok(config) => {
            for option in config.ignored_options {
                println!("{option}");
            }
            0
        }
        Err(e) => {
            eprintln!("error: {e}");
            2
        }
    }
}

fn report_unsupported(config: &ecs_config::EcsConfig) {
    if config.unsupported.is_empty() {
        return;
    }
    eprintln!(
        "ecs-rust: {} unsupported ECS rule(s) (no ecs-rust rule), skipped:",
        config.unsupported.len()
    );
    for class in &config.unsupported {
        eprintln!("    - {class}");
    }
}

/// A rule run without one of its options would give another result than in ECS.
fn report_ignored_options(config: &ecs_config::EcsConfig) {
    eprintln!("error: blink does not have these rule options, use the PHP engine for them:");
    for option in &config.ignored_options {
        eprintln!("    - {option}");
    }
}
