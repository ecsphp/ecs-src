//! Rules that indent with the configured unit, as blink does: a tab or two spaces.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{ArrayIndentation, IndentationType, LineLength, StatementIndentation};
use ecs_rust::runner::fix_source_of;

fn fix(fixers: &[Box<dyn Fixer>], indent: &'static str, src: &str) -> String {
    let (fixed, _) = fix_source_of(fixers, src.as_bytes(), Path::new("/app/a.php"), indent);
    String::from_utf8(fixed).unwrap()
}

fn assert_fixes(fixers: &[Box<dyn Fixer>], indent: &'static str, src: &str, want: &str) {
    assert_eq!(fix(fixers, indent, src), want);
    assert_eq!(
        fix(fixers, indent, want),
        want,
        "a second run changes the result"
    );
}

const UNINDENTED: &str = "<?php
class A
{
public function b($c)
{
if ($c) {
return [
1,
2,
];
}
}
}
";

#[test]
fn statement_and_array_indentation_with_a_tab() {
    let fixers: [Box<dyn Fixer>; 2] = [
        Box::new(StatementIndentation::default()),
        Box::new(ArrayIndentation),
    ];
    assert_fixes(
        &fixers,
        "\t",
        UNINDENTED,
        "<?php
class A
{
\tpublic function b($c)
\t{
\t\tif ($c) {
\t\t\treturn [
\t\t\t\t1,
\t\t\t\t2,
\t\t\t];
\t\t}
\t}
}
",
    );
}

#[test]
fn statement_and_array_indentation_with_two_spaces() {
    let fixers: [Box<dyn Fixer>; 2] = [
        Box::new(StatementIndentation::default()),
        Box::new(ArrayIndentation),
    ];
    assert_fixes(
        &fixers,
        "  ",
        UNINDENTED,
        "<?php
class A
{
  public function b($c)
  {
    if ($c) {
      return [
        1,
        2,
      ];
    }
  }
}
",
    );
}

#[test]
fn indentation_type_turns_spaces_into_tabs() {
    let fixers: [Box<dyn Fixer>; 1] = [Box::new(IndentationType)];
    assert_fixes(
        &fixers,
        "\t",
        "<?php
function a() {
    foo(1, 2, 3);
    $x = <<<EOD
    a
    EOD;
}
/**
    * doc
    */
",
        "<?php
function a() {
\tfoo(1, 2, 3);
\t$x = <<<EOD
    a
    EOD;
}
/**
\t* doc
\t*/
",
    );
    let two_spaces = "<?php\nfunction a() {\n    foo();\n}\n";
    assert_eq!(fix(&fixers, "  ", two_spaces), two_spaces);
}

#[test]
fn line_length_breaks_with_the_indent() {
    let fixers: [Box<dyn Fixer>; 1] = [Box::new(LineLength::default())];
    let call = "foo($aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, $cccccccccccccccccccccccccccccccccccccccc);";
    assert_fixes(
        &fixers,
        "\t",
        &format!("<?php\nclass A\n{{\n\tpublic function b()\n\t{{\n\t\treturn {call}\n\t}}\n}}\n"),
        "<?php
class A
{
\tpublic function b()
\t{
\t\treturn foo(
\t\t\t$aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
\t\t\t$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
\t\t\t$cccccccccccccccccccccccccccccccccccccccc
\t\t);
\t}
}
",
    );
    assert_fixes(
        &fixers,
        "  ",
        &format!("<?php\nclass A\n{{\n  public function b()\n  {{\n    return {call}\n  }}\n}}\n"),
        "<?php
class A
{
  public function b()
  {
    return foo(
      $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
      $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
      $cccccccccccccccccccccccccccccccccccccccc
    );
  }
}
",
    );
}
