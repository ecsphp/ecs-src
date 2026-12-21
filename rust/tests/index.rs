//! The word and kind index of a stream, and rules skipping the files it rules
//! out.

use ecs_rust::fixer::{Fixer, apply};
use ecs_rust::stream::Stream;
use ecs_rust::token::Kind;

fn stream(src: &str) -> Stream {
    Stream::from_source(src.as_bytes())
}

#[test]
fn words_are_found_in_any_case() {
    let s = stream("<?php\nIS_NULL($a);\nclass Foo {}\n");
    let x = s.index();
    assert!(x.has_word(b"is_null"));
    assert!(x.has_word(b"Is_Null"));
    assert!(x.has_word(b"class"));
    assert!(x.has_word(b"foo"));
    assert!(!x.has_word(b"sprintf"));
    assert!(x.has_any_word(&[b"sprintf", b"FOO"]));
    assert!(!x.has_any_word(&[b"sprintf", b"implode"]));
}

#[test]
fn only_names_and_keywords_are_words() {
    let s = stream("<?php\n$implode = 'sprintf'; // dirname\n");
    let x = s.index();
    assert!(!x.has_word(b"implode"));
    assert!(!x.has_word(b"sprintf"));
    assert!(!x.has_word(b"dirname"));
}

#[test]
fn a_non_ascii_name_makes_every_word_present() {
    let s = stream("<?php\n$a = fünf();\n");
    assert!(s.index().has_word(b"sprintf"));
    let s = stream("<?php\n$a = 1;\n");
    assert!(s.index().has_word("fünf".as_bytes()));
}

#[test]
fn kinds_are_found() {
    let s = stream("<?php\n/** doc */\n$a = 1;\n");
    let x = s.index();
    assert!(x.has_kind(Kind::DocComment));
    assert!(x.has_kind(Kind::Variable));
    assert!(!x.has_kind(Kind::Comment));
    assert!(!x.has_kind(Kind::String));
}

#[test]
fn the_index_follows_changes() {
    let mut s = stream("<?php\nfoo();\n");
    assert!(!s.index().has_word(b"sprintf"));
    let i = (0..s.len()).find(|&i| s.kind(i) == Kind::Ident).unwrap();
    s.set_value(i, b"sprintf");
    assert!(s.index().has_word(b"sprintf"));
}

#[test]
fn non_ascii_bytes_are_found() {
    assert!(stream("<?php\n$a = 'é';\n").has_non_ascii());
    assert!(!stream("<?php\n$a = 'e';\n").has_non_ascii());
}

struct Marker;

impl Fixer for Marker {
    fn name(&self) -> &'static str {
        "Marker"
    }
    fn source_url(&self) -> String {
        String::new()
    }
    fn priority(&self) -> i32 {
        0
    }
    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"marker")
    }
    fn fix(&self, s: &mut Stream) -> bool {
        let end = s.len();
        s.insert_at(
            end,
            ecs_rust::token::Token::new(Kind::Comment, "// fixed\n"),
        );
        true
    }
}

#[test]
fn apply_skips_a_rule_the_file_cannot_concern() {
    let fixers: Vec<Box<dyn Fixer>> = vec![Box::new(Marker)];
    let mut s = stream("<?php\nfoo();\n");
    assert!(apply(&fixers, &mut s).is_empty());
    assert_eq!(s.render(), b"<?php\nfoo();\n");
    let mut s = stream("<?php\nmarker();\n");
    assert_eq!(apply(&fixers, &mut s), vec!["Marker"]);
    assert!(s.render().ends_with(b"// fixed\n"));
}
