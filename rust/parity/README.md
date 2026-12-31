# Parity harness

Measures how far the `--blink` output of ecs-rust diverges from the PHP ECS engine on
real-world codebases. The goal is **0% divergence on every corpus**.

## Run one corpus

```bash
rust/parity/run.sh rust/parity/corpora/rector-src.json
```

It builds ecs-rust from the current checkout, clones the corpus, fixes two copies
(one with `--blink`, one with the PHP engine), diffs them, and prints every
differing file grouped by the ECS checker that caused it. Exit status is non-zero
when more files differ than the corpus's `max_diff_files`.

Flags: `--workdir DIR` reuses a directory, `--keep` leaves it in place for
inspection (the diffed trees are `ours/` vs `ecs/`, the report is `report.txt`).
`ECS_RUST_BIN` names a binary to use instead of a build.

## Corpora

Each `corpora/*.json` describes one codebase: `repo`, optional `ref`, the `paths`
to check, ECS `skip` patterns, the prepared `sets`, and the ratchet
`max_diff_files`. Lower a threshold whenever parity improves; never raise it.

CI runs rector-src on relevant pull requests and daily
(`.github/workflows/rust.yaml`).

## Closing the gap

Pick the checker with the highest count in the report, reproduce one of its files
locally with `--keep`, fix the matching rule, and re-run. Verify the change
against **every** corpus before lowering a threshold — a fix that helps one
codebase can regress another.

## Fix or report, never both

A sniff in ecs-rust either fixes or reports. If it can fix something, it only fixes,
and says nothing about what it cannot fix, e.g. where a comment is in the way.

The PHP engine does report such errors. They are excluded from parity on purpose:
do not port them, and do not count them as a difference. Errors are compared only
for sniffs that fix nothing, see below.

## Report-only errors

```bash
rust/parity/errors.sh rust/parity/corpora/rector-src.json
```

Runs every rule ecs-rust can report but not fix (`ecs-rust list-checkers --report-only`) in
check mode, with `--blink` and with the PHP engine, and fails when the reported
errors (file, line, checker, message) or the exit codes differ. Run it locally, CI
does not.

## Slevomat sniffs

```bash
rust/parity/slevomat.sh rust/parity/corpora/rector-src.json '\\Classes\\'
```

Runs each fixable slevomat sniff (`rust/slevomat-fixable-sniffs.txt`, optionally
filtered by a regex) alone over the corpus, with `--blink` and with the PHP
engine, and fails when any file differs. slevomat is no ECS dependency, so the
script fetches the pinned `SLEVOMAT_REF` checkout and autoloads it. A file that
differs is rechecked with a fresh single-file ECS run, as PHP_CodeSniffer keeps
fixer state between files; a recheck that ECS turns into invalid PHP is skipped,
since the lint guard keeps the original. CI runs it per sniff category in
`.github/workflows/blink_slevomat_parity.yaml`.
