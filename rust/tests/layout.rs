//! Cases where the layout rules differ from blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    LineLength, MethodArgumentSpace, SingleSpaceAroundConstruct,
    StandaloneLineSymfonyAttributeParam,
};
use ecs_rust::stream::Stream;

fn fix(f: &dyn Fixer, src: &str) -> String {
    let mut s = Stream::from_source(src.as_bytes());
    let _ = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    String::from_utf8(s.render()).unwrap()
}

#[test]
fn yield_from_with_line_comment_keeps_its_line_break() {
    let f = &SingleSpaceAroundConstruct;
    assert_eq!(fix(f, "<?php yield  \n from   [];"), "<?php yield from [];");
    let commented = "<?php yield // why\n from [];";
    assert_eq!(fix(f, commented), commented);
}

#[test]
fn clone_call_keeps_its_parenthesis() {
    let f = &SingleSpaceAroundConstruct;
    for src in [
        "<?php clone($a, ['b' => 1]);",
        "<?php CLONE($a);",
        "<?php \\clone($a);",
        "<?php \\clone  ($a);",
    ] {
        assert_eq!(fix(f, src), src);
    }
    assert_eq!(fix(f, "<?php clone  ($a);"), "<?php clone ($a);");
    assert_eq!(fix(f, "<?php clone  $a;"), "<?php clone $a;");
}

#[test]
fn line_comment_keeps_the_carriage_return_that_ends_it() {
    let src = "<?php // why\r$a = 1;";
    assert_eq!(fix(&SingleSpaceAroundConstruct, src), src);
}

#[test]
fn symfony_attribute_with_brackets_in_strings_and_comments() {
    let f = &StandaloneLineSymfonyAttributeParam;
    assert_eq!(
        fix(f, "<?php #[Route('/a)', name: 'b')] class A {}"),
        "<?php #[Route(\n    '/a)',\n    name: 'b'\n)] class A {}"
    );
    assert_eq!(
        fix(
            f,
            "<?php #[Route('/a', /* b, c */ name: 'b' // d\n, methods: [])] class A {}"
        ),
        // like Symplify, a comma before a comment keeps its line
        "<?php #[Route(\n    '/a', /* b, c */ name: 'b' // d\n,\n    methods: []\n)] class A {}"
    );
}

#[test]
fn arguments_in_a_string_stay_on_their_lines() {
    let src = "<?php $a = \"x\n  {$b->c(\n1, 2)}\";";
    assert_eq!(fix(&MethodArgumentSpace::default(), src), src);
}

#[test]
fn line_length_breaks_calls_with_an_anonymous_class() {
    let src = "<?php\n$this->app->instance(PreventRequestsDuringMaintenance::class, new class extends PreventRequestsDuringMaintenanceForever {\n    protected $except;\n});\n";
    let want = "<?php\n$this->app->instance(\n    PreventRequestsDuringMaintenance::class,\n    new class extends PreventRequestsDuringMaintenanceForever {\n    protected $except;\n}\n);\n";
    assert_eq!(fix(&LineLength::default(), src), want);
}
