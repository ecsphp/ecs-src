use crate::control_spacing::{AROUND, AT_EDGE, space_lines};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

/// Puts a blank line around if, for, switch, try, ..., but none at the edges of a block.
pub struct BlockControlStructureSpacing;

impl Fixer for BlockControlStructureSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/BlockControlStructureSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let defaults = Options::default();
        let options = Options {
            before: sniff_properties::int(options, "linesCountBefore", defaults.before),
            before_first: sniff_properties::int(
                options,
                "linesCountBeforeFirst",
                defaults.before_first,
            ),
            after: sniff_properties::int(options, "linesCountAfter", defaults.after),
            after_last: sniff_properties::int(options, "linesCountAfterLast", defaults.after_last),
            structures: keywords(options, "controlStructures"),
        };
        with_options(BlockControlStructureSpacing, options, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&Options::default(), s)
    }
}

struct Options {
    before: i64,
    before_first: i64,
    after: i64,
    after_last: i64,
    /// The keywords to look at, all of them when there are none.
    structures: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            before: AROUND,
            before_first: AT_EDGE,
            after: AROUND,
            after_last: AT_EDGE,
            structures: Vec::new(),
        }
    }
}

/// The trimmed strings of a list of keywords, none when it is no list.
pub(super) fn keywords(options: &Value, key: &str) -> Vec<String> {
    let items = options.get(key).and_then(Value::as_array).unwrap_or(&[]);
    let names = items.iter().filter_map(Value::as_str);
    names.map(|name| name.trim().to_string()).collect()
}

/// The keyword is one to look at.
pub(super) fn is_listed(listed: &[String], keyword: &[u8]) -> bool {
    listed.is_empty() || listed.iter().any(|name| name.as_bytes() == keyword)
}

fn fix_with(options: &Options, s: &mut Stream) -> bool {
    const STRUCTURES: &[&[u8]] = &[
        b"if", b"do", b"while", b"for", b"foreach", b"switch", b"try",
    ];
    space_lines(s, |lines, i| {
        let s = lines.s;
        if s.kind(i) != Kind::Keyword {
            return;
        }
        let keyword = s.at(i).value.to_ascii_lowercase();
        let is_structure = STRUCTURES.contains(&keyword.as_slice()) && s.do_of_while(i).is_none();
        if (is_structure || lines.is_case(i)) && is_listed(&options.structures, &keyword) {
            lines.check_before_with(i, options.before, |_| options.before_first);
            lines.check_after_with(i, options.after, |_, _| options.after_last);
        }
    })
}
