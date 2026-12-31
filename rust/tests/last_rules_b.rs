//! GeneralAttributeRemove, HeaderComment and GeneralPhpdocTagRename with options;
//! the expected code comes from blink.

use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;

fn fix(class: &str, config: &str, code: &str) -> String {
    let json = format!(
        r#"{{"rules": [{{"class": {}, "config": {config}}}]}}"#,
        json_string(class)
    );
    let config = read(&json).unwrap();
    assert!(config.ignored_options.is_empty());
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &config.fixers {
        fixer.fix(&mut s);
        s.clear_empty_tokens();
    }
    String::from_utf8(s.render()).unwrap()
}

fn json_string(v: &str) -> String {
    format!("\"{}\"", v.replace('\\', "\\\\"))
}

#[test]
fn attribute_remove_explicit_in_namespace() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer",
            "{\"attributes\": [\"A\\\\B\\\\Bar\", \"Test\\\\A\\\\B\\\\Quux\"]}",
            "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[Foo(4, 'baz qux')]\n            #[BarAlias(3)]\n            #[AB\\Baz(prop: 'baz')]\n            #[\\A\\B\\Qux()]\n            #[A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar')]\n            #[Corge]\n            function f() {}\n            ",
        ),
        "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[Foo(4, 'baz qux')]\n            #[AB\\Baz(prop: 'baz')]\n            #[\\A\\B\\Qux()]\n            #[Corge]\n            function f() {}\n            "
    );
}

#[test]
fn attribute_remove_explicit_in_global_namespace() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer",
            "{\"attributes\": [\"\\\\A\\\\B\\\\Qux\", \"\\\\Corge\", \"A\\\\B\\\\Bar\"]}",
            "<?php\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar')]\n            #[BarAlias(3)]\n            #[AB\\Baz(prop: 'baz')]\n            #[Foo(4, 'baz qux')]\n            #[\\A\\B\\Qux()]\n            #[Corge]\n            function f() {}\n            ",
        ),
        "<?php\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar')]\n            #[AB\\Baz(prop: 'baz')]\n            #[Foo(4, 'baz qux')]\n            function f() {}\n            "
    );
}

#[test]
fn attribute_remove_multiple_namespaces() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer",
            "{\"attributes\": [\"A\\\\B\\\\Bar\", \"Test\\\\AB\\\\Baz\", \"A\\\\B\\\\Quux\", \"A\\\\B\\\\Baz\", \"A\\\\B\\\\Foo\", \"\\\\AB\\\\Baz\"]}",
            "<?php\n            namespace Test\n            {\n                use A\\B\\Foo;\n                use A\\B\\Bar as BarAlias;\n\n                #[AB\\Baz(prop: 'baz')]\n                #[Foo(4, 'baz qux')]\n                #[BarAlias(3)]\n                function f() {}\n            }\n\n            namespace Test2\n            {\n                use A\\B\\Bar as BarAlias;\n                use A\\B as AB;\n\n                #[BarAlias(3)]\n                #[AB\\Baz(prop: 'baz')]\n                #[\\A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar')]\n                function f() {}\n            }\n\n            namespace Test\n            {\n                use A\\B\\Foo;\n                use A\\B\\Bar as BarAlias2;\n\n                #[AB\\Baz(prop: 'baz')]\n                #[Foo(4, 'baz qux')]\n                #[BarAlias2(3)]\n                function f2() {}\n            }\n\n            namespace\n            {\n                use A\\B\\Foo;\n                use A\\B\\Bar as BarAlias3;\n\n                #[AB\\Baz(prop: 'baz')]\n                #[Foo(4, 'baz qux')]\n                #[BarAlias3(3)]\n                function f() {}\n            }\n            ",
        ),
        "<?php\n            namespace Test\n            {\n                use A\\B\\Foo;\n                use A\\B\\Bar as BarAlias;\n\n                function f() {}\n            }\n\n            namespace Test2\n            {\n                use A\\B\\Bar as BarAlias;\n                use A\\B as AB;\n\n                #[\\A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar')]\n                function f() {}\n            }\n\n            namespace Test\n            {\n                use A\\B\\Foo;\n                use A\\B\\Bar as BarAlias2;\n\n                function f2() {}\n            }\n\n            namespace\n            {\n                use A\\B\\Foo;\n                use A\\B\\Bar as BarAlias3;\n\n                function f() {}\n            }\n            "
    );
}

#[test]
fn attribute_remove_with_whitespaces() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer",
            "{\"attributes\": [\"A\\\\B\\\\Foo\", \"Test\\\\A\\\\B\\\\Quux\", \"A\\\\B\\\\Baz\"]}",
            "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[   AB\\Baz   (prop: 'baz')   ]\n            #[   A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar')   ]\n            #[   \\A\\B\\Qux()   ]\n            #[   BarAlias   (3)   ]\n            #[   Corge   ]\n            #[   Foo   (4, 'baz qux')   ]\n            function f() {}\n            ",
        ),
        "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[   \\A\\B\\Qux()   ]\n            #[   BarAlias   (3)   ]\n            #[   Corge   ]\n            function f() {}\n            "
    );
}

