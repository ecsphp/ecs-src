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
# - MbStrFunctions imports mb_strlen twice, when strlen is imported too
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -pi -e '
    s/\bstatic\s+(?=[\w\\]+ *[|&][\w|&\\ ]+\$)//gi;
    s/->(?=test_\w+ ?\()/->call_/g;
    s/(\@[\w\\]+ *\( *)\x27(?=\w+ *\))/$1/g;
    s/^\s*use\s+\\?function\s+\\?mb_\w+.*;\s*$/\n/i'
