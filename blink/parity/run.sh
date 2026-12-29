#!/usr/bin/env bash
#
# Blink parity harness: run blink (--blink) and the PHP ECS engine over the same
# real-world corpus with the same prepared sets, then report every file whose
# blink output differs from ECS, grouped by the ECS checker that caused it.
#
# Usage:
#   blink/parity/run.sh <corpus.json> [--workdir DIR] [--keep] [--rust]
#
# --rust runs ecs-rust (built from rust/) in place of the Go blink binary.
#
# A corpus.json describes one codebase:
#   {
#     "name": "rector-src",
#     "repo": "https://github.com/rectorphp/rector-src.git",
#     "ref": "HEAD",                      // optional, default HEAD
#     "paths": ["src", "tests"],          // dirs to check, relative to the clone
#     "skip":  ["*/node_modules/*"],       // optional ECS skip patterns
#     "sets":  ["psr12","perCs","common","standaloneLine","cleanCode"],
#     "max_diff_files": 2                  // gate: non-zero exit when exceeded
#   }
#
# Exit status: 0 when at most max_diff_files files differ, 1 when more do,
# 2 on a setup error. A $GITHUB_STEP_SUMMARY, when set, receives the
# same categorized report as a collapsible markdown table.
set -euo pipefail

fail() { echo "parity: $*" >&2; exit 2; }

START=$(date +%s)
log() { printf '==> [%4ds] %s\n' "$(( $(date +%s) - START ))" "$*" >&2; }

CORPUS=""
WORKDIR=""
KEEP=0
RUST=0
engine=blink
while [ $# -gt 0 ]; do
    case "$1" in
        --workdir) WORKDIR="$2"; shift 2 ;;
        --keep) KEEP=1; shift ;;
        --rust) RUST=1; engine=ecs-rust; shift ;;
        -*) fail "unknown flag $1" ;;
        *) CORPUS="$1"; shift ;;
    esac
done
[ -n "$CORPUS" ] && [ -f "$CORPUS" ] || fail "corpus json not found: $CORPUS"
command -v jq >/dev/null || fail "jq is required"
if [ "$RUST" -eq 1 ]; then
    [ -n "${ECS_RUST_BIN:-}" ] || command -v cargo >/dev/null || fail "cargo is required"
else
    command -v go >/dev/null || fail "go is required"
fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
[ -x "$REPO_ROOT/bin/ecs" ] || fail "bin/ecs not found at $REPO_ROOT"

name=$(jq -r '.name' "$CORPUS")
repo=$(jq -r '.repo' "$CORPUS")
ref=$(jq -r '.ref // "HEAD"' "$CORPUS")
threshold=$(jq -r '.max_diff_files' "$CORPUS")
mapfile -t paths < <(jq -r '.paths[]' "$CORPUS")
[ "${#paths[@]}" -gt 0 ] || fail "corpus $name has no paths"

if [ -z "$WORKDIR" ]; then
    WORKDIR="$(mktemp -d)"
    [ "$KEEP" -eq 1 ] || trap 'rm -rf "$WORKDIR"' EXIT
fi
mkdir -p "$WORKDIR"

# 1. build blink (or ecs-rust) from this checkout
blink_bin="$WORKDIR/blink"
if [ "$RUST" -eq 1 ] && [ -n "${ECS_RUST_BIN:-}" ]; then
    cp "$ECS_RUST_BIN" "$blink_bin" || fail "ecs-rust binary not found: $ECS_RUST_BIN"
elif [ "$RUST" -eq 1 ]; then
    log "building ecs-rust from $REPO_ROOT/rust"
    ( cd "$REPO_ROOT/rust" && cargo build --release --locked -q ) || fail "ecs-rust build failed"
    cp "$REPO_ROOT/rust/target/release/ecs-rust" "$blink_bin"
else
    log "building blink from $REPO_ROOT/blink"
    ( cd "$REPO_ROOT/blink" && go build -o "$blink_bin" . ) || fail "blink build failed"
fi

# ECS makes the binary run "php -l" on each fixed file, most of its time, so
# only the files that differ without it are fixed again with it
no_lint_bin="$WORKDIR/blink-no-lint"
printf '#!/bin/sh\nBLINK_PHP=/bin/true exec "%s" "$@"\n' "$blink_bin" > "$no_lint_bin"
chmod +x "$no_lint_bin"

# 2. the shared ECS config: the corpus paths, skips and prepared sets
ecs_php="$WORKDIR/ecs.php"
{
    echo '<?php'
    echo 'declare(strict_types=1);'
    echo 'use Symplify\EasyCodingStandard\Config\ECSConfig;'
    echo 'return ECSConfig::configure()'
    sets_args=$(jq -r '.sets | map("\(.): true") | join(", ")' "$CORPUS")
    echo "    ->withPreparedSets(${sets_args})"
    skip_args=$(jq -r '(.skip // []) | map("'"'"'\(.)'"'"'") | join(", ")' "$CORPUS")
    [ -n "$skip_args" ] && echo "    ->withSkip([${skip_args}])"
    echo '    ->withParallel();'
} > "$ecs_php"

# 3. fetch the corpus once, then two identical copies
log "cloning $repo ($ref)"
src="$WORKDIR/corpus"
rm -rf "$src"
git clone --depth 1 --branch "$ref" "$repo" "$src" >/dev/null 2>&1 \
    || git clone --depth 1 "$repo" "$src" >/dev/null 2>&1 \
    || fail "clone failed: $repo"
rev=$(git -C "$src" rev-parse --short HEAD 2>/dev/null || echo "?")
ours="$WORKDIR/ours"; ecs="$WORKDIR/ecs"
rm -rf "$ours" "$ecs"; cp -r "$src" "$ours"; cp -r "$src" "$ecs"