#[test]
fn attribute_remove_with_docblock() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer",
            "{\"attributes\": [\"Test\\\\Corge\", \"\\\\A\\\\B\\\\Qux\"]}",
            "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            /**\n             * Start docblock\n             */\n            /**\n             * AB\\Baz docblock\n             */\n            #[AB\\Baz(prop: 'baz')]\n            #[A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar')]\n            #[\\A\\B\\Qux()]\n            #[BarAlias(3)]\n            /**\n             * Corge docblock\n             */\n            #[Corge]\n            #[Foo(4, 'baz qux')]\n            /**\n             * End docblock\n             */\n            class X\n            {}\n\n            function f2(/** Start docblock */#[Foo(4, 'baz qux')] #[BarAlias(3)] #[\\A\\B\\Qux()] /** Corge docblock */#[Corge] /** End docblock */string $param) {}\n            ",
        ),
        "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            /**\n             * Start docblock\n             */\n            /**\n             * AB\\Baz docblock\n             */\n            #[AB\\Baz(prop: 'baz')]\n            #[A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar')]\n            #[BarAlias(3)]\n            #[Foo(4, 'baz qux')]\n            /**\n             * End docblock\n             */\n            class X\n            {}\n\n            function f2(/** Start docblock */#[Foo(4, 'baz qux')] #[BarAlias(3)] /** End docblock */string $param) {}\n            "
    );
}

#[test]
fn attribute_remove_with_comments() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer",
            "{\"attributes\": [\"Test\\\\A\\\\B\\\\Quux\", \"A\\\\B\\\\Bar\", \"Test\\\\Corge\", \"A\\\\B\\\\Baz\", \"A\\\\B\\\\Foo\", \"\\\\A\\\\B\\\\Qux\"]}",
            "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[/* comment */A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar') /* comment */]\n            #[ /* comment */ BarAlias/* comment */(3)/* comment */]\n            #[/* comment */ Corge/* comment */]\n            #[/* comment */AB\\Baz /* comment */ (prop: 'baz') /* comment */ ]\n            #[/* comment */Foo/* comment */(4, 'baz qux') /* comment */ ]\n            #[   /* comment */   \\A\\B\\Qux()/* comment */]\n            function f() {}\n            ",
        ),
        "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            function f() {}\n            "
    );
}

#[test]
fn attribute_remove_with_multiple_attributes() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer",
            "{\"attributes\": [\"A\\\\B\\\\Foo\", \"\\\\A\\\\B\\\\Qux\"]}",
            "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[\n                AB\\Baz(prop: 'baz'),\n                A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar'),\n                \\A\\B\\Qux(),\n                BarAlias(3),\n                Corge,\n                Foo(4, 'baz qux'),\n            ]\n            class X\n            {\n                #[ AB\\Baz(prop: 'baz'), A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar'), \\A\\B\\Qux(), BarAlias(3), Corge,Foo(4, 'baz qux')]\n                public function y() {}\n            }\n            ",
        ),
        "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[\n                AB\\Baz(prop: 'baz'),\n                A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar'),\n                BarAlias(3),\n                Corge\n            ]\n            class X\n            {\n                #[ AB\\Baz(prop: 'baz'), A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar'), BarAlias(3), Corge]\n                public function y() {}\n            }\n            "
    );
}

#[test]
fn attribute_remove_multiline_with_no_trailing_comma() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer",
            "{\"attributes\": [\"A\\\\B\\\\Foo\", \"\\\\A\\\\B\\\\Qux\", \"A\\\\B\\\\Baz\", \"Test\\\\A\\\\B\\\\Quux\", \"A\\\\B\\\\Bar\", \"Test\\\\Corge\"]}",
            "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[\n                AB\\Baz(prop: 'baz'),\n                A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar'),\n                \\A\\B\\Qux(),\n                BarAlias(3),\n                Corge,\n                Foo(4, 'baz qux')\n            ]\n            class X\n            {}\n            ",
        ),
        "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            class X\n            {}\n            "
    );
}

