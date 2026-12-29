#!/usr/bin/env bash
# Times blink and ecs-rust in check mode on the given directories, once with
# the rules ecs-rust has that fix, but not those that undo another, and once
# with the rules that only report. Fails when ecs-rust is not faster in both.
# The copies are fixed first, as a project in CI is, so blink builds no diffs.
# SyntaxSniff is left out: it runs "php -l" on each file, so its time is PHP's.
#
# A single run has no warm-up, enough to tell which one is faster.
#
#   rust/bin/speed.sh <dir>... [runs]
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
runs=5
if [[ "${*: -1}" =~ ^[0-9]+$ ]]; then
    runs="${*: -1}"
    set -- "${@:1:$#-1}"
fi
[ $# -gt 0 ] || { echo "usage: $0 <dir>... [runs]" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

(cd "$root/blink" && go build -o "$work/blink" .)
# CI passes a binary built once for all jobs
if [ -n "${ECS_RUST_BIN:-}" ]; then
    cp "$ECS_RUST_BIN" "$work/ecs-rust"
else
    (cd "$root/rust" && cargo build --release --quiet)
    cp "$root/rust/target/release/ecs-rust" "$work/ecs-rust"
fi

mkdir -p "$work/src"
for dir in "$@"; do
    cp -r "$dir" "$work/src/"
done

{
    "$work/ecs-rust" list-checkers --opposite
    echo 'PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\SyntaxSniff'
} > "$work/left-out.txt"
"$work/ecs-rust" list-checkers --all | grep -vxFf "$work/left-out.txt" | jq -R . | jq -s '{rules: .}' > "$work/all.json"
"$work/ecs-rust" list-checkers --report-only > "$work/report-only.txt"
# some rules make work for rules that ran before them
for _ in 1 2 3 4 5; do
    if "$work/ecs-rust" check --config "$work/all.json" "$work/src" >/dev/null; then break; fi
    BLINK_PHP=/bin/true "$work/ecs-rust" fix --config "$work/all.json" "$work/src" >/dev/null || true
done

python3 - "$work" "$runs" <<'PY'
import json, statistics, subprocess, sys, time

work, runs = sys.argv[1], int(sys.argv[2])
names = json.load(open(f"{work}/all.json"))["rules"]
report_only = set(open(f"{work}/report-only.txt").read().split())
groups = {
    "fixers": [n for n in names if n not in report_only],
    "report-only": [n for n in names if n in report_only],
}
env = {"BLINK_PHP": "/bin/true", "PATH": "/usr/bin:/bin"}
failed = False
for group, rules in groups.items():
    if not rules:
        continue
    config = f"{work}/{group}.json"
    json.dump({"rules": rules}, open(config, "w"))
    tools = {
        "blink": [f"{work}/blink", "--config", config, "--no-diffs", f"{work}/src"],
        "ecs-rust": [f"{work}/ecs-rust", "check", "--config", config, f"{work}/src"],
    }
    times = {tool: [] for tool in tools}
    warm_ups = 1 if runs > 1 else 0
    for i in range(warm_ups + runs):
        for tool, cmd in tools.items():
            start = time.perf_counter()
            subprocess.run(cmd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if i >= warm_ups:
                times[tool].append(time.perf_counter() - start)
    blink, rust = (statistics.median(times[t]) for t in tools)
    verdict = "ok" if rust < blink else "SLOWER"
    print(f"{group}: {len(rules)} rules, blink {blink:.3f} s, ecs-rust {rust:.3f} s, {blink / rust:.2f}x: {verdict}")
    failed |= rust >= blink
sys.exit(1 if failed else 0)
PY
