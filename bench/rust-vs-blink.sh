#!/usr/bin/env bash
#
# ecs-rust vs blink, both in check mode over the same corpus with the same
# rules: every rule ecs-rust implements. Prints median wall time, CPU time
# (user+sys) and peak memory, on all cores. Runs alternate between the two
# tools, after one unmeasured warm-up run each.
#
# Also prints build time from an empty build cache (median of 3) and the size
# of the stripped release binary. These two describe the tools as they are, not
# the languages: blink holds every rule, ecs-rust only the ported ones, so the
# rule and source line counts are printed next to them.
#
# Both tools first fix a copy of the corpus; the script fails if the results
# differ, apart from code that blink breaks (rust/bin/neutralize.sh). The timed
# runs then check that copy, fixed until nothing changes, as a CI run on a clean
# project does, without the files that blink would still change: for each
# file it would change, blink also builds a diff, which ecs-rust cannot do yet,
# and on an unfixed corpus those diffs dominate the time and memory of blink.
# Times include process start.
#
# Usage:
#   bench/rust-vs-blink.sh [corpus.json | dir] [runs]
#
# Defaults: blink/parity/corpora/laravel.json (cloned), 30 runs.
set -euo pipefail

fail() { echo "bench: $*" >&2; exit 2; }

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CORPUS="${1:-$REPO_ROOT/blink/parity/corpora/laravel.json}"
RUNS="${2:-30}"

for tool in go cargo jq python3; do
    command -v "$tool" >/dev/null || fail "$tool is required"
done

WORKDIR="$(mktemp -d)"
trap 'rm -rf "$WORKDIR"' EXIT

# the flags of the blink release build; ecs-rust is stripped to match
blink_build() {
    ( cd "$REPO_ROOT/blink" && CGO_ENABLED=0 GOCACHE="$1" go build -trimpath -ldflags="-s -w" -o "$WORKDIR/blink" . ) \
        || fail "blink build failed"
}
rust_build() {
    ( cd "$REPO_ROOT/rust" && CARGO_PROFILE_RELEASE_STRIP=true CARGO_TARGET_DIR="$1" cargo build --release --quiet ) \
        || fail "ecs-rust build failed"
    cp "$1/release/ecs-rust" "$WORKDIR/ecs-rust"
}
median() { sort -n | awk '{ a[NR] = $1 } END { print (NR % 2) ? a[(NR + 1) / 2] : (a[NR / 2] + a[NR / 2 + 1]) / 2 }'; }
# seconds <command...>: wall seconds the command took
seconds() {
    local start
    start=$(date +%s.%N)
    "$@" >&2
    echo "$(date +%s.%N) $start" | awk '{ printf "%.2f\n", $1 - $2 }'
}

echo "==> building blink and ecs-rust 3 times each, from empty caches" >&2
for i in 1 2 3; do
    seconds blink_build "$WORKDIR/go-cold-$i" >> "$WORKDIR/blink.build"
    # Rust ships its standard library compiled, Go compiles it on first use
    mkdir "$WORKDIR/go-std-$i"
    ( cd "$REPO_ROOT/blink" && CGO_ENABLED=0 GOCACHE="$WORKDIR/go-std-$i" go build -trimpath std )
    seconds blink_build "$WORKDIR/go-std-$i" >> "$WORKDIR/blink-std.build"
    seconds rust_build "$WORKDIR/cargo-$i" >> "$WORKDIR/rust.build"
    rm -rf "$WORKDIR/go-cold-$i" "$WORKDIR/go-std-$i" "$WORKDIR/cargo-$i"
done

if [ -d "$CORPUS" ]; then
    src="$(realpath "$CORPUS")"
    label="$src"
    paths=("$src")
elif [ -f "$CORPUS" ]; then
    src="$WORKDIR/corpus"
    repo=$(jq -r '.repo' "$CORPUS")
    echo "==> cloning $repo" >&2
    git clone --quiet --depth 1 "$repo" "$src" || fail "clone failed: $repo"
    label="$(jq -r '.name' "$CORPUS") $(git -C "$src" rev-parse --short HEAD)"
    mapfile -t paths < <(jq -r --arg src "$src" '.paths[] | "\($src)/\(.)"' "$CORPUS")
else
    fail "corpus not found: $CORPUS"
fi

"$WORKDIR/ecs-rust" list-checkers --all | jq -R . | jq -s '{rules: .}' > "$WORKDIR/rules.json"

files_to_fix() {
    "$WORKDIR/ecs-rust" --config "$WORKDIR/rules.json" --output-format json "$@" \
        | jq -r '"\(.totals.diffs) files need fixing, \(.totals.errors) errors to fix by hand"' || true
}

# ClassKeywordRemove: blink resolves names that other rules write to the wrong class
jq '.rules -= ["PhpCsFixer\\Fixer\\LanguageConstruct\\ClassKeywordRemoveFixer"]' "$WORKDIR/rules.json" > "$WORKDIR/same.json"
echo "==> checking that both tools fix the corpus the same way" >&2
for tool in blink ecs-rust; do
    for i in "${!paths[@]}"; do
        mkdir -p "$WORKDIR/fix-$tool/$i"
        cp -r "${paths[$i]}/." "$WORKDIR/fix-$tool/$i/"
    done
    "$REPO_ROOT/rust/bin/neutralize.sh" "$WORKDIR/fix-$tool"
