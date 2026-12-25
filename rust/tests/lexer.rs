//! Port of blink's internal/lexer tests: the same cases must lex the same way.

use ecs_rust::lexer::lex;
use ecs_rust::token::{Kind, Part, Token};

fn toks(src: &str) -> Vec<Token> {
    lex(src.as_bytes())
}

fn v(t: &Token) -> &str {
    std::str::from_utf8(&t.value).unwrap()
}

#[test]
fn lossless() {
    let cases = [
        "",
        "<?php $x = 1;\n",
        "plain html only",
        "<html><?php echo $a ; ?><div>after</div>",
        "<?php\n// line comment\n$foo = 'bar';\n/** doc */\nfunction f() {}\n",
        "<?php $s = \"a ; b\"; $t = 'c ; d';\n",
        "text <?= $v ?> more",
    ];
    for src in cases {
        let got: Vec<u8> = toks(src).iter().flat_map(|t| t.value.to_vec()).collect();
        assert_eq!(got, src.as_bytes(), "not lossless: {src:?}");
    }
}

#[test]
fn lossless_on_invalid_utf8() {
    let src = b"<?php $a = '\xe9t\xe9'; // \xff\n";
    let got: Vec<u8> = lex(src).iter().flat_map(|t| t.value.to_vec()).collect();
    assert_eq!(got, src);
}

#[test]
fn classifies() {
    let kinds: Vec<Kind> = toks("<?php $x = 1;").iter().map(|t| t.kind).collect();
    use Kind::*;
    assert_eq!(
        kinds,
        [
            OpenTag, Whitespace, Variable, Whitespace, Punct, Whitespace, Number, Punct
        ]
    );
}

#[test]
fn doc_comment_vs_comment() {
    let kinds: Vec<Kind> = toks("<?php /** doc */ /* plain */ /**/")
        .iter()
        .map(|t| t.kind)
        .filter(|k| matches!(k, Kind::DocComment | Kind::Comment))
        .collect();
    assert_eq!(kinds, [Kind::DocComment, Kind::Comment, Kind::Comment]);
}

#[test]
fn nowdoc_and_plain_heredoc_are_one_token() {
    let cases = [
        "<?php $x = <<<EOT\nbody without interpolation, \\$a\nEOT;\n",
        "<?php $x = <<<'EOT'\nraw $a<$b {$c}\nEOT;\n",
        "<?php $x = <<<EOT\n    indented close is allowed\n    EOT;\n",
    ];
    for src in cases {
        let t = &toks(src)[6];
        assert!(
            t.kind == Kind::String
                && t.part == Part::Whole
                && v(t).starts_with("<<<")
                && v(t).ends_with("EOT"),
            "{src:?}: token 6 is {:?} {:?}",
            t.kind,
            v(t)
        );
    }
}

#[test]
fn multiline_attribute_with_nowdoc() {
    let src = "<?php\n#[Deprecated(message: <<<'TXT'\nprose e.g. with. dots\nTXT)]\nclass A {}";
    let ts = toks(src);
    assert!(ts.iter().any(|t| t.kind == Kind::AttributeStart));
    assert!(
        ts.iter()
            .any(|t| t.kind == Kind::String && v(t).contains("prose e.g. with. dots"))
    );
    let got: Vec<u8> = ts.iter().flat_map(|t| t.value.to_vec()).collect();
    assert_eq!(got, src.as_bytes());
}

#[test]
fn attribute_is_native() {
    let ts = toks("<?php #[Route('/x', methods: ['GET'])]\nclass C {}");
    let start = ts
        .iter()
        .position(|t| t.kind == Kind::AttributeStart)
        .unwrap();
    let end = ts
        .iter()
        .position(|t| t.kind == Kind::AttributeEnd)
        .unwrap();
    assert!(end > start);
    assert_eq!(v(&ts[start]), "#[");
    assert_eq!(v(&ts[end]), "]");
    let kind_of = |s: &str| ts.iter().rev().find(|t| v(t) == s).unwrap().kind;
    assert_eq!(kind_of("Route"), Kind::Ident);
    assert_eq!(kind_of("methods"), Kind::Ident);
    assert_eq!(kind_of("["), Kind::Punct);
}

