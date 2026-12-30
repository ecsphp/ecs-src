use crate::calls::{called, ident, is_global_call, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Uses constants instead of functions: "pi()" -> "M_PI".
#[derive(Clone, Default)]
pub struct FunctionToConstant {
    /// The functions to replace, with "get_class_this" for "get_class($this)";
    /// None for all of them
    pub functions: Option<Vec<String>>,
}

impl Fixer for FunctionToConstant {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\FunctionToConstantFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/FunctionToConstantFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(functions) = options.get("functions").and_then(Value::as_array) {
            let functions = functions.iter().filter_map(Value::as_str);
            f.functions = Some(functions.map(str::to_string).collect());
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_any_word(&[
            b"pi",
            b"phpversion",
            b"php_sapi_name",
            b"get_called_class",
            b"get_class",
        ])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // a call gets shorter or is left alone
        for i in called(s, |_| true).into_iter().rev() {
            let Some((open, close, constant)) = self.constant_call(s, i) else {
                continue;
            };
            // comments stay
            for j in (open..=close).rev() {
                if !s.at(j).is_trivia() {
                    s.clear_and_merge_space(j);
                }
            }
            if constant.len() > 1
                && let Some(separator) =
                    s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\"))
            {
                s.clear(separator);
            }
            s.replace_range(i, i, constant);
            changed = true;
        }
        if changed {
            s.clear_empty_tokens();
        }
        changed
    }
}

impl FunctionToConstant {
    fn replaces(&self, function: &str) -> bool {
        let is_function = |functions: &Vec<String>| functions.iter().any(|f| f == function);
        self.functions.as_ref().is_none_or(is_function)
    }

    /// First and last token of the call at i, and the constant for it.
    fn constant_call(&self, s: &Stream, i: usize) -> Option<(usize, usize, Vec<Token>)> {
        let name = s.at(i).value.to_ascii_lowercase();
        if name != b"get_class" && !self.replaces(str::from_utf8(&name).ok()?) {
            return None;
        }
        let class = || {
            let this_class = Token::new(Kind::Keyword, b"static");
            vec![this_class, punct(b"::"), ident(b"class")]
        };
        let mut constant = match name.as_slice() {
            b"pi" => vec![ident(b"M_PI")],
            b"phpversion" => vec![ident(b"PHP_VERSION")],
            b"php_sapi_name" => vec![ident(b"PHP_SAPI")],
            b"get_called_class" | b"get_class" => class(),
            _ => return None,
        };
        if !is_global_call(s, i) {
            return None;
        }
        let open = s
            .next_meaningful(i)
            .filter(|&n| s.is_punct(Some(n), b"("))?;
        let close = s.match_forward(open)?;
        let (mut first, mut last) = (s.next_meaningful(open)?, s.prev_meaningful(close)?);
        let is_empty = first == close;
        if name != b"get_class" {
            return is_empty.then_some((open, close, constant));
        }
        if is_empty {
            constant[0] = ident(b"self");
            return self
                .replaces("get_class")
                .then_some((open, close, constant));
        }
        // "get_class((($this)))"
        while first < last && s.is_punct(Some(first), b"(") && s.is_punct(Some(last), b")") {
            (first, last) = (s.next_meaningful(first)?, s.prev_meaningful(last)?);
        }
        let is_this = first == last && s.at(first).value.eq_ignore_ascii_case(b"$this");
        (is_this && self.replaces("get_class_this")).then_some((open, close, constant))
    }
}
