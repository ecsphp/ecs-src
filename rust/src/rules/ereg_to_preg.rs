use crate::calls::{is_constant_string, is_global_call, relex};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, split_binary_prefix};

/// Turns "ereg('a', $b)" into "preg_match('/a/D', $b)" when the pattern is a
/// literal string that is a valid PCRE.
pub struct EregToPreg;

impl Fixer for EregToPreg {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\EregToPregFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/EregToPregFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for &(from, to, flags) in FUNCTIONS {
            let mut curr = 0;
            while let Some((function, string)) = find_sequence(s, from, curr) {
                curr = string;
                if !is_global_call(s, function) {
                    continue;
                }
                // the first argument must be just the string
                if !s.is_any_punct(s.next_meaningful(string), &[b",", b")"]) {
                    continue;
                }
                let (prefix, literal) = split_binary_prefix(&s.at(string).value);
                let quote = literal[0];
                let pattern = &literal[1..literal.len() - 1];
                let delimiter = best_delimiter(pattern);
                let mut preg = vec![delimiter];
                for &c in pattern {
                    if c == delimiter {
                        preg.push(b'\\');
                    }
                    preg.push(c);
                }
                preg.push(delimiter);
                preg.push(b'D');
                preg.extend_from_slice(flags);
                if !is_valid_preg(&preg) {
                    continue;
                }
                let mut value = prefix.to_vec();
                value.push(quote);
                value.extend_from_slice(&preg);
                value.push(quote);
                s.set_value(function, to.to_vec());
                s.set_value(string, value);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

const FUNCTIONS: &[(&[u8], &[u8], &[u8])] = &[
    (b"ereg", b"preg_match", b""),
    (b"eregi", b"preg_match", b"i"),
    (b"ereg_replace", b"preg_replace", b""),
    (b"eregi_replace", b"preg_replace", b"i"),
    (b"split", b"preg_split", b""),
    (b"spliti", b"preg_split", b"i"),
];

const DELIMITERS: &[u8] = b"/#!";

/// From start on, the name followed by "(" and a literal string.
fn find_sequence(s: &Stream, name: &[u8], start: usize) -> Option<(usize, usize)> {
    (start..s.len()).find_map(|i| {
        if s.kind(i) != Kind::Ident || !s.at(i).value.eq_ignore_ascii_case(name) {
            return None;
        }
        let open = s
            .next_meaningful(i)
            .filter(|&o| s.is_punct(Some(o), b"("))?;
        let string = s.next_meaningful(open)?;
        is_constant_string(s.at(string)).then_some((i, string))
    })
}

/// The least used delimiter, the earliest on a tie.
fn best_delimiter(pattern: &[u8]) -> u8 {
    let count = |d: u8| pattern.iter().filter(|&&c| c == d).count();
    let mut best = DELIMITERS[0];
    for &d in &DELIMITERS[1..] {
        if count(d) < count(best) {
            best = d;
        }
    }
    best
}

/// Stands in for PHP-CS-Fixer's check that preg_match accepts the pattern and
/// runs it on an empty subject: it accepts only a subset of PCRE2 whose
/// validity it decides exactly, as a missed fix is harmless and a wrong one
/// fails at runtime.
fn is_valid_preg(preg: &[u8]) -> bool {
    if preg.contains(&0) {
        return false; // PHP before 8.2 cuts the pattern at a NUL byte
    }
    // PHP's delimiter scan: the first unescaped delimiter ends the pattern
    let delimiter = preg[0];
    let mut end = None;
    let mut i = 1;
    while i < preg.len() {
        if preg[i] == b'\\' {
            i += 1;
        } else if preg[i] == delimiter {
            end = Some(i);
            break;
        }
        i += 1;
    }
    let Some(end) = end else {
        return false;
    };
    if &preg[end + 1..] != b"D" && &preg[end + 1..] != b"Di" {
        return false;
    }
    let mut ps = Parser {
        p: &preg[1..end],
        i: 0,
        depth: 0,
        groups: 0,
        max_ref: 0,
        size: 0,
    };
    ps.alternation().is_some() && ps.i == ps.p.len() && ps.max_ref <= ps.groups
}

// MAX_SIZE bounds the estimated compiled size (a repeated group is copied once
// per repetition), far below PCRE2's "regular expression is too large"
const MAX_SIZE: i64 = 10000;
// MAX_DEPTH bounds group nesting, far below PCRE2's limit of 250
const MAX_DEPTH: usize = 50;
// MAX_COUNT is PCRE2's largest {n,m} bound
const MAX_COUNT: i64 = 65535;
// MAX_WAYS and MAX_COST bound the ways to match the empty subject, which the
// check runs on, and the cost of trying them, far below PHP's backtrack limit
const MAX_WAYS: i64 = 64;
const MAX_COST: i64 = 10000;

/// Walks a pattern body in the accepted PCRE2 subset: literals, ".", "^", "$",
/// escaped punctuation, \d \D \w \W \s \S \h \H \v \V, \b \B \A \z \Z \G,
/// \n \r \t \f \e \a, \xh, \xhh, backreferences \1-\9 to existing groups,
/// classes, groups "(", "(?:", "(?>", lookaheads, fixed-length lookbehinds,
/// options "(?i)" and "(?i:", comments "(?#...)", "|", and the quantifiers
/// on a repeatable item, but not on a group that can match the empty string.
struct Parser<'a> {
    p: &'a [u8],
    i: usize,
    depth: usize,
    groups: i64,
    max_ref: i64,
    size: i64,
}

/// A parsed item: whether a quantifier may follow it, whether it is a group,
/// in how many ways it matches the empty string (0: it cannot), and what
/// trying it on the empty string costs.
#[derive(Clone, Copy, Default)]
struct Atom {
    repeatable: bool,
    group: bool,
    ways: i64,
    cost: i64,
}

const CHAR: Atom = Atom {
    repeatable: true,
    group: false,
    ways: 0,
    cost: 0,
};

const ASSERTION: Atom = Atom {
    repeatable: false,
    group: false,
    ways: 1,
    cost: 0,
};

const POSIX_CLASSES: &[&[u8]] = &[
    b"alnum", b"alpha", b"ascii", b"blank", b"cntrl", b"digit", b"graph", b"lower", b"print",
    b"punct", b"space", b"upper", b"word", b"xdigit",
];

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.p.get(self.i).copied()
    }

