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
    find "$work/src" -name '*.php' -print0 | sort -z | xargs -0 -P"$(nproc)" -n200 perl -pi -e '
        s/^\}$/}\n\/**\n * \@Foo (a : 1 ,b = {c=1,d : "x"  ,},\n *  \@Bar())\n * \@covers B\n * \@covers a\n *\/\nclass ZedTest extends TestCase implements Zed, \\Abc {\n\/** \@var int *\/\npublic \$b;\nconst A = 1;\n\n\n\/** \@dataProvider two_b *\/\npublic function test_a(\$a) { return null; }\nfunction three() {}\npublic static function two_b() { return [1234567, 0xABCDEF12]; }\n#[B, A, Foo(1)] #[A]\npublic function __construct(private int \$a, public ?string \$c = null) {}\npublic function setUp(): void { \$x = function (\$y) use (\$z, &\$w, \$v) { return \$v; }; }\nuse Foo;\n\n\/** \@depends test_a *\/\npublic function test_c() {}\n}\n/ if $. % 4 == 1;
        s/^(\s*)\}$/$1\}\n$1\/** Just text. *\/\n$1\$a = \$b .\n$1  "\\d\\\\w\\n" . 1 . 2.5 ?\n$1 foo() :\n$1 bar(\$a &&\n$1\$b);\n$1throw new Foo(\n$1  \$a, \/\/ why\n$1  1\n$1);/ if $. % 43 == 2;
        s/^(\s*)\* \@(param|return|var) (\S+)(.*)$/$1* \@$2 $3|null|Foo<B|a, array{x: int|null}>$4 The text./ if $. % 7 == 3;
        s/^(\s*)\* \@param (\S+) (\$\w+)(.*)$/$1* \@param $2   $3  $4\n$1*   more text\n$1* \@method static int foo(int|null \$a)  Bar/ if $. % 11 == 3;
        s/ (&&|\|\||\?\?|=>|=) /$1\n /g if $. % 17 == 5;
        s/^\}$/}\n?>\n<?= 1 ?>\n<?php/ if $. % 5 == 0;
        s/^(\s*)\}$/$1\}\n$1while (next(\$a)) { }\n$1for (;;) { break; }\n$1do { \$i++; } while (true);\n$1\$b = `ls \$a`;/ if $. % 31 == 0;
        s/^(\s*)\}$/$1\}\n$1if (\$a) { return 1; } else { foo(1, ); }\n$1if (\$a) { return 1; } elseif (\$b) echo 2;/ if $. % 37 == 0;
        s/^(\s*)\}$/$1\}\n$1switch (\$a) { case 1 : break; default : }\n$1\$b = "\${a} $\${a}";/ if $. % 41 == 0;
        s/^(\s*)\* \@(return|throws)(.*)$/$1* \@$2$3\n$1* \@param int \$x/ if $. % 3 == 0;
        s/^(\s*)\* \@(deprecated|internal|see)(.*)$/$1* {\@$2$3}/ if $. % 2 == 1;
        s/^(\s*)\/\*\*$/$1\/**\n$1 * {\@inheritdoc}\n$1 * \@covers Foo/ if $. % 5 == 0;
        s/^final class/final readonly class/;
        s/^(class|interface|trait) /readonly final  $1  /;
        s/\bself::/static::/g if $. % 2 == 0;
        s/ (implements|extends) (\w+)/ $1\n        $2/ if $. % 2 == 0;
        s/^(\s*)(public|protected) (static )?function (\w+)\(/$1$3 $2 function  $4 ( /;
        s/^(\s*)private function/$1function/;
        s/^(\s*)(private|protected) (\$\w+);$/$1readonly $2 ?int $3, \$other;/;
        s/\?(\w+) (\$\w+) = null/$1 $2 = null/ if $. % 2 == 0;
        s/\?(\w+) (\$\w+)/null|$1 $2/ if $. % 3 == 0;
        s/^(\s+)(->\w+\(.*)$/$1  $2/ if $. % 2 == 0;
        s/^(\s+)(\x27.*),$/$1  $2/ if $. % 5 == 0;
        s/^(\s+)([^\/]*\));$/$1$2\n$1;/ if $. % 7 == 0;
        s/^(\s*)(return|throw|break)\b/$1\$i--; $2/ if $. % 19 == 0;
        s/^(\s*)echo /$1print / if $. % 2 == 0;
        s/^(\s*)\}$/$1\}\n$1\$a = \$a ?? 5;\n$1\$b->c[1] += 1;\n$1unset(\$a); unset(\$b, \$c);\n$1\{ die(); }/ if $. % 29 == 0;
        s/\(\$(\w+)\)/(isset(\$$1) ? \$$1 : 1)/ if $. % 13 == 0;
        s/if \((\$\w+)\) /if (isset($1) && isset(\$b[0]) && isset(\$c)) /;
        s/\{\@(link|see|inheritdoc)(.*?)\}/{{ \@$1 $2 }}/gi if $. % 2 == 0;
        s/\@return (self|static|\$this)\b/\@return \@$1/ if $. % 2 == 0;
        s/^(use [\w\\]+\\)(\w+);$/$1\{$2};/ if $. % 4 == 1;
        s/^(use [\w\\]+\\)(\w+);$/$1\{$2, function foo, Bar as Baz,};/ if $. % 9 == 2;
        s/^(use (?!function|const)[\w\\]+);$/$1, Foo\\Bar;\nuse function a\\b;/ if $. % 11 == 3;
        s/^(    use \w+);$/$1, OtherTrait;/;
        s/(new [\w\\]+)\(\)/$1/g if $. % 2 == 0;
        s/\$this->(\w+)/\$this->\$$1/ if $. % 23 == 0;
        s/\@(param|return|var) int\b/\@$1 integer/ if $. % 2 == 0;
        s/\@(param|return|var) (string|bool|array)\b/\@$1 \u$2/ if $. % 3 == 0;
        s/\} (else|elseif|catch|finally|while)\b/}\n$1/ if $. % 2 == 0;
        s/(?<=[\w\x27]), (?=[\w\x27])/ , /g if $. % 3 == 2;
        s/\((?=[\$\w\x27"])/( /g if $. % 4 == 2;
        s/(?<=[\w\x27"\])])\)/ )/g if $. % 6 == 1;
        s/(?<=\w)\|(?=[\w\\])/ | /g if $. % 2 == 1 && !/\*/;
        s/(?<=\w) (?=\$\w+[,)])/  /g if $. % 5 == 1;
        s/ \? /?/g if $. % 2 == 0;
        s/ : /:/g if $. % 3 == 0;
        s/\[(\x27\w+\x27(?:, \x27\w+\x27)*)\]/array($1)/g if $. % 3 == 1;
        s/^(\s*)\[([^\[\]]*)\] = /$1list($2) = /;
        s/\\(Exception|Closure|Throwable|DateTime|Countable|stdClass)\b/\\\U$1/g if $. % 2 == 0;
        s/\b(count|sprintf|in_array|strlen|substr|array_map|implode)\(/\U$1(/g if $. % 4 == 1;
        s/\$this->/\$this?->/g if $. % 8 == 5;
        s/ \{\}$/\n{\n}/ if $. % 2 == 0;
        s/\@(param|return) (\w+)\|(\w+)/\@$1 $2|$3|\U$2/ if $. % 3 == 0;
        s/\bbreak;/continue;/ if $. % 3 == 0;
        s/\@var (\S+)/\@var \$foo $1/ if $. % 5 == 1 && !/\$/;
        s/\@var (\S+)$/\@var $1 \$foo/ if $. % 5 == 2;
        s/\/\*\* \@var (\S+) (\$\w+) /\/**\@var $1   $2/;
        s/inheritdoc/INHERITDOC/i if $. % 2 == 0;
        s/^(\s*)\*$/$1*\n$1*/ if $. % 2 == 0;
        s/^    (\s*\*)/$1/ if $. % 10 == 0;
        s/#\[(\w+)\]/#[$1()]/;
        s/^    /\t/ if $. % 6 == 5;
        s/^(\s*)\}$/$1    return;\n$1\}/ if $. % 9 == 4;
        s/(?<=\w)\\(?=\w)/ \\ /g if $. % 5 == 0 && /^(use|namespace) /;
        s/, (?=\S)/,/g if $. % 3 == 2;
        s/\b(require|include)(_once)? /$1$2  /;
        s/\x27([\w ]+)\x27/"$1"/g if $. % 2 == 0;
        s/(?<=[ (])(["\x27])(?=\w)/b$1/g if $. % 9 == 0;
        s/<<<\x27(\w+)\x27/<<<$1/;
        s/;$/; \$a = 1;/ if $. % 31 == 0 && !/^\s*(public|protected|private|const|use|abstract)\b/i;
        s/^(\s*if \(.*\)) \{$/$1: endif;\n$1 {/ if $. % 43 == 0;
        s/^(\s*)\} else \{$/$1} else {\n$1if (\$a): foo();\n$1else: bar();\n$1endif;/ if $. % 5 == 0;
        s/^(\s+)\}$/$1}\n$1while (\$a): foo(); endwhile;/ if $. % 47 == 0;
        s/^(use .*\\(\w+));$/$1 as $2;/ if $. % 6 == 1;
        s/^(use .*;)$/$1\n\n/ if $. % 5 == 2;
        s/([(,:?|] ?)(int|string|bool|array|void|mixed)\b/$1\U$2/g if $. % 5 == 3;
        s/ = (\$\w+);/ = (unset) $1;/ if $. % 4 == 3;
        s/^(\s*)\*\/$/$1* \@return void\n$1*\// if $. % 8 == 1;
        s/^(\s*)\*\/$/$1* \@access private\n$1* \@package Foo\n$1*\// if $. % 8 == 2;
        s/^(\s*)\*\/$/$1*\n$1*\/\n/ if $. % 8 == 3;
        s/^(\s*)\/\*\*$/$1\/** *\/\n$1\/**/ if $. % 6 == 2;
        s/^(\s*)\/\*\*$/$1\/**\n$1 */ if $. % 6 == 3;
        s/\b(function|return|if|else|foreach|as|class|public|private|static|new|use|namespace|true|false|null|self|parent|__dir__|__class__)\b/\U$1/gi if $. % 3 == 0;
        s/\@RETURN \(/\@return (/;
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

# blink's OrderedTypes turns "static null|A $a" into "A|staticnull $a"
find "$work/src" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -pi -e '
    s/\bstatic\s+(?=[\w\\]+ *[|&][\w|&\\ ]+\$)//gi'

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
