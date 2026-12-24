use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_conditions::negate;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::{ONE_INDENT, ScopeMap};
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

/// Negates the last "if" of a function or loop to leave it early, and drops an
/// "else" after a branch that leaves.
pub struct EarlyExit;

impl Fixer for EarlyExit {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/EarlyExitSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// "$a >= 1" is not the opposite of "$a < 1" when $a is NAN.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let ignored = Ignored {
            standalone_if_in_scope: sniff_properties::bool(
                options,
                "ignoreStandaloneIfInScope",
                false,
            ),
            one_line_trailing_if: sniff_properties::bool(options, "ignoreOneLineTrailingIf", false),
            trailing_if_with_one_instruction: sniff_properties::bool(
                options,
                "ignoreTrailingIfWithOneInstruction",
                false,
            ),
        };
        with_options(EarlyExit, ignored, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&Ignored::default(), s)
    }
}

/// The trailing ifs that stay as they are.
#[derive(Default)]
struct Ignored {
    standalone_if_in_scope: bool,
    one_line_trailing_if: bool,
    trailing_if_with_one_instruction: bool,
}

fn fix_with(ignored: &Ignored, s: &mut Stream) -> bool {
    (0..s.len()).any(|i| s.is_keyword(Some(i), b"if"))
        && fix_file(s, |f| {
            let map = ScopeMap::new(f);
            for i in 0..f.len() {
                match map.code[i] {
                    "if" => process_if(f, &map, i, ignored),
                    "elseif" => process_elseif(f, &map, i),
                    "else" => process_else(f, &map, i),
                    _ => None,
                };
            }
        })
}

type Body = (usize, usize);

fn body(map: &ScopeMap, keyword: usize) -> Option<Body> {
    Some((map.opener[keyword]?, map.closer[keyword]?))
}

fn condition(f: &PhpcsFile, keyword: usize) -> Option<Body> {
    let open = f.next_code(keyword).filter(|&open| f.is(open, b"("))?;
    Some((open, f.partner(open)?))
}

fn holds_function(f: &PhpcsFile, (opener, closer): Body) -> bool {
    f.find(opener + 1..closer, |i| f.is_named_function(i))
        .is_some()
}

/// Another indentation would change a string in the code. A heredoc only changes
/// where four spaces become a tab.
fn has_fixed_lines(f: &PhpcsFile, range: std::ops::Range<usize>) -> bool {
    let goes_on = |i: usize| {
        f.kind(i) == Kind::String
            && f.kind(i - 1) == Kind::String
            && f.orig(i - 1).ends_with(b"\n")
            && (!f.toks[i].heredoc || f.orig(i).starts_with(ONE_INDENT))
    };
    f.find(range.start + 1..range.end, goes_on).is_some()
}

/// The whitespace before i on its line. None after other code, which Slevomat
/// would copy into each new line.
fn indentation(f: &PhpcsFile, i: usize) -> Option<Vec<u8>> {
    let indent = f.indentation(i);
    indent.iter().all(u8::is_ascii_whitespace).then_some(indent)
}

fn process_else(f: &PhpcsFixer, map: &ScopeMap, or_else: usize) -> Option<()> {
    let else_body = body(map, or_else)?;
    let branches = branches(f, map, or_else)?;
    if holds_function(f, else_body) {
        return None;
    }
    let first = branches[0];
    let before = *branches.iter().rev().nth(1)?;
    let mut exits = Vec::with_capacity(branches.len());
    for &branch in &branches {
        let exits_here = find_exit(f, map, body(map, branch)?)?;
        if branch != or_else && branches.len() > 2 && !exits_here {
            return None;
        }
        exits.push(exits_here);
    }
    let else_exits = exits.pop()?;
    let before_exits = exits.pop()?;
    let first_exits = exits.first().copied().unwrap_or(before_exits);
    if !first_exits && !else_exits {
        return None;
    }
    let (else_open, else_end) = else_body;
    if has_fixed_lines(f, first..else_end) {
        return None;
    }
    let indent = indentation(f, first)?;
    let before_end = map.closer[before]?;
    if f.find(before_end..else_open, |i| f.is_comment(i)).is_some() {
        return None;
    }
    if else_exits && !before_exits {
        let (open, close) = condition(f, first)?;
        let (if_open, if_end) = body(map, first)?;
        if f.find(close..if_open, |i| f.is_comment(i)).is_some() {
            return None;
        }
        let code = [
            b"if ",
            negate(f, open..=close, false)?.as_slice(),
            b" {",
            &f.content_of(else_open + 1..else_end),
            b"}",
            f.eol,
            &map.without_indent(f, if_open + 1..if_end, &indent),
        ]
        .concat();
        f.changeset(|| f.change_range(first..else_end + 1, &code));
        return Some(());
    }
    let mut code = f.eol.to_vec();
    code.extend(map.without_indent(f, else_open + 1..else_end, &indent));
    f.changeset(|| f.change_range(before_end + 1..else_end + 1, &code));
    Some(())
}