    fn rest(&self) -> &[u8] {
        &self.p[self.i..]
    }

    /// Alternatives up to a ")" or the end: the ways to match the empty
    /// string and the cost of trying them all.
    fn alternation(&mut self) -> Option<(i64, i64)> {
        let (mut ways, mut cost) = (0, 0);
        loop {
            let (w, c) = self.sequence()?;
            ways += w;
            cost += c;
            if ways > MAX_WAYS || cost > MAX_COST {
                return None;
            }
            if self.peek() == Some(b'|') {
                self.i += 1;
                continue;
            }
            return Some((ways, cost));
        }
    }

    /// Items, each optionally quantified, up to "|", ")" or the end.
    fn sequence(&mut self) -> Option<(i64, i64)> {
        let (mut ways, mut cost) = (1, 0);
        while self.peek().is_some_and(|c| c != b'|' && c != b')') {
            let before = self.size;
            let mut a = self.atom()?;
            if self.at_quantifier() {
                if !a.repeatable || (a.group && a.ways > 0) {
                    return None;
                }
                let (lower, upper) = self.quantifier()?;
                if a.group {
                    // PCRE2 copies a group once per repetition
                    self.size = before + (self.size - before) * (upper + 1).min(MAX_SIZE + 1);
                }
                if matches!(self.peek(), Some(b'?' | b'+')) {
                    self.i += 1; // lazy or possessive
                }
                if self.at_quantifier() {
                    return None;
                }
                if lower == 0 {
                    a.ways = 1; // the atom cannot match empty: only no repetition does
                }
            }
            // the matcher tries the item once per way to match what precedes
            // it, and the ways multiply
            cost += ways * a.cost.max(1);
            ways *= a.ways;
            if self.size > MAX_SIZE || ways > MAX_WAYS || cost > MAX_COST {
                return None;
            }
        }
        Some((ways, cost))
    }

    /// A quantifier, or something PCRE2 versions disagree on reading as one
    /// ("{" then a digit, "," or a space), starts here.
    fn at_quantifier(&self) -> bool {
        match self.peek() {
            Some(b'*' | b'+' | b'?') => true,
            Some(b'{') => self
                .p
                .get(self.i + 1)
                .is_some_and(|c| b"0123456789, \t\n\r\x0c\x0b".contains(c)),
            _ => false,
        }
    }