done
# both lint each fixed file with $BLINK_PHP; /bin/true skips that
export BLINK_PHP=/bin/true
"$WORKDIR/blink" --config "$WORKDIR/same.json" --fix --no-diffs "$WORKDIR"/fix-blink/* >/dev/null || true
"$WORKDIR/ecs-rust" fix --config "$WORKDIR/same.json" "$WORKDIR"/fix-ecs-rust/* >/dev/null || true
diff -rq "$WORKDIR/fix-blink" "$WORKDIR/fix-ecs-rust" >&2 || fail "blink and ecs-rust fix the corpus differently"

summary=$(files_to_fix "${paths[@]}")
fixed=("$WORKDIR"/fix-ecs-rust/*)
# some rules make work for rules that ran before them
for _ in 1 2 3 4 5; do
    if "$WORKDIR/ecs-rust" check --config "$WORKDIR/rules.json" "${fixed[@]}" >/dev/null; then break; fi
    "$WORKDIR/ecs-rust" fix --config "$WORKDIR/rules.json" "${fixed[@]}" >/dev/null
done
# a file that only blink would still change costs it a diff, so leave those out
cp -r "$WORKDIR/fix-ecs-rust" "$WORKDIR/again"
BLINK_PHP=/bin/true "$WORKDIR/blink" --config "$WORKDIR/rules.json" --fix --no-diffs "$WORKDIR"/again/* >/dev/null || true
skipped=0
while IFS= read -r -d '' file; do
    if ! cmp -s "$file" "$WORKDIR/again/${file#"$WORKDIR/fix-ecs-rust/"}"; then
        rm "$file"
        skipped=$((skipped + 1))
    fi
done < <(find "$WORKDIR/fix-ecs-rust" -name '*.php' -print0)
left=$(files_to_fix "${fixed[@]}")
echo "==> $RUNS runs each" >&2
echo
echo "corpus: $label ($summary; timed on the fixed copy: $left, $skipped files left out)"
echo "rules run: $("$WORKDIR/ecs-rust" list-checkers --all | wc -l)"

megabytes() { stat -c %s "$1" | awk '{ printf "%.2f", $1 / 1048576 }'; }
# the deprecated names listed after the rules do not count
blink_rules=$("$WORKDIR/blink" list-checkers | awk '/^Deprecated/ { stop = 1 } /^  - / && !stop { n++ } END { print n }')
blink_lines=$(find "$REPO_ROOT/blink" -name '*.go' ! -name '*_test.go' -print0 | xargs -0 cat | wc -l)
rust_lines=$(find "$REPO_ROOT/rust/src" -name '*.rs' -print0 | xargs -0 cat | wc -l)
echo
printf '%-10s %9s %13s %10s %12s %13s\n' tool "build s" "std cached s" "binary MB" "rules built" "source lines"
printf '%-10s %9.2f %13.2f %10s %12s %13s\n' blink "$(median < "$WORKDIR/blink.build")" \
    "$(median < "$WORKDIR/blink-std.build")" "$(megabytes "$WORKDIR/blink")" \
    "$blink_rules" "$blink_lines"
printf '%-10s %9.2f %13s %10s %12s %13s\n' ecs-rust "$(median < "$WORKDIR/rust.build")" \
    "same" "$(megabytes "$WORKDIR/ecs-rust")" "$("$WORKDIR/ecs-rust" list-checkers --all | wc -l)" "$rust_lines"

python3 - "$WORKDIR" "$RUNS" "${fixed[@]}" <<'PY'
import os, statistics, subprocess, sys, time

workdir, runs, paths = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
commands = {
    "blink": [f"{workdir}/blink", "--config", f"{workdir}/rules.json", "--no-diffs", *paths],
    "ecs-rust": [f"{workdir}/ecs-rust", "check", "--config", f"{workdir}/rules.json", *paths],
}


def measure(command):
    start = time.perf_counter()
    process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    error = process.stderr.read()
    _, status, usage = os.wait4(process.pid, 0)
    wall = time.perf_counter() - start
    process.returncode = os.waitstatus_to_exitcode(status)
    # 1 means "files need fixing" in both tools
    if process.returncode not in (0, 1):
        sys.exit(f"bench: {command[0]} exited {process.returncode}: {error.decode()}")
    return wall * 1000, (usage.ru_utime + usage.ru_stime) * 1000, usage.ru_maxrss / 1024


title = f"{len(os.sched_getaffinity(0))} cores"
samples = {name: [] for name in commands}
for i in range(runs + 1):
    order = list(commands) if i % 2 else list(reversed(commands))
    for name in order:
        sample = measure(commands[name])
        if i:
            samples[name].append(sample)
medians = {name: [statistics.median(column) for column in zip(*rows)] for name, rows in samples.items()}
print(f"\n{title:<10} {'wall ms':>9} {'min-max':>15} {'cpu ms':>9} {'peak MB':>9}")
for name, (wall, cpu, memory) in medians.items():
    walls = [row[0] for row in samples[name]]
    spread = f"{min(walls):.0f}-{max(walls):.0f}"
    print(f"{name:<10} {wall:>9.1f} {spread:>15} {cpu:>9.1f} {memory:>9.1f}")
ratios = [b / r for b, r in zip(medians["blink"], medians["ecs-rust"])]
print(f"{'blink/rust':<10} {ratios[0]:>8.2f}x {'':>15} {ratios[1]:>8.2f}x {ratios[2]:>8.2f}x")
PY