#[test]
fn attribute_remove_multiple_with_comments() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer",
            "{\"attributes\": [\"A\\\\B\\\\Foo\", \"Test\\\\Corge\"]}",
            "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[\n                /*\n                 * AB\\Baz comment\n                 */\n                AB\\Baz(prop: 'baz'),\n                A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar'),\n                \\A\\B\\Qux(),\n                BarAlias(3),\n                /*\n                 * Corge comment\n                 */\n                Corge,\n                /**\n                 * Foo docblock\n                 */\n                Foo(4, 'baz qux'),\n            ]\n            class X\n            {\n                #[ /* AB\\Baz comment */AB\\Baz(prop: 'baz'), A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar'), \\A\\B\\Qux(), BarAlias(3), /* Corge comment */Corge,/** Foo docblock */Foo(4, 'baz qux')]\n                public function y() {}\n            }\n            ",
        ),
        "<?php\n            namespace Test;\n\n            use A\\B\\Foo;\n            use A\\B\\Bar as BarAlias;\n            use A\\B as AB;\n\n            #[\n                /*\n                 * AB\\Baz comment\n                 */\n                AB\\Baz(prop: 'baz'),\n                A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar'),\n                \\A\\B\\Qux(),\n                BarAlias(3)\n            ]\n            class X\n            {\n                #[ /* AB\\Baz comment */AB\\Baz(prop: 'baz'), A\\B\\Quux(prop1: [1, 2, 4], prop2: true, prop3: 'foo bar'), \\A\\B\\Qux(), BarAlias(3)]\n                public function y() {}\n            }\n            "
    );
}

#[test]
fn header_comment_insert_after_declare() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Made with love.\"}",
            "<?php\ndeclare(strict_types=1);\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n\n/*\n * Made with love.\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_insert_after_declare_with_no_whitespace() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"tmp\", \"location\": \"after_declare_strict\"}",
            "<?php\ndeclare(strict_types=1);namespace A\\B;\n\necho 1;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n\n/*\n * tmp\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_after_open() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Made with love.\", \"location\": \"after_open\"}",
            "<?php\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\n\n/*\n * Made with love.\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_after_open_skips_the_declare() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Made with love.\", \"location\": \"after_open\"}",
            "<?php\ndeclare(strict_types=1);\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\n\n/*\n * Made with love.\n */\n\ndeclare(strict_types=1);\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_phpdoc_with_separate_bottom() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"tmp\", \"comment_type\": \"PHPDoc\", \"location\": \"after_declare_strict\", \"separate\": \"bottom\"}",
            "<?php\ndeclare(strict_types=1);\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n/**\n * tmp\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_separate_none() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"tmp\", \"separate\": \"none\"}",
            "<?php\ndeclare(strict_types=1);\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n/*\n * tmp\n */\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_separate_top() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"tmp\", \"separate\": \"top\"}",
            "<?php\ndeclare(strict_types=1);\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n\n/*\n * tmp\n */\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_replace_existing_header() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"new\"}",
            "<?php\ndeclare(strict_types=1);\n/*\n * old\n */\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n\n/*\n * new\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_already_correct_is_a_no_op() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Made with love.\"}",
            "<?php\ndeclare(strict_types=1);\n\n/*\n * Made with love.\n */\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n\n/*\n * Made with love.\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_multiline_header() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"line one\\nline two\"}",
            "<?php\ndeclare(strict_types=1);\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n\n/*\n * line one\n * line two\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_no_declare_inserts_after_open() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"tmp\"}",
            "<?php\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\n\n/*\n * tmp\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_relocate_header_from_open_to_declare() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"tmp\", \"location\": \"after_declare_strict\"}",
            "<?php\n\n/*\n * tmp\n */\n\ndeclare(strict_types=1);\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\n\n\ndeclare(strict_types=1);\n\n/*\n * tmp\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_separate_bottom_phpdoc_after_open() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Made with love.\", \"comment_type\": \"PHPDoc\", \"location\": \"after_open\", \"separate\": \"bottom\"}",
            "<?php\n\nnamespace A\\B;\n\necho 1;\n",
        ),
        "<?php\n/**\n * Made with love.\n */\n\nnamespace A\\B;\n\necho 1;\n"
    );
}

#[test]
fn header_comment_terminator_in_the_header() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"bad */ header\"}",
            "<?php\ndeclare(strict_types=1);\n\nnamespace A\\B;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n\nnamespace A\\B;\n"
    );
}

#[test]
fn header_comment_replaces_an_old_header() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"New\"}",
            "<?php\n\n/*\n * Old\n */\n\ndeclare(strict_types=1);\n\nnamespace A;\n",
        ),
        "<?php\n\n/*\n * Old\n */\n\ndeclare(strict_types=1);\n\n/*\n * New\n */\n\nnamespace A;\n"
    );
}

#[test]
fn header_comment_moves_the_header_after_declare() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Hello\"}",
            "<?php\n/*\n * Hello\n */\ndeclare(strict_types=1);\nnamespace A;\n",
        ),
        "<?php\ndeclare(strict_types=1);\n\n/*\n * Hello\n */\n\nnamespace A;\n"
    );
}