fn process_elseif(f: &PhpcsFixer, map: &ScopeMap, elseif: usize) -> Option<()> {
    let branches = branches(f, map, elseif)?;
    if holds_function(f, body(map, elseif)?) {
        return None;
    }
    for &branch in branches.iter().take_while(|&&branch| branch != elseif) {
        if !find_exit(f, map, body(map, branch)?)? {
            return None;
        }
    }
    // Slevomat stops at code it can not read here too
    find_exit(f, map, body(map, elseif)?)?;
    let before = f.prev_non_space(elseif)?;
    let keyword = [indentation(f, branches[0])?.as_slice(), b"if"].concat();
    f.changeset(|| {
        f.remove(before + 1..elseif);
        f.add(before, &f.eol.repeat(2));
        f.replace_tabs(elseif, &keyword);
    });
    Some(())
}

fn process_if(f: &PhpcsFixer, map: &ScopeMap, keyword: usize, ignored: &Ignored) -> Option<()> {
    let (opener, closer) = body(map, keyword)?;
    let next = f
        .next_non_space(closer + 1)
        .filter(|&next| f.is(next, b"}"))?;
    if is_ignored(f, map, keyword, (opener, closer), ignored) {
        return None;
    }
    let exit: &[u8] = match map.code[map.condition[next]?] {
        "function" => b"return",
        "while" | "do" | "foreach" | "for" => b"continue",
        _ => return None,
    };
    if find_exit(f, map, (opener, closer))? || has_fixed_lines(f, keyword..closer) {
        return None;
    }
    let (open, close) = condition(f, keyword)?;
    if f.find(close..opener, |i| f.is_comment(i)).is_some() {
        return None;
    }
    let indent = indentation(f, keyword)?;
    let code = [
        b"if ",
        negate(f, open..=close, false)?.as_slice(),
        b" {",
        f.eol,
        &indent,
        ONE_INDENT,
        exit,
        b";",
        f.eol,
        &indent,
        b"}",
        f.eol,
        &map.without_indent(f, opener + 1..closer, &indent),
    ]
    .concat();
    f.changeset(|| f.change_range(keyword..closer + 1, &code));
    Some(())
}

fn is_ignored(
    f: &PhpcsFile,
    map: &ScopeMap,
    keyword: usize,
    (opener, closer): Body,
    ignored: &Ignored,
) -> bool {
    let before = f.prev_code(keyword);
    if ignored.standalone_if_in_scope
        && before.is_some_and(|p| f.is(p, b"{") || f.is(p, b":") && map.code[p] == ":")
    {
        return true;
    }
    if ignored.one_line_trailing_if && f.line(opener) + 2 == f.line(closer) {
        return true;
    }
    if ignored.trailing_if_with_one_instruction
        && let Some(last) = f.prev_code(closer).filter(|&last| f.is(last, b";"))
    {
        let scopes = f.function_scopes();
        let another = f.find(opener + 1..last, |i| {
            f.is(i, b";") && scopes[i] == scopes[last]
        });
        return another.is_none();
    }
    false
}

/// Whether the body ends by leaving the function or loop, also by all branches of
/// an "if" in it. None when an "if" has no braces.
fn find_exit(f: &PhpcsFile, map: &ScopeMap, (opener, closer): Body) -> Option<bool> {
    let level = map.level(opener) + 1;
    for i in opener + 1..closer {
        if map.code[i] != "if" || map.level(i) != level {
            continue;
        }
        for branch in branches(f, map, i)? {
            if !find_exit(f, map, body(map, branch)?)? {
                return Some(false);
            }
        }
    }
    let Some(last) = f
        .prev_code(closer)
        .filter(|&last| last >= opener && f.is(last, b";"))
    else {
        return Some(false);
    };
    let is_exit = |i: usize| {
        matches!(
            map.code[i],
            "return" | "continue" | "break" | "throw" | "exit"
        )
    };
    Some(map.find_back(f, last - 1, opener, is_exit).is_some())
}

/// The "if", "elseif" and "else" of one chain. None when one has no braces.
fn branches(f: &PhpcsFile, map: &ScopeMap, keyword: usize) -> Option<Vec<usize>> {
    if map.opener[keyword].is_some_and(|opener| f.is(opener, b":")) {
        return None;
    }
    let mut all = vec![keyword];
    let mut at = keyword;
    while map.code[at] != "if" {
        at = map.condition[f.prev_code(at)?]?;
        all.push(at);
    }
    if map.code[keyword] != "else" {
        let mut at = keyword;
        while let Some(next) = f.next_code(map.closer[at]?)
            && matches!(map.code[next], "elseif" | "else")
        {
            all.push(next);
            at = next;
        }
        map.closer[at]?;
    }
    all.sort_unstable();
    Some(all)
}
