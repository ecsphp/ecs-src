# Benchmark

Wall-clock comparison of the two ECS engines - the PHP engine and ecs-rust
(`--blink`) - against the native tools they wrap: php-cs-fixer and
PHP_CodeSniffer (`phpcbf`).

```bash
bench/run.sh                                   # rector-src (default)
bench/run.sh rust/parity/corpora/rector-src.json src
```

The corpus files live in `rust/parity/corpora/`. Each engine runs in `--fix`
mode over a fresh copy of the same files. ECS, `--blink` and `phpcbf` run across
all cores; php-cs-fixer runs at its defaults. Numbers are wall-clock seconds
and vary with hardware and rule set.

Each run also writes `bench/results/<date>/<corpus>.json` with the corpus revision,
file count, ECS revision, date, core count and per-engine seconds.

Requires `cargo`, `jq` and `composer` on `PATH`. The native tools are installed
into a temporary directory, since ECS scopes its own vendored php-cs-fixer and
it cannot run standalone from the repo `vendor/`.

A reported time is only meaningful for a run that completed, so the benchmark
aborts (rather than recording a partial time) if any engine crashes - a signal,
exit 255, or a PHP/Symfony fatal-exception signature in its output.

> php-cs-fixer aborts on any
> `@php-cs-fixer-ignore` annotation for a rule its ruleset does not enable, so
> those comment lines are stripped from the clone - the same for every engine.

## PHP engine vs ecs-rust

```bash
bench/engines.sh                                      # rector-src, 3 runs
bench/engines.sh rust/parity/corpora/rector-src.json 5
```

Fixes a fresh copy of the corpus with each engine, ecs-rust without its
`php -l` on fixed files, and prints median wall time and peak memory of the whole process tree. The results
are in [`docs/ports.md`](../docs/ports.md). Needs `cargo`, `jq`, `python3`
and Linux.

## Before/after for ecs-rust performance work

```bash
bench/rust-before-after.sh                                  # origin/main vs this checkout, default rules
bench/rust-before-after.sh origin/main ../corpus rules.json 9
```

Builds ecs-rust at the base ref and from this checkout, runs both in check
mode over the same corpus (default: this repo's `vendor/`), with their default
rules or an ecs-rust config, and prints median wall and CPU seconds. Runs
alternate between the two builds, and the script fails if their outputs differ.
