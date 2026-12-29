# Benchmark

Wall-clock comparison of the two ECS engines - the PHP engine and the Go engine
(`--blink`) - against the native tools they wrap: php-cs-fixer and
PHP_CodeSniffer (`phpcbf`).

```bash
bench/run.sh                                   # symfony src (default)
bench/run.sh blink/parity/corpora/laravel.json src
```

The corpus files live in `blink/parity/corpora/`. Each engine runs in `--fix`
mode over a fresh copy of the same files. ECS, `--blink` and `phpcbf` run across
all cores; php-cs-fixer runs at its defaults. Numbers are wall-clock seconds
and vary with hardware and rule set.

Each run also writes `bench/results/<date>/<corpus>.json` with the corpus revision,
file count, ECS revision, date, core count and per-engine seconds.

Requires `go`, `jq` and `composer` on `PATH`. The native tools are installed
into a temporary directory, since ECS scopes its own vendored php-cs-fixer and
it cannot run standalone from the repo `vendor/`.

A reported time is only meaningful for a run that completed, so the benchmark
aborts (rather than recording a partial time) if any engine crashes - a signal,
exit 255, or a PHP/Symfony fatal-exception signature in its output.

> Laravel's `tests` dir triggers a pathological php-cs-fixer fix loop, so the
> laravel run is limited to `src`. php-cs-fixer also aborts on
> `symfony/symfony` `src` on any `@php-cs-fixer-ignore` annotation for a rule its
> ruleset does not enable, so those comment lines are stripped from the clone -
> the same for every engine.

## PHP engine vs ecs-go vs ecs-rust

```bash
bench/engines.sh                                      # symfony src, 3 runs
bench/engines.sh blink/parity/corpora/laravel.json 5
```

Fixes a fresh copy of the corpus with each engine, ecs-go and ecs-rust without
their `php -l` on fixed files, and prints median wall time and peak memory of the whole process tree. The results
are in [`docs/ports.md`](../docs/ports.md). Needs `go`, `cargo`, `jq`, `python3`
and Linux.

## Before/after for blink performance work

```bash
bench/blink-before-after.sh                          # origin/main vs this checkout
bench/blink-before-after.sh origin/main ../corpus common 7
bench/blink-before-after.sh origin/main ../corpus 'PhpCsFixer\Fixer\Import\GlobalNamespaceImportFixer' 9
```

Builds blink at the base ref and from this checkout, runs both in check mode
over the same corpus (default: this repo's `vendor/`) and set, and prints
median wall and CPU seconds. The set argument also takes comma-separated rule
classes, for rules no set includes. Runs alternate between the two builds, and
the script fails if their reports differ.

## Before/after for ecs-rust performance work

```bash
bench/rust-before-after.sh                                  # origin/main vs this checkout, default rules
bench/rust-before-after.sh origin/main ../corpus rules.json 9
```

Builds ecs-rust at the base ref and from this checkout, runs both in check
mode over the same corpus (default: this repo's `vendor/`), with their default
rules or an ecs-rust config, and prints median wall and CPU seconds. Runs
alternate between the two builds, and the script fails if their outputs differ.

## ecs-rust vs blink

```bash
bench/rust-vs-blink.sh                  # laravel, 30 runs
bench/rust-vs-blink.sh ../corpus 50     # any directory
```

Runs both tools in check mode with the rules ecs-rust implements and prints
median wall time, CPU time and peak memory, on all cores, plus
build time from an empty cache and the stripped binary size. Both tools must
fix the corpus to the same bytes first, or the script fails. The timed runs
check that fixed copy, because blink builds a diff for each file it would change
and ecs-rust cannot do that yet.

Build time and binary size do not compare the languages: blink holds every
rule, ecs-rust only the ported ones. The script prints both rule counts.

Requires `go`, `cargo`, `jq`, `python3` and `taskset` (Linux).