#[test]
fn header_comment_keeps_a_class_doc_comment() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Hello\", \"comment_type\": \"PHPDoc\"}",
            "<?php\n/**\n * A class.\n */\nclass A {}\n",
        ),
        "<?php\n\n/**\n * Hello\n */\n\n/**\n * A class.\n */\nclass A {}\n"
    );
}

#[test]
fn header_comment_inline_html_first() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Hello\"}",
            "#!/usr/bin/env php\n<?php\necho 1;\n",
        ),
        "#!/usr/bin/env php\n<?php\n\n/*\n * Hello\n */\n\necho 1;\n"
    );
}

#[test]
fn header_comment_short_echo_tag() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Hello\"}",
            "<?= 1 ?>\n",
        ),
        "<?= 1 ?>\n"
    );
}

#[test]
fn header_comment_only_the_open_tag() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Hello\", \"separate\": \"none\"}",
            "<?php",
        ),
        "<?php\n/*\n * Hello\n */\n"
    );
}

#[test]
fn header_comment_crlf_and_many_blank_lines() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer",
            "{\"header\": \"Hi\", \"separate\": \"top\"}",
            "<?php\r\n/*\r\n * Old\r\n */\r\n\r\n\r\n$a = 1;\r\n",
        ),
        "<?php\r\n\n/*\n * Hi\n */\r\n$a = 1;\r\n"
    );
}

#[test]
fn tag_rename_no_options() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{}",
            "<?php\n/**\n * @inheritDocs\n * {@inheritDocs}\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @inheritDocs\n * {@inheritDocs}\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_case_insensitive() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"inheritDocs\": \"inheritDoc\"}}",
            "<?php\n/**\n * @inheritdocs\n * {@INHERITDOCS}\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @inheritDoc\n * {@inheritDoc}\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_whole_tags_only() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"inheritDocs\": \"inheritDoc\"}}",
            "<?php\n/**\n * @inheritDocsFoo\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @inheritDocsFoo\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_case_sensitive() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"inheritDocs\": \"inheritDoc\"}, \"case_sensitive\": true}",
            "<?php\n/**\n * @inheritdocs\n * @inheritDocs\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @inheritdocs\n * @inheritDoc\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_no_inline() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"inheritDocs\": \"inheritDoc\"}, \"fix_inline\": false}",
            "<?php\n/**\n * @inheritDocs\n * {@inheritDocs}\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @inheritDoc\n * {@inheritDocs}\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_no_annotation() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"inheritDocs\": \"inheritDoc\"}, \"fix_annotation\": false}",
            "<?php\n/**\n * @inheritDocs\n * {@inheritDocs}\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @inheritDocs\n * {@inheritDoc}\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_quotes() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"inheritDocs\": \"inheritDoc\"}}",
            "<?php\n/**\n * Don't use @inheritDocs, it's gone.\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * Don't use @inheritDocs, it's gone.\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_first_key_wins() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"foo-bar\": \"qux\", \"foo\": \"baz\"}}",
            "<?php\n/**\n * @foo-bar\n * @foo\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @qux\n * @baz\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_shorter_key_first() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"foo\": \"baz\", \"foo-bar\": \"qux\"}}",
            "<?php\n/**\n * @foo-bar\n * @foo\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @baz-bar\n * @baz\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_lowercased_key_keeps_its_place() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"Foo-Bar\": \"qux\", \"foo\": \"baz\", \"foo-bar\": \"qux\"}}",
            "<?php\n/**\n * @foo-bar\n * @foo\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @qux\n * @baz\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_target_with_a_newline() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"inheritDocs\": \"inheritDoc\\n\"}}",
            "<?php\n/**\n * @inheritDocs\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @inheritDoc\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_unicode_word_boundary() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"inheritDocs\": \"inheritDoc\"}}",
            "<?php\n/**\n * @inheritDocs\u{e9}\n * @inheritDocs\u{a0}x\n * {@inheritDocs\u{e9}}\n * @inheritDocs\u{301}\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @inheritDocs\u{e9}\n * @inheritDoc\u{a0}x\n * {@inheritDocs\u{e9}}\n * @inheritDocs\u{301}\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_chain() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"a\": \"b\", \"b\": \"c\"}}",
            "<?php\n/**\n * @a\n */\nfunction f() {}",
        ),
        "<?php\n/**\n * @a\n */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_two_targets_for_one_tag() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"Param\": \"x\", \"PARAM\": \"y\"}}",
            "<?php\n/** @param */\nfunction f() {}",
        ),
        "<?php\n/** @param */\nfunction f() {}"
    );
}

#[test]
fn tag_rename_two_words() {
    assert_eq!(
        fix(
            r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocTagRenameFixer",
            "{\"replacements\": {\"param\": \"two words\"}}",
            "<?php\n/** @param */\nfunction f() {}",
        ),
        "<?php\n/** @param */\nfunction f() {}"
    );
}