#[test]
fn keywords_vs_ident() {
    let ts = toks("<?php function foo() { return bar; }");
    let kind_of = |s: &str| ts.iter().find(|t| v(t) == s).unwrap().kind;
    assert_eq!(kind_of("function"), Kind::Keyword);
    assert_eq!(kind_of("return"), Kind::Keyword);
    assert_eq!(kind_of("foo"), Kind::Ident);
    assert_eq!(kind_of("bar"), Kind::Ident);
}

#[test]
fn keyword_like_namespace_segment_and_property_are_ident() {
    for (src, word) in [
        (r"<?php use App\Enum\Action;", "Enum"),
        ("<?php $this->list;", "list"),
    ] {
        for t in toks(src).iter().filter(|t| v(t) == word) {
            assert_eq!(t.kind, Kind::Ident, "{word} in {src}");
        }
    }
}

#[test]
fn multi_char_operators() {
    let cases = [
        ("<?php $a === $b;", "==="),
        ("<?php $a=>$b;", "=>"),
        ("<?php $a->b;", "->"),
        ("<?php A::B;", "::"),
        ("<?php $a ?? $b;", "??"),
        ("<?php $a <=> $b;", "<=>"),
        ("<?php $a ??= $b;", "??="),
        ("<?php $a |> f(...);", "|>"),
    ];
    for (src, op) in cases {
        assert!(
            toks(src)
                .iter()
                .any(|t| t.kind == Kind::Punct && v(t) == op),
            "{op} in {src}"
        );
    }
}

#[test]
fn asymmetric_visibility_is_one_keyword() {
    let cases = [
        (
            "<?php class A { public private(set) int $a; }",
            "private(set)",
        ),
        (
            "<?php class A { public function __construct(protected(set) $a) {} }",
            "protected(set)",
        ),
        ("<?php class A { PUBLIC(Set) int $a; }", "PUBLIC(Set)"),
    ];
    for (src, want) in cases {
        assert!(
            toks(src)
                .iter()
                .any(|t| v(t) == want && t.kind == Kind::Keyword),
            "{want} in {src}"
        );
    }
    for src in [
        "<?php private (set);",
        "<?php $o->private(set);",
        "<?php private(settings);",
    ] {
        for t in toks(src) {
            assert!(
                !v(&t).contains('(') || t.kind == Kind::Punct,
                "{:?} lexed as {:?} in {src}",
                v(&t),
                t.kind
            );
        }
    }
}

#[test]
fn reserved_word_in_name_position_is_ident() {
    use Kind::{Ident, Keyword};
    let cases = [
        ("<?php enum E: string { case Else = 'e'; }", "Else", Ident),
        ("<?php enum E { case Default; }", "Default", Ident),
        ("<?php enum E { case List /* c */ = 'l'; }", "List", Ident),
        ("<?php switch ($a) { case static::X: }", "static", Keyword),
        ("<?php switch ($a) { case new A(): }", "new", Keyword),
        ("<?php f(else: 0);", "else", Ident),
        ("<?php f($a, array : 1);", "array", Ident),
        (
            "<?php #[A(class: B::class)] function f() {}",
            "class",
            Ident,
        ),
        ("<?php f(static::X);", "static", Keyword),
        ("<?php if ($a): else: endif;", "else", Keyword),
        ("<?php enum Suit: string {}", "enum", Keyword),
        ("<?php enum /* c */ Suit {}", "enum", Keyword),
        ("<?php $a = Enum::from(1);", "Enum", Ident),
        ("<?php $a = new Enum($b);", "Enum", Ident),
        ("<?php class enum extends B {}", "enum", Ident),
        ("<?php class A { const A = 1, NEW = 2; }", "NEW", Ident),
        (
            "<?php class A { const string DEFAULT = 'x'; }",
            "DEFAULT",
            Ident,
        ),
        ("<?php class A { const int|string AS = 1; }", "AS", Ident),
        ("<?php class A { const array LIST = []; }", "array", Keyword),
        ("<?php class A { const array LIST = []; }", "LIST", Ident),
        (
            "<?php class A { const PUBLIC = B::PUBLIC; }",
            "PUBLIC",
            Keyword,
        ),
        (
            "<?php class A { const PUBLIC = B::public; }",
            "PUBLIC",
            Ident,
        ),
        ("<?php class A { const NEW = 1, X = B::NEW; }", "X", Ident),
        (
            "<?php enum E { case Default = B::Default; }",
            "Default",
            Ident,
        ),
        (
            "<?php class C { use T { foo as protected list; } }",
            "list",
            Ident,
        ),
        (
            "<?php class C { use T { foo as final static; } }",
            "static",
            Ident,
        ),
        ("<?php class C { use T { foo as new; } }", "new", Ident),
        (
            "<?php class C { use T { foo as protected; } }",
            "protected",
            Keyword,
        ),
        (
            "<?php class C { use T { list as protected; } }",
            "list",
            Ident,
        ),
        (
            "<?php class C { use T { and as protected or; } }",
            "and",
            Ident,
        ),
        ("<?php foreach ($a as list($b)) {}", "list", Keyword),
        ("<?php class C { public function &and() {} }", "and", Ident),
        ("<?php $f = function &() use ($list) {};", "use", Keyword),
        ("<?php $a = readonly('x');", "readonly", Ident),
        (
            "<?php class A { readonly (A&B)|C $x; }",
            "readonly",
            Keyword,
        ),
        (
            "<?php class A { public function __construct(readonly int $a) {} }",
            "readonly",
            Keyword,
        ),
    ];
    for (src, word, want) in cases {
        let t = toks(src)
            .into_iter()
            .find(|t| v(t) == word && matches!(t.kind, Ident | Keyword))
            .unwrap_or_else(|| panic!("{word} not found in {src}"));
        assert_eq!(t.kind, want, "{word} in {src}");
    }
}

