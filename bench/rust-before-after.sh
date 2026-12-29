#!/usr/bin/env bash
#
# Before/after benchmark for ecs-rust performance work: builds ecs-rust from a
# base ref and from this checkout, runs both in check mode over the same corpus,
# and prints median wall and CPU (user+sys) seconds. Runs alternate between the
# two builds so machine load drifts hit both equally. The outputs of both
# builds must be identical - a speedup that changes output is a bug.
#
# Usage:
#   bench/rust-before-after.sh [base-ref] [corpus-dir] [config-json] [runs]
#
# config-json is an ecs-rust config ({"rules": [...]}); without it both run
# their default rules. Defaults: base-ref origin/main, corpus-dir vendor/ of
# this repo, 5 runs. CPU seconds are the steadier number on a busy machine.
set -euo pipefail

fail() { echo "bench: $*" >&2; exit 2; }

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BASE_REF="${1:-origin/main}"
CORPUS="$(realpath "${2:-$REPO_ROOT/vendor}")"
CONFIG="${3:-}"
RUNS="${4:-5}"

command -v cargo >/dev/null || fail "cargo is required"
[ -d "$CORPUS" ] || fail "corpus dir not found: $CORPUS"
[ -z "$CONFIG" ] || CONFIG="$(realpath "$CONFIG")"
git -C "$REPO_ROOT" rev-parse --verify --quiet "$BASE_REF^{commit}" >/dev/null || fail "unknown base ref: $BASE_REF"

WORKDIR="$(mktemp -d)"
trap 'git -C "$REPO_ROOT" worktree remove --force "$WORKDIR/base" 2>/dev/null; rm -rf "$WORKDIR"' EXIT

echo "==> building ecs-rust at $BASE_REF (before) and this checkout (after)" >&2
# a worktree, not git archive: rust/ is export-ignore, so an archive leaves it out
git -C "$REPO_ROOT" worktree add --quiet --detach "$WORKDIR/base" "$BASE_REF"
# optimized as the shipped binaries, set here as older base refs have no dist profile
export CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_PANIC=abort CARGO_PROFILE_RELEASE_INCREMENTAL=false
build() {
    ( cd "$1" && cargo build --quiet --release --target-dir "$WORKDIR/target-$2" ) || fail "$2 build failed"
    cp "$WORKDIR/target-$2/release/ecs-rust" "$WORKDIR/$2"
}
build "$WORKDIR/base/rust" before
build "$REPO_ROOT/rust" after

args=(check)
[ -z "$CONFIG" ] || args+=(--config "$CONFIG")
args+=("$CORPUS")

# run <name> <iteration>: one check run, appending "wall cpu" to <name>.times
run() {
    local start end
    start=$(date +%s.%N)
    /usr/bin/time -f "%U %S" -o "$WORKDIR/$1.rusage" \
        "$WORKDIR/$1" "${args[@]}" > "$WORKDIR/$1.out.$2" 2>&1 || true
    end=$(date +%s.%N)
    read -r user sys < <(tail -n 1 "$WORKDIR/$1.rusage")
    echo "$(echo "$end - $start" | bc) $(echo "$user + $sys" | bc)" >> "$WORKDIR/$1.times"
}

echo "==> $RUNS runs each, corpus $CORPUS${CONFIG:+, config $CONFIG}" >&2
for i in $(seq "$RUNS"); do
    run before "$i"
    run after "$i"
done

# the footer holds the time and memory of the run
for out in before after; do
    grep -av '^ // [0-9]* files' "$WORKDIR/$out.out.1" > "$WORKDIR/$out.report" || true
done
if ! cmp -s "$WORKDIR/before.report" "$WORKDIR/after.report"; then
    diff "$WORKDIR/before.report" "$WORKDIR/after.report" | head -40 >&2
    fail "outputs differ between before and after"
fi

median() { sort -n | awk '{ a[NR] = $1 } END { print (NR % 2) ? a[(NR + 1) / 2] : (a[NR / 2] + a[NR / 2 + 1]) / 2 }'; }

before_wall=$(cut -d' ' -f1 "$WORKDIR/before.times" | median)
before_cpu=$(cut -d' ' -f2 "$WORKDIR/before.times" | median)
after_wall=$(cut -d' ' -f1 "$WORKDIR/after.times" | median)
after_cpu=$(cut -d' ' -f2 "$WORKDIR/after.times" | median)

echo
printf '%-8s %10s %10s\n' "" "wall (s)" "cpu (s)"
printf '%-8s %10.2f %10.2f\n' before "$before_wall" "$before_cpu"
printf '%-8s %10.2f %10.2f\n' after "$after_wall" "$after_cpu"
printf '%-8s %9.1f%% %9.1f%%\n' change \
    "$(echo "($after_wall - $before_wall) * 100 / $before_wall" | bc -l)" \
    "$(echo "($after_cpu - $before_cpu) * 100 / $before_cpu" | bc -l)"
echo "outputs identical ($(wc -l < "$WORKDIR/after.out.1") lines)"
