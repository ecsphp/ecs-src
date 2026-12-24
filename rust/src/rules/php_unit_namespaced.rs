use crate::calls::{ident, is_namespace_operator, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

use super::php_unit_mock::target_fulfills;

/// Uses the namespaced classes of PHPUnit: "PHPUnit_Framework_TestCase" ->
/// "PHPUnit\Framework\TestCase".
#[derive(Clone, Default)]
pub struct PhpUnitNamespaced {
    /// The PHPUnit version, "" for the newest
    pub target: String,
}

impl PhpUnitNamespaced {
    /// The class has a namespaced name in the target version.
    fn renames(&self, name: &[u8]) -> bool {
        let name = name.to_ascii_lowercase();
        if target_fulfills(&self.target, "6.0") {
            return true;
        }
        let since_5_7: &[&[u8]] = &[
            b"phpunit_framework_assert",
            b"phpunit_framework_basetestlistener",
            b"phpunit_framework_testlistener",
        ];
        name == b"phpunit_framework_testcase"
            || (target_fulfills(&self.target, "5.7") && since_5_7.contains(&name.as_slice()))
    }
}

impl Fixer for PhpUnitNamespaced {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitNamespacedFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitNamespacedFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(target) = options.get("target").and_then(Value::as_str) {
            f.target = target.to_string();
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut imported: Vec<Vec<u8>> = Vec::new();
        let mut i = 0;
        while i < s.len() {
            if s.kind(i) == Kind::Ident && is_legacy_class(s, i) && self.renames(&s.at(i).value) {
                let old = s.at(i).value.to_vec();
                let mut name = namespaced(&old);
                if imported.contains(&old) {
                    // the import made the short name known
                    name.drain(..name.len() - 1);
                }
                s.replace_range(i, i, name);
                changed = true;
                if is_import(s, i) {
                    imported.push(old);
                }
            }
            i += 1;
        }
        changed
    }
}

fn is_legacy_class(s: &Stream, i: usize) -> bool {
    const PREFIX: &[u8] = b"phpunit_";
    let name = &s.at(i).value;
    name.len() > PREFIX.len()
        && name[..PREFIX.len()].eq_ignore_ascii_case(PREFIX)
        && !s.is_keyword(s.prev_meaningful(i), b"const")
        && !s.is_punct(s.prev_meaningful(i), b"::")
        && (is_import(s, i) || names_class(s, i))
}

fn is_import(s: &Stream, i: usize) -> bool {
    let mut before = s.prev_meaningful(i);
    if s.is_punct(before, b"\\") {
        before = before.and_then(|slash| s.prev_meaningful(slash));
    }
    s.is_keyword(before, b"use")
}

/// ClassyAnalyzer::isClassyInvocation, without the types that no PHPUnit code has.
fn names_class(s: &Stream, i: usize) -> bool {
    let next = s.next_meaningful(i);
    if s.is_punct(next, b"\\") {
        return false;
    }
    if s.is_any_punct(next, &[b"::", b"..."]) || next.is_some_and(|n| s.kind(n) == Kind::Variable) {
        return true;
    }
    let skip_names = |mut before: Option<usize>, with_commas: bool| {
        while let Some(i) = before.filter(|&i| {
            s.kind(i) == Kind::Ident
                || s.is_punct(Some(i), b"\\")
                || is_namespace_operator(s, i)
                || (with_commas && s.is_punct(Some(i), b","))
        }) {
            before = s.prev_meaningful(i);
        }
        before
    };
    let before = skip_names(s.prev_meaningful(i), false);
    let Some(prev) = before else {
        return false;
    };
    if s.is_punct(before, b",") {
        return s.is_keyword(skip_names(before, true), b"implements");
    }
    let is_caught = s.is_punct(next, b")")
        && s.is_punct(before, b"(")
        && s.is_keyword(s.prev_meaningful(prev), b"catch");
    is_caught
        || s.kind(prev) == Kind::AttributeStart
        || s.is_any_keyword(
            before,
            &[
                b"extends",
                b"instanceof",
                b"insteadof",
                b"implements",
                b"new",
            ],
        )
}

fn namespaced(old: &[u8]) -> Vec<Token> {
    /// The classes that got another name too
    const RENAMED: &[(&[u8], &[u8])] = &[
        (
            b"phpunit_extensions_phpttestcase",
            b"PHPUnit\\Runner\\PhptTestCase",
        ),
        (
            b"phpunit_framework_constraint",
            b"PHPUnit\\Framework\\Constraint\\Constraint",
        ),
        (
            b"phpunit_framework_constraint_stringmatches",
            b"PHPUnit\\Framework\\Constraint\\StringMatchesFormatDescription",
        ),
        (
            b"phpunit_framework_constraint_jsonmatches_errormessageprovider",
            b"PHPUnit\\Framework\\Constraint\\JsonMatchesErrorMessageProvider",
        ),
        (
            b"phpunit_framework_constraint_pcrematch",
            b"PHPUnit\\Framework\\Constraint\\RegularExpression",
        ),
        (
            b"phpunit_framework_constraint_exceptionmessageregexp",
            b"PHPUnit\\Framework\\Constraint\\ExceptionMessageRegularExpression",
        ),
        (
            b"phpunit_framework_constraint_and",
            b"PHPUnit\\Framework\\Constraint\\LogicalAnd",
        ),
        (
            b"phpunit_framework_constraint_or",
            b"PHPUnit\\Framework\\Constraint\\LogicalOr",
        ),
        (
            b"phpunit_framework_constraint_not",
            b"PHPUnit\\Framework\\Constraint\\LogicalNot",
        ),
        (
            b"phpunit_framework_constraint_xor",
            b"PHPUnit\\Framework\\Constraint\\LogicalXor",
        ),
        (
            b"phpunit_framework_error",
            b"PHPUnit\\Framework\\Error\\Error",
        ),
        (
            b"phpunit_framework_testsuite_dataprovider",
            b"PHPUnit\\Framework\\DataProviderTestSuite",
        ),
        (
            b"phpunit_framework_mockobject_invocation_static",
            b"PHPUnit\\Framework\\MockObject\\Invocation\\StaticInvocation",
        ),
        (
            b"phpunit_framework_mockobject_invocation_object",
            b"PHPUnit\\Framework\\MockObject\\Invocation\\ObjectInvocation",
        ),
        (
            b"phpunit_framework_mockobject_stub_return",
            b"PHPUnit\\Framework\\MockObject\\Stub\\ReturnStub",
        ),
        (
            b"phpunit_runner_filter_group_exclude",
            b"PHPUnit\\Runner\\Filter\\ExcludeGroupFilterIterator",
        ),
        (
            b"phpunit_runner_filter_group_include",
            b"PHPUnit\\Runner\\Filter\\IncludeGroupFilterIterator",
        ),
        (
            b"phpunit_runner_filter_test",
            b"PHPUnit\\Runner\\Filter\\NameFilterIterator",
        ),
        (
            b"phpunit_util_php",
            b"PHPUnit\\Util\\PHP\\AbstractPhpProcess",
        ),
        (
            b"phpunit_util_php_default",
            b"PHPUnit\\Util\\PHP\\DefaultPhpProcess",
        ),
        (
            b"phpunit_util_php_windows",
            b"PHPUnit\\Util\\PHP\\WindowsPhpProcess",
        ),
        (b"phpunit_util_regex", b"PHPUnit\\Util\\RegularExpression"),
        (
            b"phpunit_util_testdox_resultprinter_xml",
            b"PHPUnit\\Util\\TestDox\\XmlResultPrinter",
        ),
        (
            b"phpunit_util_testdox_resultprinter_html",
            b"PHPUnit\\Util\\TestDox\\HtmlResultPrinter",
        ),
        (
            b"phpunit_util_testdox_resultprinter_text",
            b"PHPUnit\\Util\\TestDox\\TextResultPrinter",
        ),
        (
            b"phpunit_util_testsuiteiterator",
            b"PHPUnit\\Framework\\TestSuiteIterator",
        ),
        (b"phpunit_util_xml", b"PHPUnit\\Util\\Xml"),
    ];
    let renamed = RENAMED
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(old));
    let (name, separator) = renamed.map_or((old, b'_'), |&(_, new)| (new, b'\\'));
    let parts: Vec<Vec<Token>> = name
        .split(|&c| c == separator)
        .map(|part| vec![ident(part)])
        .collect();
    parts.join(&punct(b"\\"))
}