#[test]
fn every_reserved_word_is_ident_as_name() {
    let words = "abstract and array as break callable case catch class clone
        const continue declare default die do echo else elseif empty enddeclare endfor
        endforeach endif endswitch endwhile enum eval exit extends final finally fn for
        foreach function global goto if implements include include_once instanceof
        insteadof interface isset list match namespace new or print private protected
        public readonly require require_once return static switch throw trait try unset
        use var while xor yield
        __class__ __dir__ __file__ __function__ __line__ __method__ __namespace__
        __property__ __trait__";
    let templates = [
        "<?php enum E: string { case W = 'x'; }",
        "<?php enum E { case W; }",
        "<?php enum E { case A; case W; case B; }",
        "<?php class A { const W = 1; }",
        "<?php class A { const int W = 1; }",
        "<?php class A { const X = 1, W = 2; }",
        "<?php $a = E::W;",
        "<?php $a = E::W->value;",
        "<?php class A { public function W() {} }",
        "<?php f(W: 1);",
        "<?php $a->W();",
        "<?php $a?->W;",
        "<?php class A { use T { W as g; } }",
    ];
    let keywords = [
        "enum", "case", "class", "const", "public", "function", "use", "as",
    ];
    for word in words.split_whitespace() {
        let capitalized = word[..1].to_uppercase() + &word[1..];
        for name in [word.to_uppercase(), capitalized] {
            for tpl in templates {
                let src = tpl.replacen('W', &name, 1);
                let mut found = false;
                for t in toks(&src) {
                    if v(&t) == name {
                        found = t.kind == Kind::Ident;
                    } else if keywords.contains(&v(&t)) {
                        assert_eq!(t.kind, Kind::Keyword, "{:?} in {src}", v(&t));
                    }
                }
                assert!(found, "{name} in {src} is not an Ident");
            }
        }
    }
}

#[test]
fn open_tag_any_case() {
    let cases = [
        ("<?PHP\nfoo();", "<?PHP", "\n"),
        ("<?PhP echo 1;", "<?PhP", " "),
        ("<?PHP", "<?PHP", ""),
    ];
    for (src, tag, next) in cases {
        let ts = toks(src);
        assert!(ts[0].kind == Kind::OpenTag && v(&ts[0]) == tag, "{src:?}");
        assert_eq!(ts.get(1).map_or("", v), next, "{src:?}");
    }
    assert_eq!(toks("<?PHP\nfoo();").last().unwrap().kind, Kind::Punct);
}

