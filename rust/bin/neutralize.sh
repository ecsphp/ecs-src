#!/usr/bin/env bash
# Rewrites code that blink breaks and ecs-rust does not, so that any difference
# left between their results is a bug of ecs-rust. Changes the files in place,
# run it on copies only.
#
#   rust/bin/neutralize.sh <dir>
set -euo pipefail

# - OrderedTypes turns "static null|A $a" into "A|staticnull $a"
# - PhpUnitMethodCasing renames test_a(), but not the call $this->test_a()
# - DoctrineAnnotationSpaces drops the quote of "@Foo('string)" in prose
# - NoUnsetOnProperty takes the cast "(unset)" for a call
# - IncrementStyle moves the "++" of "STATIC::$a++" to another variable
# - NoTrailingWhitespaceInString takes bytes in the middle of UTF-8 characters
#   for spaces and line breaks
# - PhpdocReadonlyClassCommentToKeyword makes classes with untyped or static
#   properties readonly
# - MbStrFunctions imports mb_strlen twice, when strlen is imported too
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -pi -e '
    s/\bstatic\s+(?=[\w\\]+ *[|&][\w|&\\ ]+\$)//gi;
    s/->\s*(?=test_\w+ ?\()/->call_/g;
    s/(\@[\w\\]+ *\( *)\x27(?=\w+ *\))/$1/g;
    s/[\xc2-\xf4][\x80-\xbf]*\xa0(?:\x85[\x80-\xbf]*|(?=\s))|\xc2\x85|\xe2\x80[\xa8\xa9]/x/g;
    s/\bstatic(?=\s*::)/static/gi;
    s/\(\s*unset\s*\)\s*(?=\$)//gi;
    s/^\s*use\s+\\?function\s+\\?mb_\w+.*;\s*$/\n/i'
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
    s/\@readonly\b/readonly/g if /\b(public|protected|private|var|static)\s+(\w+\s+)?\$\w/i'
