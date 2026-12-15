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
        s/;$/;;/ if $. % 23 == 0;
        s/; (?=\S)/;\t /g if $. % 2 == 0;
        s/;(?=[ \t]+\S)/; ;/ if $. % 29 == 0;
        s/ => /\n    =>\n / if $. % 19 == 0;
        s/\[(?=[\w\$\x27"])/[ /g if $. % 5 == 1;
        s/(?<=[\w\x27"])\]/ ]/g if $. % 5 == 2;
        s/(?<=\w)\[/ [/g if $. % 11 == 0;
        s/\[\]/[ ]/g if $. % 3 == 0;
        s/^use (?=\w)/use \\/i if $. % 3 == 1;
        s/::/ :: /g if $. % 4 == 1;
        s/\(bool\) ?/!!/gi if $. % 2 == 0;
        s/\((\w+)\) (?=\$)/( $1 )/g;
        s/^(\s*(?:case|default)\b.*):$/$1;/i if $. % 2 == 0;
        s/\b0x([0-9a-f]+)/0X$1/gi;
        s/declare\(strict_types=1\)/declare ( strict_types = 1 )/i if $. % 2 == 0;
        s/^(\s*)\{$/$1\{\n/ if $. % 3 == 0;
        s/^(\s*namespace .*;)$/$1\n\n/i if $. % 2 == 0;
        s/\) ?: ?(?=[\w?\\])/) :/g if $. % 2 == 0;
        s/(?<=\w)(\+\+|--)/ $1/g;
        s/!(?=\$)/! /g;
        s/(?<=[(, ])\?(?=[\w\\])/? /g;
        s/(?<=\w)\((?=[\$\x27"\w)])/ (/g if $. % 6 == 0;
        s/#\[(.*)\]$/#[ $1 ]/;
        s/\/\/ /\/\// if $. % 2 == 0;
        s/^(\s*)\/\/ (.*)$/$1# $2/ if $. % 4 == 1;
        s/^(\s*)\/\/ ?(.*)$/$1\/* $2 *\// if $. % 4 == 3;
        s/^(\s*)\*\/$/$1***\// if $. % 3 == 0;
        s/^(\s*)\/\*$/$1\/***/;
        s/^(\s*)\}$/$1\}\n$1\/\/\n$1#/ if $. % 13 == 0;
        s/^(\s*\*.*)$/$1 \t/ if $. % 7 == 0;
        s/\n/\r\n/ if $. % 17 == 0;
        s/^(?=<\?)/\xEF\xBB\xBF/ if $. % 5 == 0;
        s/(\$\w+)\[(\d+)\]/$1\{$2\}/g if $. % 3 == 0;
        $_ .= "?>\n" if eof && $. % 3 == 0;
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
