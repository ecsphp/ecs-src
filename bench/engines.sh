#!/usr/bin/env bash
#
# The three ECS engines over the same corpus: PHP, ecs-go (blink/) and ecs-rust
# (rust/). Each run fixes a fresh copy of the corpus with the same ecs.php.
# Prints median wall time and peak memory as a markdown table.
#
# ecs-go and ecs-rust are called directly, without the "php -l" that --blink runs
# on each fixed file: that would time PHP starting, not the engine.
#
# Memory is the peak sum over the whole process tree (PHP workers included),
# sampled every 50 ms as PSS, so pages shared between processes count once.
# Sampling needs Linux.
#
# Usage:
#   bench/engines.sh [corpus.json] [runs]
#
# Defaults: blink/parity/corpora/laravel.json, 3 runs.
set -euo pipefail

fail() { echo "bench: $*" >&2; exit 2; }

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CORPUS="${1:-$REPO_ROOT/blink/parity/corpora/laravel.json}"
RUNS="${2:-3}"

[ -f "$CORPUS" ] || fail "corpus json not found: $CORPUS"
[ -d "$REPO_ROOT/vendor" ] || fail "run composer install first"
for tool in go cargo jq python3; do
    command -v "$tool" >/dev/null || fail "$tool is required"
done

WORKDIR="$(mktemp -d)"
trap 'rm -rf "$WORKDIR"' EXIT

echo "==> building ecs-go and ecs-rust" >&2
( cd "$REPO_ROOT/blink" && CGO_ENABLED=0 go build -trimpath -ldflags="-s -w" -o "$WORKDIR/ecs-go" . ) || fail "ecs-go build failed"
# the optimization of the shipped binary, whatever the release profile is
export CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_INCREMENTAL=false
( cd "$REPO_ROOT/rust" && cargo build --release --locked --quiet ) || fail "ecs-rust build failed"
cp "$REPO_ROOT/rust/target/release/ecs-rust" "$WORKDIR/ecs-rust"

repo=$(jq -r '.repo' "$CORPUS")
echo "==> cloning $repo" >&2
git clone --quiet --depth 1 "$repo" "$WORKDIR/corpus" || fail "clone failed: $repo"
mapfile -t paths < <(jq -r '.paths[]' "$CORPUS")

{
    echo '<?php'
    echo 'return Symplify\EasyCodingStandard\Config\ECSConfig::configure()'
    echo "    ->withPreparedSets($(jq -r '.sets | map("\(.): true") | join(", ")' "$CORPUS"))"
    echo "    ->withSkip([$(jq -r '(.skip // []) | map("'"'"'\(.)'"'"'") | join(", ")' "$CORPUS")])"
    # the default 120 s timeout ends workers early on a busy machine
    echo '    ->withParallel(timeoutSeconds: 1800);'
} > "$WORKDIR/ecs.php"

export XDEBUG_MODE=off
files=$(cd "$WORKDIR/corpus" && find "${paths[@]}" -name '*.php' | wc -l)
echo "==> $RUNS runs each, $files PHP files" >&2
echo "$(jq -r .name "$CORPUS") $(git -C "$WORKDIR/corpus" rev-parse --short HEAD), $files PHP files, $(nproc) cores, median of $RUNS runs"
echo

python3 - "$REPO_ROOT" "$WORKDIR" "$RUNS" "${paths[@]}" <<'PY'
import os, shutil, statistics, subprocess, sys, time

root, workdir, runs, paths = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4:]
tree = f"{workdir}/tree"
engines = {
    "ECS (PHP)": None,
    "ecs-go": f"{workdir}/ecs-go",
    "ecs-rust": f"{workdir}/ecs-rust",
}


def tree_memory(session):
    total = 0
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{pid}/stat") as stat:
                if int(stat.read().rsplit(")", 1)[1].split()[3]) != session:
                    continue
            with open(f"/proc/{pid}/smaps_rollup") as smaps:
                total += next(int(line.split()[1]) for line in smaps if line.startswith("Pss:"))
        except (OSError, StopIteration):
            continue  # the process has just ended
    return total / 1024


def run(binary):
    shutil.rmtree(tree, ignore_errors=True)
    for path in paths:
        shutil.copytree(f"{workdir}/corpus/{path}", f"{tree}/{path}", symlinks=True)
    command = [f"{root}/bin/ecs", "check", *(f"{tree}/{path}" for path in paths), "--fix", "--no-diffs",
               "--no-progress-bar", "--clear-cache", "--memory-limit=2G", "--config", f"{workdir}/ecs.php", "--no-blink"]
    if binary:
        with open(f"{workdir}/config.json", "w") as config:
            subprocess.run([f"{root}/bin/ecs", "dump-config", *(f"{tree}/{path}" for path in paths),
                            "--config", f"{workdir}/ecs.php"], stdout=config, check=True)
        command = [binary, "--ecs-config", f"{workdir}/config.json", "--fix", "--no-diffs"]
    peak = 0
    with open(f"{workdir}/run.log", "wb") as log:
        start = time.perf_counter()
        process = subprocess.Popen(command, cwd=workdir, env={**os.environ, "BLINK_PHP": "/bin/true"}, stdout=log, stderr=log, start_new_session=True)
        while process.poll() is None:
            peak = max(peak, tree_memory(process.pid))
            time.sleep(0.05)
        wall = time.perf_counter() - start
    with open(f"{workdir}/run.log", errors="replace") as log:
        output = log.read()
    # 1 and 2 mean that errors are left to fix by hand
    if process.returncode not in (0, 1, 2) or any(
            error in output for error in ("Fatal error", "Uncaught", "timed out", "System error")):
        sys.exit(f"bench: exit {process.returncode}\n{output[-3000:]}")
    changed = subprocess.run(["diff", "-rq", *(f"{base}/{paths[0]}" for base in (f"{workdir}/corpus", tree))],
                             capture_output=True, text=True).stdout.count("\n")
    if not changed:
        sys.exit(f"bench: nothing was fixed\n{output[-3000:]}")
    return wall, peak, changed


samples = {name: [] for name in engines}
for i in range(runs):
    for name, binary in engines.items():
        samples[name].append(run(binary))
        print(f"    {name:<18} {samples[name][-1][0]:7.2f} s {samples[name][-1][1]:7.0f} MB"
              f" {samples[name][-1][2]} files changed, load {os.getloadavg()[0]:.0f}", file=sys.stderr)

print("| engine | time | peak memory |\n| --- | ---: | ---: |")
for name, rows in samples.items():
    print(f"| {name} | {statistics.median(r[0] for r in rows):.1f} s | {statistics.median(r[1] for r in rows):,.0f} MB |")
PY
