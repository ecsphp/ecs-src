#!/usr/bin/env bash
#
# Before/after benchmark for the PHP engine: fixes the same file with one rule,
# with ECS from a base ref and from this checkout, and prints the median wall
# seconds. Both must write the same output.
#
# Usage:
#   bench/php-before-after.sh [base-ref] [rule-class] [file] [runs]
#
# Defaults: origin/main, ArrayOpenerAndCloserNewlineFixer, a generated file with
# 400 inline arrays, 3 runs.
set -euo pipefail

fail() { echo "bench: $*" >&2; exit 2; }

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BASE_REF="${1:-origin/main}"
RULE="${2:-Symplify\\CodingStandard\\Fixer\\ArrayNotation\\ArrayOpenerAndCloserNewlineFixer}"
FILE="${3:-}"
RUNS="${4:-3}"

[ -d "$REPO_ROOT/vendor" ] || fail "run composer install first"
[ -z "$FILE" ] || [ -f "$FILE" ] || fail "file not found: $FILE"

WORKDIR="$(mktemp -d)"
trap 'rm -rf "$WORKDIR"' EXIT

# own vendor, as the autoloader of a shared one loads the classes of this checkout
mkdir "$WORKDIR/base"
git -C "$REPO_ROOT" archive "$BASE_REF" | tar -x -C "$WORKDIR/base"
composer install --quiet --no-interaction --working-dir "$WORKDIR/base"

if [ -n "$FILE" ]; then
    cp "$FILE" "$WORKDIR/source.php"
else
    php -r 'echo "<?php\n\n"; for ($i = 0; $i < 400; $i++) { echo "\$v = new Validator(\$t, [\"foo\" => \"bar\", \"baz\" => [\"a\" => 1]], [\"foo\" => \"Required\"]);\n"; }' > "$WORKDIR/source.php"
fi
printf '<?php\n\nreturn Symplify\\EasyCodingStandard\\Config\\ECSConfig::configure()\n    ->withRules([\\%s::class]);\n' "$RULE" > "$WORKDIR/ecs.php"

for ((run = 1; run <= RUNS; run++)); do
    for side in before after; do
        root="$REPO_ROOT"
        [ "$side" = after ] || root="$WORKDIR/base"
        mkdir -p "$WORKDIR/$side"
        cp "$WORKDIR/source.php" "$WORKDIR/$side/source.php"
        start=$(date +%s.%N)
        php "$root/bin/ecs" check "$WORKDIR/$side" --fix --no-blink --clear-cache --no-diffs --no-progress-bar \
            --config "$WORKDIR/ecs.php" > "$WORKDIR/$side.log" 2>&1 || { cat "$WORKDIR/$side.log" >&2; fail "$side failed"; }
        awk -v start="$start" -v end="$(date +%s.%N)" 'BEGIN { printf "%.2f\n", end - start }' >> "$WORKDIR/$side.times"
    done
done

diff -q "$WORKDIR/before/source.php" "$WORKDIR/after/source.php" >/dev/null || fail "the outputs differ"
diff -q "$WORKDIR/source.php" "$WORKDIR/after/source.php" >/dev/null && fail "the rule changed nothing"

echo "| | median wall |"
echo "|---|---:|"
for side in before after; do
    echo "| $side | $(sort -n "$WORKDIR/$side.times" | awk '{ t[NR] = $1 } END { print t[int((NR + 1) / 2)] }') s |"
done