#[test]
fn short_open_tag_is_inline_html() {
    for src in [
        "<? echo 1; ?>",
        "<?\nfoo();",
        "<?php$x = 1;",
        "<?PHPx ?>",
        "<?xml ?>",
    ] {
        let ts = toks(src);
        assert!(ts.len() == 1 && ts[0].kind == Kind::InlineHtml, "{src:?}");
    }
    let ts = toks("<? a ?><?php b();");
    assert_eq!(v(&ts[0]), "<? a ?>");
    assert_eq!(ts[1].kind, Kind::OpenTag);
}

#[test]
fn doc_comment_needs_whitespace_after_opening() {
    let cases = [
        ("/** doc */", Kind::DocComment),
        ("/**\n * doc\n */", Kind::DocComment),
        ("/**\tdoc */", Kind::DocComment),
        ("/**@var \\X*/", Kind::Comment),
        ("/***/", Kind::Comment),
        ("/***x */", Kind::Comment),
        ("/**/", Kind::Comment),
    ];
    for (c, want) in cases {
        let ts = toks(&format!("<?php {c}"));
        let last = ts.last().unwrap();
        assert!(
            v(last) == c && last.kind == want,
            "{c:?}: got {:?}",
            last.kind
        );
    }
}

#[test]
fn stops_after_halt_compiler() {
    let cases = [
        (
            "<?php echo 1; __halt_compiler();\nstrlen('x'); <?php echo 2;",
            "\nstrlen('x'); <?php echo 2;",
        ),
        ("<?php __HALT_COMPILER ( /* c */ ) ; rest", " rest"),
        (
            "<?php __halt_compiler() ?>rest <?php echo 1;",
            "rest <?php echo 1;",
        ),
        ("<?php __halt_compiler();", ""),
        ("<?php $o->__halt_compiler(); echo 2;", ""),
    ];
    for (src, data) in cases {
        let ts = toks(src);
        let last = ts.last().unwrap();
        if data.is_empty() {
            assert_ne!(last.kind, Kind::InlineHtml, "{src:?}");
        } else {
            assert!(
                last.kind == Kind::InlineHtml && v(last) == data,
                "{src:?}: got {:?}",
                v(last)
            );
        }
    }
}

#[test]
fn numbers() {
    let cases: [(&str, &[&str]); 7] = [
        ("1e-3 + 1.5E+3", &["1e-3", "1.5E+3"]),
        ("1.e3 .5e1 3.", &["1.e3", ".5e1", "3."]),
        ("1_000.5_0e1_0", &["1_000.5_0e1_0"]),
        ("0x1F 0b101 0o17", &["0x1F", "0b101", "0o17"]),
        ("0O17 07_7", &["0O17", "07_7"]),
        ("1..2", &["1.", ".2"]),
        ("1e + 1__0 + 0X_1;", &["1", "1", "0"]),
    ];
    for (src, want) in cases {
        let ts = toks(&format!("<?php {src}"));
        let got: Vec<&str> = ts
            .iter()
            .filter(|t| t.kind == Kind::Number)
            .map(v)
            .collect();
        assert_eq!(got, want, "{src:?}");
    }
}

#[test]
fn binary_string_prefix() {
    let cases = [
        ("<?php $a = B'x';", "B'x'"),
        ("<?php $a = b\"x\";", "b\"x\""),
        ("<?php $a = b<<<EOT\nx\nEOT;\n", "b<<<EOT\nx\nEOT"),
        ("<?php $a = b\"x {$y}\";", "b\"x {"),
    ];
    for (src, want) in cases {
        let ts = toks(src);
        let s = ts.iter().find(|t| t.kind == Kind::String).unwrap();
        assert_eq!(v(s), want, "{src:?}");
    }
    let ts = toks("<?php echo b, 'x';");
    assert!(ts[4].kind == Kind::Ident && v(&ts[4]) == "b");
}