abs_paths_ours=(); abs_paths_ecs=()
for p in "${paths[@]}"; do
    [ -d "$ours/$p" ] && abs_paths_ours+=("$ours/$p")
    [ -d "$ecs/$p" ] && abs_paths_ecs+=("$ecs/$p")
done
file_count=$(cd "$src" && find "${paths[@]}" -name '*.php' 2>/dev/null | wc -l)
log "corpus $name @ $rev: $file_count PHP files in ${paths[*]}"

# 4. fix one tree with blink, the other with the PHP engine; the PHP run's json
#    lists the checkers it applied to each file, for attribution
log "fixing with blink (--blink) ..."
ECS_BLINK_BIN="$no_lint_bin" "$REPO_ROOT/bin/ecs" check --fix --no-progress-bar \
    --config "$ecs_php" --blink "${abs_paths_ours[@]}" >/dev/null 2>&1 || true
log "fixing with PHP ECS ..."
ecs_json="$WORKDIR/ecs.json"
"$REPO_ROOT/bin/ecs" check --fix --no-progress-bar --output-format=json --memory-limit=1G \
    --config "$ecs_php" "${abs_paths_ecs[@]}" > "$ecs_json" 2>/dev/null || true
jq -e . "$ecs_json" >/dev/null 2>&1 || echo '{}' > "$ecs_json"

# the lint also finds sources that are no valid PHP, which get fewer rules
mapfile -t relint < <(cd "$ours" && find "${paths[@]}" -name '*.php' 2>/dev/null | sort \
    | while IFS= read -r f; do cmp -s "$ours/$f" "$ecs/$f" || echo "$f"; done)
if [ "${#relint[@]}" -gt 0 ]; then
    log "fixing ${#relint[@]} differing files again, with lint ..."
    for f in "${relint[@]}"; do cp "$src/$f" "$ours/$f"; done
    ECS_BLINK_BIN="$blink_bin" "$REPO_ROOT/bin/ecs" check --fix --no-progress-bar \
        --config "$ecs_php" --blink "${relint[@]/#/$ours/}" >/dev/null 2>&1 || true
fi

# 5. diff the two trees, attribute each differing file to the ECS checkers that
#    touched it
log "diffing blink vs PHP ECS trees ..."
report="$WORKDIR/report.txt"
details="$WORKDIR/details.md"
: > "$report"; : > "$details"
# cap per-file diff lines and shown files so $GITHUB_STEP_SUMMARY stays within limit
DIFF_LINES_CAP=80
SHOW_FILES_CAP=60
total=0; differ=0
declare -A by_checker
while IFS= read -r f; do
    total=$((total + 1))
    diff -q "$ours/$f" "$ecs/$f" >/dev/null 2>&1 && continue
    differ=$((differ + 1))
    # attribute to the ECS checkers that touched the file; keys may be
    # absolute ($ecs/$f) or relative ($f) depending on how ECS emitted the json
    checkers=$(jq -r --arg a "$ecs/$f" --arg r "$f" \
        '(.files[$a] // .files[$r]).diffs[]?.applied_checkers[]?' "$ecs_json" 2>/dev/null \
        | sed -E 's#.*\\##' | sort -u | paste -sd, - || true)
    echo "--- $f${checkers:+  [${checkers}]}" >> "$report"
    for c in $(echo "$checkers" | tr ',' ' '); do by_checker[$c]=$(( ${by_checker[$c]:-0} + 1 )); done

    # per-file blink-vs-ECS diff, so CI shows the exact code that breaks parity;
    # '-' lines are blink output, '+' lines are PHP ECS output
    if [ "$differ" -le "$SHOW_FILES_CAP" ]; then
        {
            echo "<details><summary><code>$f</code>${checkers:+  — [${checkers}]}</summary>"
            echo
            echo '```diff'
            diff -u --label "blink/$f" --label "ecs/$f" "$ours/$f" "$ecs/$f" \
                | head -n "$DIFF_LINES_CAP" || true
            echo '```'
            echo '</details>'
            echo
        } >> "$details"
    fi
done < <(cd "$ours" && find "${paths[@]}" -name '*.php' 2>/dev/null | sort)

pct=$(awk "BEGIN{ if ($total>0) printf \"%.2f\", $differ*100/$total; else print \"0.00\" }")
log "done: $differ of $total files differ (${pct}%, max ${threshold} files)"

emit() {
    echo "## blink vs ECS parity: $name @ $rev"
    echo
    echo "| metric | value |"
    echo "|---|---|"
    echo "| files | $total |"
    echo "| differing | $differ |"
    echo "| diff | ${pct}% (max ${threshold} files) |"
    echo
    echo "### differing files by ECS checker"
    echo
    echo "| count | checker |"
    echo "|---|---|"
    for c in "${!by_checker[@]}"; do echo "${by_checker[$c]} $c"; done | sort -rn \
        | while read -r n c; do echo "| $n | \`$c\` |"; done
    if [ "$differ" -gt 0 ]; then
        echo
        echo "### differing files (blink vs PHP ECS)"
        echo
        cat "$details"
        if [ "$differ" -gt "$SHOW_FILES_CAP" ]; then
            echo "_… $((differ - SHOW_FILES_CAP)) more differing files omitted_"
        fi
    fi
}
emit
[ -n "${GITHUB_STEP_SUMMARY:-}" ] && emit >> "$GITHUB_STEP_SUMMARY"
echo
echo "report: $report"
echo "identical=$((total - differ)) differing=$differ of $total (${pct}% diff, max ${threshold} files)"

[ "$differ" -gt "$threshold" ] && {
    echo "::error::$engine differs from ECS on $differ of $total $name files, over ${threshold}"
    exit 1
}
exit 0
