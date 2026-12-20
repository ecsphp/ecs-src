#!/usr/bin/env bash
# Rewrites code that blink breaks and ecs-rust does not, so that any difference
# left between their results is a bug of ecs-rust. Changes the files in place,
# run it on copies only.
#
#   rust/bin/neutralize.sh <dir>
set -euo pipefail

# - OrderedTypes turns "static null|A $a" into "A|staticnull $a"
# - PhpUnitMethodCasing renames test_a(), but not the call $this->test_a()
#   and not the attribute that PhpUnitAttributes makes of "@depends test_a"
# - DoctrineAnnotationSpaces drops the quote of "@Foo('string)" in prose
#   and the ">" of "@type (Foo<int>)"
# - NoUnsetOnProperty takes the cast "(unset)" for a call
# - IncrementStyle moves the "++" of "STATIC::$a++" to another variable
# - NoTrailingWhitespaceInString takes bytes in the middle of UTF-8 characters
#   for spaces and line breaks
# - PhpdocReadonlyClassCommentToKeyword makes classes with untyped or static
#   properties readonly
# - PhpdocSummary adds a second full stop in lines that end with "\r\n"
# - PhpdocTagNoNamedArguments drops the text before the "/" of "/** A/b */"
# - HeredocIndentation mixes tabs and spaces, which PHP rejects
# - PhpUnitTestAnnotation renames "clone" and "Foo" in "@depends clone Foo::bar"
# - PhpUnitAttributes takes the doc comment of a readonly class for one of a method
# - ExplicitStringVariable turns "$$a" into the variable variable "${$a}"
# - FullyQualifiedStrictTypes takes "use A\{function foo}" for a class
# - PhpdocTo{Return,Param,Property}Type declare types that PHP rejects: "mixed|int",
#   "int" for a function with "return;" or for a default of null, ...
# - ClassKeyword turns "\n\n" into \n\n::class
# - FinalClass makes classes final that others in the file extend
# - GlobalNamespaceImport adds imports between the braces of "use Foo { }" in a "CLASS"
# - GroupImport joins the imports of several namespaces
# - NoNullPropertyInitialization removes code between nested anonymous classes
# - PhpUnitExpectation changes the calls in a heredoc
# - YodaStyle turns "...$a === null" into "null === ...$a"
# - NativeConstantInvocation adds "\" to the names in "use const A, B"
# - NoPhp4Constructor misses "NAMESPACE" and "$this?->__construct()"
# - NoBreakComment writes the moved comment after the next "case" instead of
#   before it
# - MbStrFunctions imports mb_strlen twice, when strlen is imported too
# - NonPrintableCharacter halves the double backslashes of a nowdoc
# - RequireNowdoc turns the spaces at the start of the lines of a heredoc into tabs,
#   also of one that MultilineStringToHeredoc makes, and unescapes "<<< EOT" without
#   quoting it
# - DisallowDirectMagicInvokeCall turns "$a->b->__invoke()" into the method call "$a->b()"
#   and "new Foo()->__invoke()" into "new Foo()()"
# - RequireTrailingCommaInCall adds a comma to "foo(...)", once LineLength breaks that line
# - the sniffs LowerCaseKeyword, LowercaseClassKeywords and LowercaseFunctionKeywords
#   rename the constant of "const PUBLIC = A::PUBLIC"
# - HeredocClosingMarker breaks a constant with variables in its heredoc, which
#   PHP rejects anyway
# - EndFileNewline adds the line break to the last ";", so SemicolonSpacing does not
#   see the blank before it
# - ConstantSpacing deletes a comment between the last constant and an empty line
# - MethodDeclaration cuts a comment right after a modifier: "static/**"
# - SelfMemberReference turns "Foo::create()" into "self::create()", which changes
#   what "static" stands for in create()
# - UnusedInheritedVariablePassedToClosure removes variables that a file uses,
#   which the closure includes
# - NamespaceDeclaration adds a line break to a text that starts in the line of
#   the namespace
# - the sniff Traits\UseDeclaration stops halfway at "use A, B; use C;" on one
#   line, a second run goes on
# - RequireMultiLineMethodSignature indents the parameters with the first token of
#   the line, when that is code
# - ModernClassNameReference uses self and static outside of classes
# - AnnotationName changes other lines or crashes when a comment has other line breaks
#   than the first one of the file
# - EmptyComment stops at the second of two empty comments in a row
# - UselessParentheses turns "@($a / $b)" into "@$a / $b" and "$a && (0 === $b || c())"
#   into "$a && 0 === $b || c()", and "1 . (2.5) ? a() : b()" into "1 .2.5 ? a() : b()"
# - RequireConstructorPropertyPromotion keeps a property with a comment behind it,
#   that it adds to the constructor too, and the second line of "$this->a =\n$a;"
# - UseFromSameNamespace takes "namespace A \ B" for "A", and drops all names of
#   "use A\B, C\D" and "use A\{B, C}" for the first one
# - UselessConstantTypeHint drops the other tags of the comment too
# - ThrowsAnnotationsOrder drops the tags between two "@throws"
# - DisallowArrayTypeHintSyntax writes "array|null<A>", "mixed<A>" and, for an array
#   in another type, the native type of the whole parameter
# - the Slevomat sniffs find no tags in "\n" lines, when the file or the comment
#   starts with a "\r\n" one
# - DisallowCommentAfterCode moves a comment after "<?php" before it, one after a
#   doc comment into that, and the doc comment of an anonymous class off it
# - FullyQualifiedGlobalConstants adds a "\" in "use A, B { c as private d; }", and
#   none in "(A & $b)"
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -pi -e '
    s/\bstatic\s+(?=[\w\\]+ *[|&][\w|&\\ ]+\$)//gi;
    s/->\s*(?=test_\w+ ?\()/->call_/g;
    s/(\@[\w\\]+ *\( *)\x27(?=\w+ *\))/$1/g;
    s/(\@\w+ *\(.*\w)>(?= *\))/$1/;
    s/[\xc2-\xf4][\x80-\xbf]*\xa0(?:\x85[\x80-\xbf]*|(?=\s))|\xc2\x85|\xe2\x80[\xa8\xa9]/x/g;
    s/\bstatic(?=\s*::)/static/gi;
    s/^(\s*\*\s*(?:[^\@\s\/]|\@readonly).*?)\s*\r$/$1/;
    s/(?<=\w)\/(?=\w)/-/g if m{^\s*/\*\* .*\*/\s*$};
    s/\t/    /g if /<<</;
    s/\.\.\.(?=\s*[\$\w\\][\w\$\\>:?() -]*[!=]==?)//g;
    s/\@depends(?=\s+((clone|shallowClone)\s|[\w\\]+::))/\@see/;
    s/(\@depends\s+test)_(\w)/$1\u$2/;
    s/"((?:[^"\\]|\\.)*)"/my $v = $1; $v =~ s{(?<!\\)\$(?=\$[a-z_])}{\\\$}gi; "\"$v\""/ge;
    s/\(\s*unset\s*\)\s*(?=\$)//gi;
    s/\(\s*\.\.\.\s*\)/()/g if length > 90;
    s/^\s*use\s+\\?function\s+\\?mb_\w+.*;\s*$/\n/i'
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
    s/(<<<[ \t]*"?(\w+)"?\r?\n)(.*?)(?=\n[ \t]*\2\b)/my ($h, $v) = ($1, $3); $v =~ s{(?<!\\)\$(?=\$[a-z_]|this\s*\??->\s*(?:setE|e)xpect)}{\\\$}gi; "$h$v"/gse;
    s/(\bconst\s[^;={]*=\s*<<<[ \t]*"?(\w+)"?\r?\n)(.*?)(?=\n[ \t]*\2\b)/my ($h, $v) = ($1, $3); $v =~ s{(?<!\\)\$(?=[a-z_\x7b])}{\\\$}gi; "$h$v"/gise;
    s/\@readonly\b/readonly/g if /\b(public|protected|private|var|static)\s+(\w+\s+)?\$\w/i;
    s/(<<<["\x27]?(\w+)["\x27]?\s*\n.*?\n\s*\2\b)/my $h = $1; $h =~ s{\t}{    }g; $h/gse;
    s/\breadonly\s+(?=(?:(?:final|abstract)\s+)*class\b(?=[^{]*\bextends\b)[^{]*Test(?:Case)?(?:Interface)?\b)//gi;
    s/\bNAMESPACE(?=\s+\w)/namespace/g;
    s/(\$\w+\s*=\s*)\\?null\b/${1}0/gi if /\bnew\s+class\s*\([^{;]*\bnew\s+class\b/i;
    my ($namespaces, $number) = (scalar(() = /^\s*(?:<\?(?:php)?\s*)?namespace\s+\w/gmi), 0);
    s/^(\s*use\s+(?:function\s+|const\s+)?(?:\\\s*)?)(?=\w)/$1 . "N" . ++$number/gmie if $namespaces > 1;
    s/\bCLASS\b/class/g if /\buse\s[\w\\, ]*\w\s*\{/;
    s{(?://|\#|/\*) ?no break.*(?=\n\s*(?:\}|\#|/[/*]))}{}gi;
    s/\$this\s*\K\?->(?=\s*__construct\b)/->/gi;
    s/(?<!\\)"(?=[\w\\\x80-\xff]*\\[ntrvefx])([\w\\\x80-\xff]*[\w\x80-\xff])"/"$1 "/g;
    s/^(\s*use\s+const\s+)([^;{]*,[^;{]*);/join "\n", map { "$1$_;" } split m{\s*,\s*}, $2/gmie;
    s/(\bconst\s+(?:\w+\s+)?(\w+)\s*=[^;]*::\s*)(?=\2\b)/${1}_/gi;
    s{\b(static|final|abstract)(?=/\*)}{$1 }gi;
    s/^(\s*(?:<\?(?:php)?\s*)?namespace\s+[\w\\]+;)(?=.*(?:<<<|"|\?>))/$1\n\n/gmi;
    s/\}(?=[ \t]*\?>)/}\n\n/g if $namespaces;
    s/(\buse\s*\([^()]*\)[^{};()]*)(\{(?:[^{}]++|(?2))*+\})/my ($h, $v) = ($1, $2); $v =~ s{(?<![>:\$\w])(?:include|require)(?:_once)?\b}{print}gi; "$h$v"/gise;
    my %classes = map { lc, 1 } /\bclass\s+(\w+)/gi;
    s/\bextends\s+(\w+)\b(?!\s*\\)\K/$classes{lc $1} ? "_" : ""/gie;
    s/\b(\w+)\b(?=\s*::\s*(?:\$?\w+\s*\(|\{))/$classes{lc $1} ? "$1_" : $1/ge'
# the next block marks each type that PHP rejects as "resource", which is never declared
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
    BEGIN {
        $doc = qr{/\*(?:(?!\*/).)*+\*/}s;
        $docs = qr{(?:$doc\s*+)++}; # rules can remove the last one
        $body = qr{(\{(?:[^{}\x27"/\#]++|\x27(?:[^\x27\\\n]|\\.)*+\x27|"(?:[^"\\]|\\.)*+"|(?://|\#)[^\n]*+|/\*.*?\*/|/|(?-1))*+\})}s;
        $nested = qr/(?!)/;
        $nested = qr/[<({](?:[^<>(){}\n]++|$nested)*+[>)}]/ for 1 .. 4;
        $value = qr/(?:[-+]?[\d.]|\x27|"|\\?(?:true|false|null)\b|\[|array\b)/i;
        sub rejects {
            my ($tag, $type) = @_;
            1 while $type =~ s/<[^<>]*>|\{[^{}]*\}|\([^()]*\)//g;
            my @parts = map { s/.*\]$/array/r } split /\|/, $type;
            return 0 if @parts < 2;
            my %seen;
            $seen{lc($_ =~ s/^\\//r)}{$_} = 1 for @parts;
            return 1 if grep { keys %$_ > 1 } values %seen;
            my $has = sub { my $re = shift; scalar grep { /^\\?(?:$re)$/i } @parts };
            my $native = "int|integer|float|double|real|string|bool|boolean|true|false|null|array|list|callable|callback|iterable|object|mixed";
            return $has->("void|never") || ($has->("mixed") && @parts > $has->("mixed|null"))
                || ($has->("object") && @parts > $has->($native))
                || ($has->("iterable") && grep { /^\\?(array|list|Traversable)$/ } @parts)
                || ($tag eq "var" && $has->("callable|callback"));
        }
        sub fits {
            my ($tag, $type, $value) = @_;
            1 while $type =~ s/<[^<>]*>|\{[^{}]*\}|\([^()]*\)//g;
            return 1 if $type =~ /\bmixed\b/;
            return $tag eq "param" || $type =~ /\bnull\b|^\?/ if $value =~ /null/i;
            return $type =~ /\b(bool|boolean|true|false)\b/ if $value =~ /^\\?[tf]/i;
            return $type =~ /\bstring\b/ if $value =~ /^[\x27"]/;
            return $type =~ /\b(array|list|iterable)\b|\]/ if $value =~ /^(\[|array)/i;
            return $type =~ /\b(int|integer|float|double|real)\b/;
        }
        sub mark {
            my ($doc, $rejected) = @_;
            $doc =~ s/(\@(param|return|var)\s+)((?!\$)(?:[^\s*<({]|$nested)+)((?:[ \t]*+(?:\[\]|\||::)[^\s*]*)*+)(?=([^\n]*))/$1 . ($rejected->($2, $3, $5) ? "resource" : "$3$4")/ge;
            return $doc;
        }
    }
    s/^(\s*use\s+(?!function|const)[^;(]*\{[^;}]*)\bfunction foo\b/$1function plugh/gim;
    s/$doc/mark($&, \&rejects)/ge;
    s{($docs)((?:\s++|//[^\n]*|/\*(?!\*).*?\*/|abstract\b|final\b|public\b|protected\b|private\b|static\b)*+(?:function|fn)\b\s*+&?\s*+(\w*)\s*\([^\{;]*)(?:$body|(?=(\{)))?}{
        my ($text, $head, $name, $code, $is_unread) = ($1, $2, $3, $4 // "", $5);
        my $yields = $is_unread || $code =~ /\byield\b/i;
        my $returns_nothing = $code =~ /\breturn\s*(\\?null\s*)?;/i;
        my $returns = $code =~ /\breturn\s*[^\s;]/i;
        mark($text, sub {
            my ($tag, $type, $rest) = @_;
            return $name =~ /^__/ || $yields || ($returns && $type =~ /\b(void|never)\b/ || $returns_nothing && $type !~ /\bvoid\b/) if $tag eq "return";
            return 1 if $name =~ /^__(call|callStatic|[gs]et|isset|unset|unserialize|set_state)$/i;
            return $type ne "mixed" if $name =~ /^offset(exists|get|set|unset)$/i;
            my ($variable) = $rest =~ /(\$\w+)/;
            return $variable && $head =~ /\Q$variable\E\s*=\s*($value)/ && !fits("param", $type, $1);
        }) . $head . $code;
    }gsie;
    s{($docs)(\s*(?:(?:private|protected|public|static|var)\s+)+\$[^;]*;)}{
        my ($text, $head) = ($1, $2);
        my @values = $head =~ /\$[\w\x80-\xff]+\s*=\s*($value)/g;
        my $is_static = $head =~ /\bstatic\b/i; # OrderedTypes, see above
        mark($text, sub {
            my ($tag, $type) = @_;
            ($is_static && $type =~ /[|&]/) || grep { !fits($tag, $type, $_) } @values;
        }) . $head;
    }gsie'
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
    s{(?://|\#(?!\[))[^\n]*|/\*.*?\*/|<<<[ \t]*["\x27]?(\w+)["\x27]?\r?\n(?:.*?\n)??[ \t]*\1\b|("(?:[^"\\]|\\.)*+"|\x27(?:[^\x27\\]|\\.)*+\x27)}{my ($v, $string) = ($&, $2); $v =~ s/\n\K(?: {4}| *\t)[ \t]*/  /g , $v =~ /\n/ && $v =~ s/\t|^.\K {4,}/  /g if $string; $v}gse;
    s/<<<\K[ \t]+(?=["\x27\w])//g;
    s/\@(?=\(\$)//g;
    s/ \. \K[\d.]+(?=\s*\?)/\$x/g;
    s/\$this\s*->\s*\w+\s*=\K\s*\n\s*(?=\$\w+\s*;)/ /gi;
    s/[^\w\s\)]\s*\(\s*\K(?:true|false|null|\d+)(?=\s*[!=]==)/_x/gi;
    s{^\s*(?:(?:private|protected|public|readonly)\s[^;=\n()]*\$\w+\s*(?:=[^;\n]*)?;)\K[ \t]*(?://|\#|/\*)(?:(?!\*/).)*(?:\*/)?$}{}gmi;
    s/(?:->|::)\s*\$?\w+\s*->\s*\K__invoke\b/invoke/gi;
    s/\bnew\s+[\w\\]+\s*(\((?:[^()]++|(?1))*+\))?\s*\)?\s*->\s*\K__invoke\b/invoke/gi;
    s/<<<"?(\w+)"?(?=(\r?\n(?:(?:[^\n\\\$]|\\[^\nnrtvef0-7xu]|\\(?=\n))*\n)*?[ \t]*\1\b))/my ($l, $v) = ($1, $2); $v =~ m{\t|^    |\r\n(?s:.*)[^\r]\n}m ? "<<<\x27$l\x27" : $&/ge'
# once more over the heredocs, as the steps above change where they end, and no
# third semicolon in a "for (;;)"
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
    s{(<<<[ \t]*(["\x27]?)(\w+)\2.*?\n[ \t]*\3\b)}{my ($h, $q) = ($1, $2); $q eq "\x27" ? $h =~ s/\\{2,}/\\/gr : $h =~ s/\\{3,}/\\\\/gr}gse;
    s/(\bfor\s*\([^;{}]*;[^;{}]*;);+/$1/gi;
    s/(\buse\s[^;{}()]*,[^;{}()]*;)[ \t]*(?=use\b)/$1\n/gi'
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
    s{^(?=\S)([^\n]*?[;\{\}]\h)(?=(?:(?:public|protected|private|static|final|abstract)\h+)*function\h+&?\w+\h*\(\h*[^)\s])}{$1\n    }gim;
    s/\b(get_class|get_called_class)\h*\(\h*(?:\$this\h*)?\)/foo()/gi if /^function\h+(?!three\b|tearDown\b)\w|\bif\h*\(\h*!\h*\\?function_exists\b/im;
    if (/\@(?:[A-Z]{2}|inheritdoc)/) {
        s{/\*\*.*?\*/}{$& =~ s/\r\n/\n/gr}gse;
        s/\A[^\n]*\K\r\n/\n/;
    }
    s{^\h*//\h*\r?\n(?=\h*#\h*\r?$)}{}gm'

find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
    BEGIN { $doc = qr{/\*\*(?:(?!\*/).)*+\*/}s; $name = qr/[\w\\]+/ }
    s{^((?:\t|    ){1,2}\w[^\n]*;)[ \t]*//[^\n]*(?=\r?\n\h*\r?\n)}{$1}gm;
    if (/[^\r]\n/) {
        s/\A([^\n]*)\r\n/$1\n/;
        s{$doc}{$& =~ s/\r\n/\n/gr}gse;
    }
    s{(<\?(?:php)?)[ \t]+(?=/[*/]|\#)}{$1\n}gi;
    s/[ \t]+(?=;\s*\z)//;
    s{(\*/)[ \t]+(?=//)}{$1\n}g;
    s/(\bnew\s+)(?:$doc\s*)?(class\b[^{;]*?\bextends\s+)[\w\\]*Test\w*/$1$2Foo/gi;
    s/(^\s*use\s[\w\\,\s]*\w)\s*\{[^{}]*\}/$1;/gmi;
    s/(\(\s*\\?[A-Z]+_[A-Z_]+\s*)&(?=\s*\$)/$1+/g;
    s/(\buse\s+)([\w\\][\w\\, \t]*[;\x7b])/my ($k, $n) = ($1, $2); $k . $n =~ s{\s*\\\s*}{\\}gr/gmie;
    s/^(\s*(?:<\?(?:php)?\s*)?namespace\s+)(\w+(?:\s*\\\s*\w+)+)/my ($k, $n) = ($1, $2); $k . $n =~ s{\s+}{}gr/gmie;
    my ($namespace) = /^\s*(?:<\?(?:php)?\s*)?namespace\s+($name)/mi;
    if ($namespace) {
        s/^(\s*use\s+)(\\?\Q$namespace\E\\\w+\s*),\s*([^;{]+;)/$1$2;\n$1$3/gmi;
    } else {
        s/^\s*use\s+[^;({]*\\\s*\{[^;}]*\}\s*;//gmi;
        s/^(\s*use\s+\\?\w+\s*),\s*([^;{]+;)/$1;\nuse $2/gmi;
    }
    s{($doc)(?=(?:\s++|\#\[[^\n]*\]|/\*.*?\*/|//[^\n]*|final\b|public\b|protected\b|private\b)*+const\b)}{my $d = $1; $d =~ /\@var\b/ && $d =~ /\@(?!var\b)\w/ ? $d =~ s/\@var\b/\@type/gr : $d}gsie;
    s{$doc}{my $d = $&; $d =~ /\@throws\b(?:(?!\@throws).)*\n[\s*]*\@(?!throws).*\@throws/s ? $d =~ s/\@throws/\@see/gr : $d}gse;
    s{($doc)((?:(?!/\*\*)[^;\x7b])*)}{
        my ($d, $head) = ($1, $2);
        my $flat = $head =~ s/\s*\|\s*/|/gr;
        my $takes_types = sub { my $hint = shift; $hint !~ /[|&()]|^\??(?:mixed|object|callable|string|int|float|bool|true|false|null|void|never)$/i };
        $d =~ s{(\@(?:\w+-)?(param|return)\s+)([^\n]*)}{
            my ($tag, $kind, $rest) = ($1, $2, $3);
            my ($variable) = $rest =~ /(\$\w+)/;
            my ($hint) = $kind eq "param" ? ($variable ? $flat =~ /([\w\\|&?]+)\s*&?\s*(?:\.\.\.\s*)?\Q$variable\E\b/ : ()) : $flat =~ /\)\s*:\s*([\w\\|&?]+)\s*$/;
            $rest =~ s/(?<=[\w>)\x7d\]])\s*\[\s*\]//g if $hint && $hint !~ /^array$/ && ($rest !~ /^[\w\\]+(\[\])+(\s|$)/ || !$takes_types->($hint));
            $tag . $rest;
        }ge;
        $d . $head;
    }gsie'

# what blink's sniffs break: PhpUnitSetUpTearDownVisibility skips a test class
# after one where it added "protected", StaticClosure and RequireArrowFunction
# cut off a returned class, take comments, $this or the value of a "return;"
# from a closure or write an arrow function in an attribute,
# RequireAbstractOrFinal makes parents final, and AttributeAndTargetSpacing
# deletes comments. UselessIfConditionWithReturn takes "\true" for false,
# RequireConstructorPropertyPromotion reads "@var self :: A" as "@var self::A",
# PSR2 EndFileNewline hides a ";" at the end of the file from later rules, and
# NonPrintableCharacter writes "\u{a0}" into a b'string'. PSR2 UseDeclaration
# splits "use FUNCTION a, b" into "use FUNCTION a; use b".
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
    BEGIN {
        $body = qr/(?<body>\{(?:[^{}]++|(?&body))*+\})/;
        $include = qr/\b(?:include|require)(?:_once)?\b/i;
        $comment = qr{(?://|\#(?!\[))[^\n]*\n|/\*.*?\*/}s;
        $closure = qr{\bfunction\s*&?\s*\([^\{;]*}i;
    }
    s/^(\h*)(?=function\s+(?:setUp|tearDown)\b)/$1protected /gmi if (() = /\bclass\s+\w+\s+extends\b/gi) > 1;
    my %classes = map { lc $_ => 1 } /\bclass\s+(\w+)/gi;
    s/(\bextends\s+)(\\?(?:\w+\s*\\\s*)*(\w+))/$classes{lc $3} ? "$1${2}Base" : $&/gie;
    s{^(\#\[[^\n]*?)\bstatic\s+function\b[^\{\n]*$body}{$1 1}gmi;
    s{$closure$body}{$& =~ s/$include/-/gr}ge;
    s{\bfn\s*\([^;]*?=>[^;]*}{$& =~ s/$include/-/gr}gie;
    s{($closure\{)(?:\s*$comment)+(?=\s*return\b)}{$1\n}gi;
    s{($closure\{\s*return\b[^;\{\}]*;)\s*\$a = 1\s*;}{$1}gi;
    s/^(\h*\*[^\n]*)/$1 =~ s{\w\K :: (?=\w)}{::}gr/gme;
    s/\bb(?=\x27[^\x27\n]*\xc2\xa0)//gi;
    s/\breturn\s+\K\\(?=(?:true|false)\s*;)//gi;
    s{($closure\{\s*return)(\s*;)}{$1 1$2}gi;
    s{($closure\{\s*return\b(?:[^;\{\}\x27]|\x27[^\x27\n]*\x27)*+;)(?:\s*$comment)+}{$1\n}gi;
    s{($closure\{\s*)(?=return\s+new\s[^;(]*?class\b)}{$1foo(); }gi;
    s{\)\s*\??->\s*\K(?:call|bindTo)(?=\s*\()}{foo}gi;
    s{;\s*\$a = 1\s*;(?=\s*\})}{;}gi;
    s{^(\h*\#\[[^\n]*\]\h*)\n?(?:\s*$comment)+}{$1\n}gm;
    s/^(\s*use\s+)(function|const)\b/$1\L$2/gmi;
    s/\h+(;+\s*)\z/$1/'

# - DisallowShortTernaryOperator turns "A::$a ?: $b" into "A::$a ? $a : $b"
# - DisallowYodaComparison turns "a(): ?array { null === $b || c(); }" into
#   "a(): ?$b === array { null || c(); }"
# - OpeningBraceSameLine adds another " {" to a "phpcs:" comment with each pass
# - NewWithoutParentheses turns "new ($a->b())" into "new ($a->b)"
# - NullTypeHintOnLastPosition turns "null|(callable(): int)" into "callable(): int|null"
find "$1" -name '*.php' -print0 | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
    s/(?:::|[).+*\/-]|&&|\|\|)\s*\$\w+\s*\K\?:/??/g;
    s/\{\s*\K(?=null\s*===\s*\$)/\$a = /gi;
    s{^((?:\w+\h+)*(?:class|interface|trait|enum)\h+\w[^\n]*?)\h*//\h*phpcs:[^\n]*}{$1}gmi;
    s/\bnew\s*\(\$[\w>-]+\K\(\)(?=\))//gi;
    s/^\h*\/?\*[^\n]*/$& =~ s{\((\\?(?:callable|[\w\\]*Closure)(\((?:[^()]++|(?2))*+\)))\s*:(?:[^()]|(?2))*\)}{$1}gir/gme'
