use std::path::PathBuf;
use std::process::ExitCode;

use ecs_rust::{config, ecs_config, rules, runner, skip};

const USAGE: &str = "usage: ecs-rust <check|fix> [--config <json file> | --ecs-config <ecs dump-config json>] <path>...\n       ecs-rust list-checkers [--report-only|--opposite]";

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
    let mut skip = Vec::new();
    let mut config_paths = Vec::new();
    let ecs_mode = args.get(1).is_some_and(|a| a == "--ecs-config");
    let (fixers, paths) = match args[1..].split_first() {
        Some((option, rest)) if option == "--ecs-config" && !rest.is_empty() => {
            let config = std::fs::read_to_string(&rest[0])
                .map_err(|e| e.to_string())
                .and_then(|json| ecs_config::read(&json));
            match config {
                Ok(config) => {
                    report_resolution(&config);
                    skip = config.skip;
                    config_paths = config.paths;
                    (config.fixers, &rest[1..])
                }
                Err(e) => {
                    eprintln!("error: {}: {e}", rest[0]);
                    return ExitCode::from(2);
                }
            }
        }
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
    // paths on the command line win over those of the config
    let mut paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    if paths.is_empty() {
        paths = config_paths;
    }
    if paths.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    // an ECS config finds and skips files as blink does
    let found = if ecs_mode {
        let paths: Vec<String> = paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        skip::find(&paths, &skip).map(|(files, _)| files.into_iter().map(PathBuf::from).collect())
    } else {
        runner::find_files(&paths)
    };
    let results = match found.and_then(|files| runner::run(&fixers, &files, write)) {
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

/// Tells which rules of the config do not run as ECS runs them.
fn report_resolution(config: &ecs_config::EcsConfig) {
    if !config.unsupported.is_empty() {
        eprintln!(
            "ecs-rust: {} unsupported ECS rule(s) (no ecs-rust rule), skipped:",
            config.unsupported.len()
        );
        for class in &config.unsupported {
            eprintln!("    - {class}");
        }
    }
    if !config.config_ignored.is_empty() {
        eprintln!(
            "ecs-rust: {} configured ECS rule(s) run with their default options:",
            config.config_ignored.len()
        );
        for class in &config.config_ignored {
            eprintln!("    - {class}");
        }
    }
}
