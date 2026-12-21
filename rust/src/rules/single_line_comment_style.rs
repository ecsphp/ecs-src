use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::{spans_lines, trim_space_and_stars};
use crate::token::Kind;
use crate::with_options::with_options;

/// Turns "# foo", and a "/* foo */" that ends its line and holds one line of
/// text, into "// foo".
pub struct SingleLineCommentStyle;

impl Fixer for SingleLineCommentStyle {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Comment\SingleLineCommentStyleFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Comment/SingleLineCommentStyleFixer.php")
    }

    fn priority(&self) -> i32 {
        -31
    }

    /// "comment_types": the styles to turn into "//", of "hash" and "asterisk".
    fn with_config(&self, config: &Value) -> Option<Box<dyn Fixer>> {
        let types = config.get("comment_types").and_then(Value::as_strings);
        let options = types.map_or((true, true), |t| {
            (t.contains(&"hash"), t.contains(&"asterisk"))
        });
        with_options(SingleLineCommentStyle, options, |&(hash, asterisk), s| {
            fix_with(hash, asterisk, s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(true, true, s)
    }
}

fn fix_with(hash: bool, asterisk: bool, s: &mut Stream) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        let t = s.at(i);
        if t.kind != Kind::Comment {
            continue;
        }
        let v = &t.value;
        if hash && v.starts_with(b"#") {
            let fixed = [b"//", &v[1..]].concat();
            s.set_value(i, fixed);
            changed = true;
            continue;
        }
        if !asterisk || !v.starts_with(b"/*") || v.len() < 4 {
            continue;
        }
        let content = &v[2..v.len() - 2];
        if content.windows(2).any(|w| w == b"?>") || spans_lines(content) {
            continue;
        }
        // "//" would swallow code that follows on the same line
        if i + 1 < s.len() && !(s.kind(i + 1) == Kind::Whitespace && s.at(i + 1).has_newline()) {
            continue;
        }
        let text = trim_space_and_stars(content);
        let fixed = if text.is_empty() {
            b"//".to_vec()
        } else {
            [b"// ", text].concat()
        };
        s.set_value(i, fixed);
        changed = true;
        if i + 1 < s.len() {
            let next = &s.at(i + 1).value;
            let from = next
                .iter()
                .position(|c| !matches!(c, b' ' | b'\t'))
                .unwrap_or(next.len());
            let trimmed = next[from..].to_vec();
            s.set_value(i + 1, trimmed);
        }
    }
    changed
}
