use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::statements::{braces, condition};
use crate::stream::Stream;
use crate::symbols::{ClassImport, Symbols};
use crate::token::{Kind, Token};

/// Refers to \Throwable instead of \Exception: "catch (\Exception $e)" -> "catch (\Throwable $e)".
pub struct ReferenceThrowableOnly;

impl Fixer for ReferenceThrowableOnly {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Exceptions\ReferenceThrowableOnlySniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Exceptions/ReferenceThrowableOnlySniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !s
            .tokens()
            .iter()
            .any(|t| t.kind == Kind::Ident && t.value == b"Exception")
            && !(0..s.len()).any(|i| s.is_keyword(Some(i), b"use"))
        {
            return false;
        }
        let names = general_exceptions(s);
        for &(start, end) in names.iter().rev() {
            s.replace_range(start, end, vec![Token::new(Kind::Unknown, b"\\Throwable")]);
        }
        if !names.is_empty() {
            relex(s);
        }
        !names.is_empty()
    }
}

struct Names<'a> {
    s: &'a Stream,
    imports: Vec<ClassImport>,
    has_namespace: bool,
}

/// First and last token of each name to replace.
fn general_exceptions(s: &Stream) -> Vec<(usize, usize)> {
    let symbols = Symbols::new(s);
    let mut out = Vec::new();
    for scope in &symbols.scopes {
        let names = Names {
            s,
            imports: symbols.class_imports(scope),
            has_namespace: !scope.name.is_empty(),
        };
        for end in scope.start..=scope.end {
            if !symbols.is_name(Some(end)) || !symbols.is_class_reference(end) {
                continue;
            }
            let start = name_start(s, end);
            let before = s.prev_meaningful(start);
            if names.is_class(start, end, b"Exception")
                && !s.is_any_keyword(before, &[b"extends", b"new", b"instanceof"])
                && !names.has_throwable_next_to(start, end)
                && !names.is_caught_later(start)
            {
                out.push((start, end));
            }
        }
    }
    out
}

fn name_start(s: &Stream, end: usize) -> usize {
    let is_part = |i: usize| s.kind(i) == Kind::Ident || s.is_punct(Some(i), b"\\");
    (0..end)
        .rev()
        .take_while(|&i| is_part(i))
        .last()
        .unwrap_or(end)
}

impl Names<'_> {
    /// The name means the class of PHP itself.
    fn is_class(&self, start: usize, end: usize, class: &[u8]) -> bool {
        let tokens = self.s.tokens()[start..=end].iter();
        let name: Vec<u8> = tokens.flat_map(|t| t.value.iter().copied()).collect();
        if let Some(full) = name.strip_prefix(b"\\") {
            return full == class;
        }
        if name.contains(&b'\\') || self.s.is_keyword(start.checked_sub(1), b"namespace") {
            return false;
        }
        let import = self
            .imports
            .iter()
            .find(|import| import.short.eq_ignore_ascii_case(&name));
        match import {
            Some(import) => import.full == class,
            None => !self.has_namespace && name == class,
        }
    }

    /// "Exception|Throwable" must not name the same type twice.
    fn has_throwable_next_to(&self, start: usize, end: usize) -> bool {
        let s = self.s;
        let in_type = |i: &usize| {
            let t = s.at(*i);
            t.is_trivia()
                || t.kind == Kind::Ident
                || s.is_any_punct(Some(*i), &[b"\\", b"|", b"&", b"?"])
        };
        let from = (0..start).rev().take_while(in_type).last().unwrap_or(start);
        let to = (end + 1..s.len()).take_while(in_type).last().unwrap_or(end);
        self.has_throwable(from, to)
    }

    fn has_throwable(&self, from: usize, to: usize) -> bool {
        (from..=to).any(|i| {
            self.s.kind(i) == Kind::Ident && self.is_class(name_start(self.s, i), i, b"Throwable")
        })
    }

    /// A later catch of the same try has \Throwable.
    fn is_caught_later(&self, name: usize) -> bool {
        let s = self.s;
        let mut open = s.prev_meaningful(name);
        while let Some(i) =
            open.filter(|&i| s.kind(i) == Kind::Ident || s.is_any_punct(Some(i), &[b"|", b"\\"]))
        {
            open = s.prev_meaningful(i);
        }
        let keyword = open
            .filter(|_| s.is_punct(open, b"("))
            .and_then(|open| s.prev_meaningful(open));
        let mut catch = keyword.filter(|_| s.is_keyword(keyword, b"catch"));
        while let Some(i) = catch {
            let next = braces(s, i).and_then(|(_, close)| s.next_meaningful(close));
            catch = next.filter(|_| s.is_keyword(next, b"catch"));
            if let Some((open, close)) = catch.and_then(|next| condition(s, next))
                && self.has_throwable(open, close)
            {
                return true;
            }
        }
        false
    }
}
