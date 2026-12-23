#!/usr/bin/env bash
# Rule parity of blink (Go) and ecs-rust against the PHP rules, per source.
# Renders the table into the repository README between the parity-counts
# markers and writes it to the CI job summary.
#
#   rust/bin/rule-parity.sh          update README in place
#   rust/bin/rule-parity.sh --check  fail (exit 1) if README is out of date
#
# Both modes fail (exit 1) while any rule is missing in blink or ecs-rust.
#
# Sources:
#   rules    - blink/ecs-all-fixers.txt + blink/slevomat-fixable-sniffs.txt
#              (kept fresh by blink/bin/rule-counts.sh --check)
#   blink    - `blink list-checkers`
#   ecs-rust - `ecs-rust list-checkers`
set -euo pipefail
export LC_ALL=C

root="$(cd "$(dirname "$0")/../.." && pwd)"
readme="$root/README.md"
start="<!-- parity-counts:start -->"
end="<!-- parity-counts:end -->"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

(cd "$root/blink" && go build -o "$work/blink" .)
(cd "$root/rust" && cargo build --quiet --target-dir "$work/target")

sort -u "$root/blink/ecs-all-fixers.txt" "$root/blink/slevomat-fixable-sniffs.txt" > "$work/rules.txt"
# a deprecated name blink runs counts as ported
"$work/blink" list-checkers | sed -n 's/^[[:space:]]*-[[:space:]]*//p' | sort -u > "$work/go.txt"
"$work/target/debug/ecs-rust" list-checkers --all | sort -u > "$work/rust.txt"

count() {
    grep -c "^$1" "${2:--}" || true
}

row() {
    local label="$1" prefix="$2" total go rust
    total=$(count "$prefix" "$work/rules.txt")
    go=$(comm -12 "$work/rules.txt" "$work/go.txt" | count "$prefix")
    rust=$(comm -12 "$work/rules.txt" "$work/rust.txt" | count "$prefix")
    echo "| $label | $total | $go | $(( go * 100 / total ))% | $rust | $(( rust * 100 / total ))% |"
}

table=$(cat <<EOF
| source | rules | in blink | coverage | in ecs-rust | coverage |
|---|---:|---:|---:|---:|---:|
$(row "PHP-CS-Fixer" 'PhpCsFixer\\')
$(row "Symplify" 'Symplify\\')
$(row "PHP_CodeSniffer" 'PHP_CodeSniffer\\')
$(row "slevomat" 'SlevomatCodingStandard\\')
$(row "**total**" '' | sed -E 's/\| ([0-9]+%?) /| **\1** /g')
EOF
)

new=$(awk -v start="$start" -v end="$end" -v block="$start
$table
$end" '
  $0 ~ start {print block; skip=1; next}
  $0 ~ end {skip=0; next}
  !skip {print}
' "$readme")

missing_go=$(comm -23 "$work/rules.txt" "$work/go.txt")
missing_rust=$(comm -23 "$work/rules.txt" "$work/rust.txt")

report() {
    echo "### Rule parity"
    echo "$table"
    for tool in blink ecs-rust; do
        local missing="$missing_go"
        [ "$tool" = ecs-rust ] && missing="$missing_rust"
        echo ""
        echo "### Missing in $tool ($(printf '%s' "$missing" | grep -c . || true))"
        if [ -n "$missing" ]; then
            printf '%s\n' "$missing" | sed 's/^/- `/; s/$/`/'
        else
            echo "None - full parity."
        fi
    done
}

report
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    report >> "$GITHUB_STEP_SUMMARY"
fi

if [ "${1:-}" = "--check" ]; then
    if ! diff <(printf '%s\n' "$new") "$readme" >/dev/null; then
        echo "README parity table is stale. Run: rust/bin/rule-parity.sh" >&2
        diff "$readme" <(printf '%s\n' "$new") || true
        exit 1
    fi
else
    printf '%s\n' "$new" > "$readme"
fi

if [ -n "$missing_go" ] || [ -n "$missing_rust" ]; then
    echo "Rules missing in blink or ecs-rust, see above." >&2
    exit 1
fi