#[test]
fn yield_from_is_one_keyword() {
    let cases = [
        ("yield from g();", "yield from"),
        ("yield\n    from g();", "yield\n    from"),
        ("YIELD /* c */ FROM g();", "YIELD /* c */ FROM"),
        ("yield // c\nfrom g();", "yield // c\nfrom"),
        ("yield/**/from(g());", "yield/**/from"),
        ("yield fromage();", "yield"),
        ("yield;", "yield"),
    ];
    for (src, want) in cases {
        let ts = toks(&format!("<?php function f() {{ {src} }}"));
        assert!(
            ts[10].kind == Kind::Keyword && v(&ts[10]) == want,
            "{src:?}: got {:?}",
            v(&ts[10])
        );
    }
    assert!(
        toks("<?php yield // c\r    from [];")
            .iter()
            .any(|t| v(t) == "yield // c\r    from")
    );
}

#[test]
fn line_comment_ends() {
    let cases = [
        ("<?php // c\n$a;", "// c"),
        ("<?php // c\r\n$a;", "// c"),
        ("<?php // c\r$a;", "// c"),
        ("<?php # c  \r\n", "# c  "),
        ("<?php // c ?>", "// c "),
    ];
    for (src, want) in cases {
        let ts = toks(src);
        let c = ts.iter().find(|t| t.kind == Kind::Comment).unwrap();
        assert_eq!(v(c), want, "{src:?}");
    }
}

#[test]
fn hash_bracket_in_const_value_terminates() {
    let src = "<?php class A { const PUBLIC = 1 #[x] ; }";
    let got: Vec<u8> = toks(src).iter().flat_map(|t| t.value.to_vec()).collect();
    assert_eq!(got, src.as_bytes());
}

/// Go's %q for the ASCII used in these cases.
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Tokens from the first String token up to the first ";", as "Kind value",
/// a String token with its part (W, H, M, T). Same format as blink's test.
fn interpolation_dump(src: &str) -> String {
    let mut out = String::new();
    let mut started = false;
    for t in toks(src) {
        if t.kind == Kind::String {
            started = true;
        }
        if !started {
            continue;
        }
        if t.kind == Kind::Punct && v(&t) == ";" {
            break;
        }
        let mut k = format!("{:?}", t.kind);
        if t.kind == Kind::String {
            k.push(match t.part {
                Part::Whole => 'W',
                Part::Head => 'H',
                Part::Mid => 'M',
                Part::Tail => 'T',
            });
        }
        out += &format!("{k} {}\n", quote(v(&t)));
    }
    out
}