    /// A quantifier: "*", "+", "?" or a strict {n}, {n,} or {n,m}; upper is the
    /// largest repetition count (the lower one for an open range, 1 for "*" and "+").
    fn quantifier(&mut self) -> Option<(i64, i64)> {
        let c = self.p[self.i];
        self.i += 1;
        match c {
            b'*' | b'?' => return Some((0, 1)),
            b'+' => return Some((1, 1)),
            _ => {}
        }
        let lower = self.number()?;
        let mut upper = lower;
        if self.peek() == Some(b',') {
            self.i += 1;
            if self.i < self.p.len() && self.p[self.i] != b'}' {
                upper = self.number().filter(|&hi| hi >= lower)?;
            }
        }
        if self.peek() != Some(b'}') {
            return None;
        }
        self.i += 1;
        Some((lower, upper))
    }

    /// 1 to 5 digits up to MAX_COUNT.
    fn number(&mut self) -> Option<i64> {
        let start = self.i;
        let mut n = 0;
        while let Some(c) = self.peek().filter(|c| c.is_ascii_digit()) {
            if self.i - start >= 5 {
                break;
            }
            n = n * 10 + i64::from(c - b'0');
            self.i += 1;
        }
        let ok =
            self.i > start && n <= MAX_COUNT && !self.peek().is_some_and(|c| c.is_ascii_digit());
        ok.then_some(n)
    }

