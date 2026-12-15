#!/usr/bin/env bash
# Fixes copies of the given directories with blink and with ecs-rust, using the
# same rules, and fails on any byte difference. With --mutate, the copies first
# get uppercased keywords and constants, stray whitespace and extra EOF
# newlines, so every ported rule has work to do.
#
#   rust/bin/parity.sh [--mutate] <dir>...
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
mutate=0
if [ "${1:-}" = "--mutate" ]; then
    mutate=1
    shift
fi
[ $# -gt 0 ] || { echo "usage: $0 [--mutate] <dir>..." >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

(cd "$root/blink" && go build -o "$work/blink" .)
(cd "$root/rust" && cargo build --release --quiet)

mkdir -p "$work/src"
for dir in "$@"; do
    mkdir -p "$work/src/$(basename "$dir")"
    cp -r "$dir/." "$work/src/$(basename "$dir")/"
done

if [ "$mutate" = 1 ]; then
    find "$work/src" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -pi -e '
        s/\b(function|return|if|else|foreach|as|class|public|private|static|new|use|namespace|true|false|null|self|parent|__dir__|__class__)\b/\U$1/gi if $. % 3 == 0;
        s/\belseif\b/else if/g;
        s/(?<=\w)->(?=\w)/ -> /g if $. % 4 == 0;
        s/!=(?!=)/<>/g;
        s/\((int|bool|string|array)\)/(\U$1)/g if $. % 2 == 0;
        s/\(int\)/(integer)/g;
        s/\b(__construct|__toString|__get)\(/\U$1(/g;
        s/;(\s*\?>)/$1/ if $. % 2 == 0;
        s/^<\?php\n/<?php /  if $. % 3 == 1;
        s/^<\?php\b/<?/ if $. % 3 == 2;
        s/;\n/;  \n/ if $. % 5 == 0;
        s/;\n/ ;\n/ if $. % 7 == 0;
        s/^\n/  \t\n/ if $. % 2 == 0;
        s/^namespace /  namespace / if $. % 2 == 1;
        $_ .= "\n\n" if eof'
fi

cp -r "$work/src" "$work/blink-out"
cp -r "$work/src" "$work/rust-out"

"$root/rust/target/release/ecs-rust" list-checkers \
    | jq -R . | jq -s '{rules: .}' > "$work/blink.json"

# blink lints each fixed file with $BLINK_PHP; /bin/true skips that, ecs-rust does not lint
BLINK_PHP=/bin/true "$work/blink" --config "$work/blink.json" --fix --no-diffs "$work/blink-out"/* > /dev/null || true
"$root/rust/target/release/ecs-rust" fix "$work/rust-out"/* | tail -1

if diff -r "$work/blink-out" "$work/rust-out" > "$work/diff.txt"; then
    echo "parity: no differences"
    exit 0
fi
echo "parity: blink and ecs-rust differ in $(grep -c '^diff -r' "$work/diff.txt") files"
head -200 "$work/diff.txt"
exit 1