#[test]
fn interpolation() {
    let cases = [
        (
            r#"<?php $x = "a $b c";"#,
            "StringH \"\\\"a \"\nVariable \"$b\"\nStringT \" c\\\"\"\n",
        ),
        (
            r#"<?php $x = "$a[0]$a[-1]$a[$k]$a[Bar]";"#,
            "StringH \"\\\"\"\nVariable \"$a\"\nPunct \"[\"\nNumber \"0\"\nPunct \"]\"\nVariable \"$a\"\nPunct \"[\"\nPunct \"-\"\nNumber \"1\"\nPunct \"]\"\nVariable \"$a\"\nPunct \"[\"\nVariable \"$k\"\nPunct \"]\"\nVariable \"$a\"\nPunct \"[\"\nIdent \"Bar\"\nPunct \"]\"\nStringT \"\\\"\"\n",
        ),
        (
            r#"<?php $x = "$o->p->q $o?->r $o-> x";"#,
            "StringH \"\\\"\"\nVariable \"$o\"\nPunct \"->\"\nIdent \"p\"\nStringM \"->q \"\nVariable \"$o\"\nPunct \"?->\"\nIdent \"r\"\nStringM \" \"\nVariable \"$o\"\nStringT \"-> x\\\"\"\n",
        ),
        (
            r#"<?php $x = "${a} ${a[BAR]} ${f()}";"#,
            "StringH \"\\\"${a} ${a\"\nPunct \"[\"\nIdent \"BAR\"\nPunct \"]\"\nStringM \"} ${\"\nIdent \"f\"\nPunct \"(\"\nPunct \")\"\nStringT \"}\\\"\"\n",
        ),
        (
            r#"<?php $x = "{$a['}']} \$b \{$c} {\$d}";"#,
            "StringH \"\\\"{\"\nVariable \"$a\"\nPunct \"[\"\nStringW \"'}'\"\nPunct \"]\"\nStringM \"} \\\\$b \\\\{\"\nVariable \"$c\"\nStringT \"} {\\\\$d}\\\"\"\n",
        ),
        (
            r#"<?php $x = b"x$y";"#,
            "StringH \"b\\\"x\"\nVariable \"$y\"\nStringT \"\\\"\"\n",
        ),
        (
            "<?php $x = <<<EOT\n  {$a[Bar::X]} $b\n  EOT;\n",
            "StringH \"<<<EOT\\n  {\"\nVariable \"$a\"\nPunct \"[\"\nIdent \"Bar\"\nPunct \"::\"\nIdent \"X\"\nPunct \"]\"\nStringM \"} \"\nVariable \"$b\"\nStringT \"\\n  EOT\"\n",
        ),
        (
            "<?php $x = <<<\"EOT\"\nEOTX $a\nx EOT\nEOT;\n",
            "StringH \"<<<\\\"EOT\\\"\\nEOTX \"\nVariable \"$a\"\nStringT \"\\nx EOT\\nEOT\"\n",
        ),
        (
            "<?php $x = <<<A\n{$f(<<<B\n$c\nB)}\nA;\n",
            "StringH \"<<<A\\n{\"\nVariable \"$f\"\nPunct \"(\"\nStringH \"<<<B\\n\"\nVariable \"$c\"\nStringT \"\\nB\"\nPunct \")\"\nStringT \"}\\nA\"\n",
        ),
        ("<?php $x = `ls -la`;", "StringW \"`ls -la`\"\n"),
        ("<?php $x = ``;", "StringW \"``\"\n"),
        (
            "<?php $x = `echo intval(1) # x // y /* z`;",
            "StringW \"`echo intval(1) # x // y /* z`\"\n",
        ),
        (
            "<?php $x = `a \\` \\$b \"$c\" '${d}'`;",
            "StringH \"`a \\\\` \\\\$b \\\"\"\nVariable \"$c\"\nStringT \"\\\" '${d}'`\"\n",
        ),
        (
            "<?php $x = `echo {$a[\"`\"]} $b->c`;",
            "StringH \"`echo {\"\nVariable \"$a\"\nPunct \"[\"\nStringW \"\\\"`\\\"\"\nPunct \"]\"\nStringM \"} \"\nVariable \"$b\"\nPunct \"->\"\nIdent \"c\"\nStringT \"`\"\n",
        ),
        (
            "<?php $x = `{$f(`pwd`)}`;",
            "StringH \"`{\"\nVariable \"$f\"\nPunct \"(\"\nStringW \"`pwd`\"\nPunct \")\"\nStringT \"}`\"\n",
        ),
        (
            "<?php $x = \"a `$b` c\";",
            "StringH \"\\\"a `\"\nVariable \"$b\"\nStringT \"` c\\\"\"\n",
        ),
    ];
    for (src, want) in cases {
        assert_eq!(interpolation_dump(src), want, "{src:?}");
    }
}

#[test]
fn heredoc_interpolation_exposes_code() {
    let src = "<?php\necho <<<EOT\n    {$x->m(new Foo(), strlen($y), PHP_EOL)} $a[Bar]\n    EOT;\n";
    let code: Vec<String> = toks(src)
        .iter()
        .filter_map(|t| match t.kind {
            Kind::Ident | Kind::Keyword | Kind::Variable => Some(format!("{:?}:{}", t.kind, v(t))),
            Kind::Punct => Some(v(t).to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(
        code.join(" "),
        "Keyword:echo Variable:$x -> Ident:m ( Keyword:new Ident:Foo ( ) , Ident:strlen ( Variable:$y ) , Ident:PHP_EOL ) Variable:$a [ Ident:Bar ] ;"
    );
}

#[test]
fn is_shell_exec() {
    let src = "<?php $a = `ls $b x`; $c = \"`ls`\"; $d = 'x`'; $e = `pwd`;";
    let got: Vec<String> = toks(src)
        .iter()
        .filter(|t| t.kind == Kind::String)
        .map(|t| {
            format!(
                "{}:{}",
                ["W", "H", "M", "T"][t.part as usize],
                t.is_shell_exec()
            )
        })
        .collect();
    assert_eq!(got.join(" "), "H:true T:true W:false W:false W:true");
}
