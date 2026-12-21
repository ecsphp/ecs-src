//! The two rules of PHP_CodeSniffer and PHP-CS-Fixer that ECS's sets leave out:
//! EregToPreg and Squiz's FileComment.

use std::fs;
use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{EregToPreg, SquizFileCommentSniff};
use ecs_rust::stream::Stream;

fn fixed(f: impl Fn(&mut Stream) -> bool, src: &[u8]) -> (Vec<u8>, bool) {
    let mut s = Stream::from_source(src);
    let changed = f(&mut s);
    s.clear_empty_tokens();
    (s.render(), changed)
}

/// PHP-CS-Fixer's EregToPregFixerTest and blink's own cases.
#[test]
fn ereg_to_preg() {
    let cases: &[(&[u8], &[u8])] = &[
        // Fix#0
        (b"<?php $x = 1;", b"<?php $x = 1;"),
        // Fix#1
        (b"<?php $x = \"ereg\";", b"<?php $x = \"ereg\";"),
        // Fix#2
        (b"<?php $x = ereg(\"[A-Z]\".\"foo\", $m);", b"<?php $x = ereg(\"[A-Z]\".\"foo\", $m);"),
        // Fix#3
        (b"<?php $x = ereg(\"^*broken\", $m);", b"<?php $x = ereg(\"^*broken\", $m);"),
        // Fix#4
        (b"<?php $x = Foo::split(\"[A-Z]\", $m);", b"<?php $x = Foo::split(\"[A-Z]\", $m);"),
        // Fix#5
        (b"<?php $x = $foo->split(\"[A-Z]\", $m);", b"<?php $x = $foo->split(\"[A-Z]\", $m);"),
        // Fix#6
        (b"<?php $x = Foo\\split(\"[A-Z]\", $m);", b"<?php $x = Foo\\split(\"[A-Z]\", $m);"),
        // Fix#7
        (b"<?php $x = ereg('[A-Z]');", b"<?php $x = preg_match('/[A-Z]/D');"),
        // Fix#8
        (b"<?php $x = ereg('[A-Z]', $m);", b"<?php $x = preg_match('/[A-Z]/D', $m);"),
        // Fix#9
        (b"<?php $x = ereg(\"[A-Z]\", $m);", b"<?php $x = preg_match(\"/[A-Z]/D\", $m);"),
        // Fix#10
        (b"<?php $x = eregi(\"[A-Z]\", $m);", b"<?php $x = preg_match(\"/[A-Z]/Di\", $m);"),
        // Fix#11
        (b"<?php $x = ereg(\"/[AZ]\", $m);", b"<?php $x = preg_match(\"#/[AZ]#D\", $m);"),
        // Fix#12
        (b"<?php $x = ereg(\"[AZ]/\", $m);", b"<?php $x = preg_match(\"#[AZ]/#D\", $m);"),
        // Fix#13
        (b"<?php $x = ereg(\"#[A]/\", $m);", b"<?php $x = preg_match(\"!#[A]/!D\", $m);"),
        // Fix#14
        (b"<?php $x = ereg(\"##[A!]//\", $m);", b"<?php $x = preg_match(\"!##[A\\!]//!D\", $m);"),
        // Fix#15
        (b"<?php $x = ereg(\"##[A!!]//\", $m);", b"<?php $x = preg_match(\"/##[A!!]\\/\\//D\", $m);"),
        // Fix#16
        (b"<?php $x = ereg(\"##[A!!]///\", $m);", b"<?php $x = preg_match(\"#\\#\\#[A!!]///#D\", $m);"),
        // Fix#17
        (b"<?php $x = ereg_replace(\"[A-Z]\", \"\", $m);", b"<?php $x = preg_replace(\"/[A-Z]/D\", \"\", $m);"),
        // Fix#18
        (b"<?php $x = eregi_replace(\"[A-Z]\", \"\", $m);", b"<?php $x = preg_replace(\"/[A-Z]/Di\", \"\", $m);"),
        // Fix#19
        (b"<?php $x = split(\"[A-Z]\", $m);", b"<?php $x = preg_split(\"/[A-Z]/D\", $m);"),
        // Fix#20
        (b"<?php $x = spliti(\"[A-Z]\", $m);", b"<?php $x = preg_split(\"/[A-Z]/Di\", $m);"),
        // binary lowercase
        (b"<?php $x = spliti(b\"[A-Z]\", $m);", b"<?php $x = preg_split(b\"/[A-Z]/Di\", $m);"),
        // binary uppercase
        (b"<?php $x = spliti(B\"[A-Z]\", $m);", b"<?php $x = preg_split(B\"/[A-Z]/Di\", $m);"),
        // Fix81#23
        (b"<?php $x = spliti(...);", b"<?php $x = spliti(...);"),
        // extra #1
        (b"<?php\nnamespace Acme;\n\nuse function Other\\split;\n\n$parts = split(',', $csv);", b"<?php\nnamespace Acme;\n\nuse function Other\\split;\n\n$parts = split(',', $csv);"),
        // extra #2
        (b"<?php\nnamespace Acme;\n\n$parts = split(',', $csv);\n$parts = \\split(',', $csv);\n$ok = ereg('^[a-z]+$', $name);\n$ok = ereg('(a|b', $name);\n$ok = ereg('[z-a]', $name);\n$ok = ereg('a**', $name);\n$ok = ereg('$*', $name);\n$ok = ereg('x{2,3}y{2}', $name);\n$ok = ereg('(?=a)b', $name);\n$ok = ereg('\\\\d+', $name);\n$ok = ereg('\\d+', $name);\n$ok = ereg(\"\\\\.\", $name);\n$ok = ereg('[[:alpha:]]', $name);\n$ok = ereg('[]a]', $name);\n$ok = ereg('', $name);\n$ok = ereg('a\\\\', $name);\n$ok = ereg($pattern, $name);\n$ok = ereg(\"a$b\", $name);", b"<?php\nnamespace Acme;\n\n$parts = preg_split('/,/D', $csv);\n$parts = \\preg_split('/,/D', $csv);\n$ok = preg_match('/^[a-z]+$/D', $name);\n$ok = ereg('(a|b', $name);\n$ok = ereg('[z-a]', $name);\n$ok = ereg('a**', $name);\n$ok = ereg('$*', $name);\n$ok = preg_match('/x{2,3}y{2}/D', $name);\n$ok = preg_match('/(?=a)b/D', $name);\n$ok = preg_match('/\\\\d+/D', $name);\n$ok = preg_match('/\\d+/D', $name);\n$ok = preg_match(\"/\\\\./D\", $name);\n$ok = preg_match('/[[:alpha:]]/D', $name);\n$ok = preg_match('/[]a]/D', $name);\n$ok = preg_match('//D', $name);\n$ok = preg_match('/a\\\\/D', $name);\n$ok = ereg($pattern, $name);\n$ok = ereg(\"a$b\", $name);"),
        // pcre invalid
        (b"<?php\n$a = ereg('\\1', $s);\n$a = ereg('(a)\\2', $s);\n$a = ereg('\\8', $s);\n$a = ereg('[\\d-z]', $s);\n$a = ereg('[\\w-.]', $s);\n$a = ereg('(?<!a+)b', $s);\n$a = ereg('(?<=a*)b', $s);\n$a = ereg('[[=a=]]', $s);\n$a = ereg('[[.a.]]', $s);\n$a = ereg('(?<1a>x)', $s);\n$a = ereg('[:alpha:]', $s);\n$a = ereg('a{65536}', $s);\n$a = ereg('[a-\\]]', $s);\n$a = ereg('(?:(?:a?){1,20}){1,20}\\b', $s);\n$a = ereg('(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?!)', $s);", b"<?php\n$a = ereg('\\1', $s);\n$a = ereg('(a)\\2', $s);\n$a = ereg('\\8', $s);\n$a = ereg('[\\d-z]', $s);\n$a = ereg('[\\w-.]', $s);\n$a = ereg('(?<!a+)b', $s);\n$a = ereg('(?<=a*)b', $s);\n$a = ereg('[[=a=]]', $s);\n$a = ereg('[[.a.]]', $s);\n$a = ereg('(?<1a>x)', $s);\n$a = ereg('[:alpha:]', $s);\n$a = ereg('a{65536}', $s);\n$a = ereg('[a-\\]]', $s);\n$a = ereg('(?:(?:a?){1,20}){1,20}\\b', $s);\n$a = ereg('(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?:|)(?!)', $s);"),
        // pcre valid
        (b"<?php\n$a = ereg('a{1001}', $s);\n$a = ereg('a{2000}', $s);\n$a = ereg('[\\b]', $s);\n$a = ereg('(?<=a)b', $s);\n$a = ereg('(?i)a', $s);\n$a = ereg('(a)\\1', $s);\n$a = ereg('(?>a|b)+[[:^digit:]]\\x41', $s);\n$a = ereg('(?:|)(?:|)(?:|)(?:|)(?!)', $s);\n$a = ereg('[[:alpha:]-]', $s);\n$a = ereg('(?i:a)(?-i)b', $s);\n$a = ereg('(?<!\\d{2}|x)y', $s);\n$a = ereg('^[^.[]+', $s);", b"<?php\n$a = preg_match('/a{1001}/D', $s);\n$a = preg_match('/a{2000}/D', $s);\n$a = preg_match('/[\\b]/D', $s);\n$a = preg_match('/(?<=a)b/D', $s);\n$a = preg_match('/(?i)a/D', $s);\n$a = preg_match('/(a)\\1/D', $s);\n$a = preg_match('/(?>a|b)+[[:^digit:]]\\x41/D', $s);\n$a = preg_match('/(?:|)(?:|)(?:|)(?:|)(?!)/D', $s);\n$a = preg_match('/[[:alpha:]-]/D', $s);\n$a = preg_match('/(?i:a)(?-i)b/D', $s);\n$a = preg_match('/(?<!\\d{2}|x)y/D', $s);\n$a = preg_match('/^[^.[]+/D', $s);"),
        // latin-1 bytes
        (b"<?php $a = ereg('\xe9t\xe9', $s);", b"<?php $a = preg_match('/\xe9t\xe9/D', $s);"),
    ];
    for &(src, want) in cases {
        let (got, changed) = fixed(|s| EregToPreg.fix(s), src);
        assert_eq!(String::from_utf8_lossy(&got), String::from_utf8_lossy(want));
        assert_eq!(changed, src != want);
    }
}

