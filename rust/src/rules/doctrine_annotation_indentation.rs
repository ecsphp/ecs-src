use crate::doctrine::{Token, Type, annotation_end, edit_annotations};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Indents the lines of Doctrine annotations by their nesting.
pub struct DoctrineAnnotationIndentation;

impl Fixer for DoctrineAnnotationIndentation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationIndentationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}DoctrineAnnotation/DoctrineAnnotationIndentationFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_annotations(s, |tokens| indent(tokens))
    }
}

fn indent(tokens: &mut [Token]) {
    let mut annotations = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i].kind == Type::At {
            let Some(end) = annotation_end(tokens, i) else {
                return;
            };
            annotations.push(i..=end);
            i = end;
        }
        i += 1;
    }
    let is_line_start = |t: &Token| t.kind == Type::None && t.has_newline();
    let mut level: usize = 0;
    for i in 0..tokens.len() {
        let is_in_annotation = annotations.iter().any(|range| range.contains(&i));
        let is_before_annotation = tokens
            .get(i + 1)
            .is_some_and(|t| t.kind == Type::At && !t.has_newline());
        if !is_line_start(&tokens[i]) || !(is_in_annotation || is_before_annotation) {
            continue;
        }
        let (mut opened, mut closed) = (0, 0);
        for t in tokens[i + 1..].iter().take_while(|t| !is_line_start(t)) {
            match t.kind {
                Type::OpenParen | Type::OpenCurly => opened += 1,
                Type::CloseParen | Type::CloseCurly if opened > 0 => opened -= 1,
                Type::CloseParen | Type::CloseCurly => closed += 1,
                _ => {}
            }
        }
        let is_mixed = opened == closed && opened > 0;
        if closed > opened || is_mixed {
            level = level.saturating_sub(1);
        }
        set_indent(&mut tokens[i].content, 4 * level + 1);
        if opened > closed || is_mixed {
            level += 1;
        }
    }
}

/// Replaces the space after the last "\n" or "\n *".
fn set_indent(v: &mut Vec<u8>, width: usize) {
    let Some(br) = v.iter().rposition(|&c| c == b'\n') else {
        return;
    };
    let line = &v[br + 1..];
    let spaces = line.iter().take_while(|&&c| c == b' ').count();
    let star = usize::from(spaces > 0 && line.get(spaces) == Some(&b'*'));
    if line[spaces + star..].iter().any(|&c| c != b' ') {
        return;
    }
    let keep = if star == 1 { spaces + 1 } else { 0 };
    v.truncate(br + 1 + keep);
    v.resize(br + 1 + keep + width, b' ');
}
