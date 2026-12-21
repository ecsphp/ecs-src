use std::path::PathBuf;
use std::process::ExitCode;

use ecs_rust::{config, rules, runner};

const USAGE: &str = "usage: ecs-rust <check|fix> [--config <json file>] <path>...\n       ecs-rust list-checkers [--report-only|--opposite]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let write = match cmd.as_str() {
        "list-checkers" => {
            let kind = args.get(1).map(String::as_str);
            for f in rules::all() {
                let listed = match kind {
                    Some("--report-only") => f.is_report_only(),
                    Some("--opposite") => f.is_opposite(),
                    _ => true,
                };
                if listed {
                    println!("{}", f.name());
                }
            }
            return ExitCode::SUCCESS;
        }
        "check" => false,
        "fix" => true,
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let (fixers, paths) = match args[1..].split_first() {
        Some((option, rest)) if option == "--config" && !rest.is_empty() => {
            let config = std::fs::read_to_string(&rest[0])
                .map_err(|e| e.to_string())
                .and_then(|json| config::fixers(&json));
            match config {
                Ok(fixers) => (fixers, &rest[1..]),
                Err(e) => {
                    eprintln!("error: {}: {e}", rest[0]);
                    return ExitCode::from(2);
                }
            }
        }
        _ => (config::default_fixers(), &args[1..]),
    };
    let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    if paths.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let results =
        match runner::find_files(&paths).and_then(|files| runner::run(&fixers, &files, write)) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(2);
            }
        };
    let changed: Vec<_> = results
        .iter()
        .filter(|r| !r.applied_rules.is_empty())
        .collect();
    for r in &changed {
        println!("{}", r.path.display());
        for rule in &r.applied_rules {
            println!("  - {rule}");
        }
    }
    let mut errors = 0;
    for r in &results {
        errors += r.errors.len();
        for e in &r.errors {
            println!(
                "{}:{}: {} ({})",
                r.path.display(),
                e.line,
                e.message,
                e.checker
            );
        }
    }
    if changed.is_empty() {
        println!("No files to fix");
    } else {
        let verb = if write { "fixed" } else { "need fixing" };
        println!("{} of {} files {verb}", changed.len(), results.len());
    }
    if errors > 0 {
        println!("{errors} errors to fix by hand");
    }
    if errors == 0 && (write || changed.is_empty()) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