/// PHP_CodeSniffer's own test files: each fixes to its .fixed file, or stays as
/// it is without one. ECS generated them in 2026.
#[test]
fn squiz_file_comment_fixtures() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../blink/internal/fixer/rules/testdata/phpcs/Squiz/Commenting");
    for n in 1..=10 {
        let input = dir.join(format!("FileCommentUnitTest.{n}.inc"));
        let src = fs::read(&input).unwrap();
        let want = fs::read(input.with_extension("inc.fixed")).unwrap_or_else(|_| src.clone());
        let (got, changed) = fixed(|s| SquizFileCommentSniff.fix_in_year(s, 2026), &src);
        assert_eq!(
            String::from_utf8_lossy(&got),
            String::from_utf8_lossy(&want),
            "{n}"
        );
        assert_eq!(changed, src != want, "{n}");
    }
}

#[test]
fn squiz_file_comment() {
    let f = |src: &str| {
        let (got, _) = fixed(
            |s| SquizFileCommentSniff.fix_in_year(s, 2026),
            src.as_bytes(),
        );
        String::from_utf8(got).unwrap()
    };
    assert_eq!(
        f(
            "<?php\n/**\n * @author  Me\n * @copyright 2010-2014 Me\n * @copyright Me\n */\n\n$a = 1;\n"
        ),
        "<?php\n/**\n * @author  Squiz Pty Ltd <products@squiz.net>\n * @copyright 2010-2014 Squiz Pty Ltd (ABN 77 084 670 600)\n * @copyright 2026 Squiz Pty Ltd (ABN 77 084 670 600)\n */\n\n$a = 1;\n",
    );
    let class = "<?php\n/**\n * @author Me\n */\n#[A]\nfinal class A {}\n";
    assert_eq!(f(class), class);
    let crlf = "<?php\r\n/**\r\n * @author Me\r\n */\r\n$a = 1;\r\n";
    assert_eq!(
        f(crlf),
        "<?php\r\n/**\r\n * @author Squiz Pty Ltd <products@squiz.net>\r\n */\r\n$a = 1;\r\n",
    );
}