    fn atom(&mut self) -> Option<Atom> {
        self.size += 2;
        if self.at_quantifier() {
            return None; // nothing to repeat, or an unclear "{"
        }
        let c = self.p[self.i];
        self.i += 1;
        match c {
            0 => None,
            b'^' | b'$' => Some(ASSERTION),
            b'[' => self.class().then_some(CHAR),
            b'(' => self.group(),
            b'\\' => {
                let e = self.peek()?;
                self.i += 1;
                if b"dDwWsShHvVnrtfea".contains(&e) {
                    Some(CHAR)
                } else if b"bBAzZG".contains(&e) {
                    Some(ASSERTION)
                } else if e == b'x' {
                    self.hex_digits().then_some(CHAR)
                } else if (b'1'..=b'9').contains(&e) {
                    if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                        return None;
                    }
                    self.max_ref = self.max_ref.max(i64::from(e - b'0'));
                    // it matches empty when the group did
                    Some(Atom {
                        repeatable: true,
                        ways: 1,
                        ..Atom::default()
                    })
                } else {
                    is_escapable_punct(e).then_some(CHAR)
                }
            }
            _ => Some(CHAR),
        }
    }

    /// The one or two hex digits of a \xh or \xhh escape.
    fn hex_digits(&mut self) -> bool {
        if !self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
            return false;
        }
        self.i += 1;
        if self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
            self.i += 1;
        }
        true
    }

    /// What follows a "(" up to its ")".
    fn group(&mut self) -> Option<Atom> {
        let mut a = Atom {
            repeatable: true,
            group: true,
            ..Atom::default()
        };
        let mut atomic = false;
        let rest = self.rest();
        if rest.starts_with(b"?#") {
            let end = rest.iter().position(|&c| c == b')')?;
            self.i += end + 1;
            // a quantifier after a comment applies to the item before it: refuse
            return Some(ASSERTION);
        } else if rest.starts_with(b"?<=") || rest.starts_with(b"?<!") {
            self.i += 3;
            return self.lookbehind().then_some(ASSERTION);
        } else if rest.starts_with(b"?:") {
            self.i += 2;
        } else if rest.starts_with(b"?>") {
            self.i += 2;
            atomic = true;
        } else if rest.starts_with(b"?=") || rest.starts_with(b"?!") {
            self.i += 2;
            a = Atom::default();
            atomic = true;
        } else if rest.starts_with(b"?") {
            // option settings: (?i) alone, or (?i:...) as a group
            let flags = &rest[1..];
            let n = flags.iter().take_while(|c| b"imsU-".contains(c)).count();
            if n == flags.len() {
                return None;
            }
            let (on, off) = match flags[..n].iter().position(|&c| c == b'-') {
                Some(dash) => (&flags[..dash], Some(&flags[dash + 1..n])),
                None => (&flags[..n], None),
            };
            if (on.is_empty() && off.is_none())
                || off.is_some_and(<[u8]>::is_empty)
                || off.is_some_and(|off| off.contains(&b'-'))
            {
                return None;
            }
            let next = flags[n];
            self.i += 1 + n + 1;
            if next == b')' {
                return Some(ASSERTION);
            }
            if next != b':' {
                return None;
            }
        } else {
            self.groups += 1;
        }
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        let (ways, cost) = self.alternation()?;
        if self.peek() != Some(b')') {
            return None;
        }
        self.depth -= 1;
        self.i += 1;
        a.ways = ways;
        a.cost = cost + 1;
        if atomic {
            // matched at most once, never retried
            a.ways = ways.min(1);
        }
        if !a.repeatable {
            // a negative lookahead matches empty when its body does not
            a.ways = 1;
        }
        Some(a)
    }

    /// The body of a lookbehind up to its ")": alternatives of single
    /// characters and assertions, with {n} as the only quantifier, so that each
    /// alternative has a fixed length, as PCRE2 before 10.43 requires.
    fn lookbehind(&mut self) -> bool {
        let mut length = 0;
        while let Some(c) = self.peek() {
            if c == b')' {
                self.i += 1;
                return length <= 255;
            }
            if c == b'|' {
                self.i += 1;
                length = 0;
                continue;
            }
            if (c == b'(' && !self.rest().starts_with(b"(?#"))
                || (c == b'\\' && self.p.get(self.i + 1).is_some_and(u8::is_ascii_digit))
            {
                return false;
            }
            let Some(a) = self.atom() else {
                return false;
            };
            let mut width = i64::from(a.repeatable);
            if self.at_quantifier() {
                if !a.repeatable || self.p[self.i] != b'{' {
                    return false;
                }
                let Some((lower, upper)) = self.quantifier() else {
                    return false;
                };
                if lower != upper || self.at_quantifier() || self.peek() == Some(b'+') {
                    return false;
                }
                width = lower;
            }
            length += width;
            if length > 255 {
                return false;
            }
        }
        false
    }

    /// A character class after its "[" up to its "]".
    fn class(&mut self) -> bool {
        // PCRE2 refuses "[:alpha:]" and the like outside a class
        if self.peek().is_some_and(|c| b":.=".contains(&c)) {
            return false;
        }
        if self.peek() == Some(b'^') {
            self.i += 1;
        }
        let mut first = true;
        while self.i < self.p.len() {
            if self.p[self.i] == b']' && !first {
                self.i += 1;
                return true;
            }
            first = false;
            let Some((lo, is_char)) = self.class_atom() else {
                return false;
            };
            // a "-" before the "]" is a literal
            if self.i + 1 >= self.p.len() || self.p[self.i] != b'-' || self.p[self.i + 1] == b']' {
                continue;
            }
            self.i += 1;
            let Some((hi, hi_is_char)) = self.class_atom() else {
                return false;
            };
            if !is_char || !hi_is_char || lo > hi {
                return false;
            }
            // keep "-" right after a range out: PCRE2 versions differ there
            if self.i + 1 < self.p.len() && self.p[self.i] == b'-' && self.p[self.i + 1] != b']' {
                return false;
            }
        }
        false
    }

    /// One class item and whether it is a single ASCII character (its code
    /// first), which alone may end a range.
    fn class_atom(&mut self) -> Option<(u8, bool)> {
        self.size += 2;
        let b = self.p[self.i];
        self.i += 1;
        match b {
            0 => None,
            b'[' => {
                if !self.peek().is_some_and(|c| b":.=".contains(&c)) {
                    return Some((b, true));
                }
                if self.p[self.i] != b':' {
                    return None; // collating elements and equivalence classes
                }
                let after = &self.p[self.i + 1..];
                let close = after.windows(2).position(|w| w == b":]")?;
                let name = &after[..close];
                let name = name.strip_prefix(b"^").unwrap_or(name);
                if !POSIX_CLASSES.contains(&name) {
                    return None;
                }
                self.i += 1 + close + 2;
                Some((0, false))
            }
            b'\\' => {
                let e = self.peek()?;
                self.i += 1;
                if b"dDwWsShHvVnrtfeab".contains(&e) {
                    Some((0, false))
                } else if e == b'x' {
                    // a range end only when written plainly
                    self.hex_digits().then_some((0, false))
                } else if is_escapable_punct(e) {
                    Some((e, true))
                } else {
                    None
                }
            }
            // part of a UTF-8 character or a Latin-1 byte
            0x80.. => Some((0, false)),
            _ => Some((b, true)),
        }
    }
}

/// A backslash before c makes a literal.
fn is_escapable_punct(c: u8) -> bool {
    (b' '..=b'~').contains(&c) && !c.is_ascii_alphanumeric()
}
