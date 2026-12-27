# Blink parity harness

Measures how far blink's `--blink` output diverges from the PHP ECS engine on
real-world codebases. The goal is **0% divergence on every corpus**, so blink can
become the default engine without changing any formatting.

## Run one corpus

```bash
blink/parity/run.sh blink/parity/corpora/laravel.json
```

It builds blink from the current checkout, clones the corpus, fixes two copies
(one with `--blink`, one with the PHP engine), diffs them, and prints every
differing file grouped by the ECS checker that caused it. Exit status is non-zero
when more files differ than the corpus's `max_diff_files`.

Flags: `--workdir DIR` reuses a directory, `--keep` leaves it in place for
inspection (the diffed trees are `ours/` vs `ecs/`, the report is `report.txt`).
`--rust` runs ecs-rust (built from `rust/`) in place of blink; CI holds it to the
same `max_diff_files` (`.github/workflows/ecs_rust_parity.yaml`).

## Corpora

Each `corpora/*.json` describes one codebase: `repo`, optional `ref`, the `paths`
to check, ECS `skip` patterns, the prepared `sets`, and the ratchet
`max_diff_files`. Lower a threshold whenever parity improves; never raise it.

CI runs ecs-rust over the corpora on relevant pull requests
(`.github/workflows/ecs_rust_parity.yaml`), and blink over laravel and symfony
daily (`.github/workflows/blink_parity_daily.yaml`).

## Closing the gap

Pick the checker with the highest count in the report, reproduce one of its files
locally with `--keep`, fix the matching blink rule, and re-run. Verify the change
against **every** corpus before lowering a threshold — a fix that helps one
codebase can regress another.

## Report-only errors

```bash
blink/parity/errors.sh blink/parity/corpora/rector-src.json
```

Runs every rule blink can report but not fix (`go run ./cmd/list-reporters`) in
check mode, with `--blink` and with the PHP engine, and fails when the reported
errors (file, line, checker, message) or the exit codes differ. Run it locally, CI
does not.

## Slevomat sniffs

```bash
blink/parity/slevomat.sh blink/parity/corpora/rector-src.json '\\Classes\\'
```

Runs each fixable slevomat sniff (`blink/slevomat-fixable-sniffs.txt`, optionally
filtered by a regex) alone over the corpus, with `--blink` and with the PHP
engine, and fails when any file differs. slevomat is no ECS dependency, so the
script fetches the pinned `SLEVOMAT_REF` checkout and autoloads it. A file that
differs is rechecked with a fresh single-file ECS run, as PHP_CodeSniffer keeps
fixer state between files; a recheck that ECS turns into invalid PHP is skipped,
since blink's lint guard keeps the original. CI runs it per sniff category in
`.github/workflows/blink_slevomat_parity.yaml`.
