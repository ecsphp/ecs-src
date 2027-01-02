//! PHP_CodeSniffer's fixer: a sniff runs over the same file again and again
//! until it fixes nothing more.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::Rc;

use crate::lexer::lex;
use crate::phpcs::spaces_to_tabs;
use crate::phpcs_file::PhpcsFile;
use crate::stream::Stream;

/// ECS gives up on a file that still changes after so many passes.
const MAX_PASSES: usize = 100;

/// A file that grows beyond this many times its size will not settle.
const MAX_GROWTH: usize = 50;

/// The fixes of one pass, they leave the tokens as they are.
pub struct PhpcsFixer {
    file: Rc<PhpcsFile>,
    pass: usize,
    fixes: RefCell<Fixes>,
}

#[derive(Default)]
struct Fixes {
    done: HashMap<usize, Vec<u8>>,
    changeset: Option<Vec<(usize, Vec<u8>)>>,
    in_conflict: bool,
    history: HashMap<usize, Fix>,
}

/// The last fix of a token, kept across passes.
struct Fix {
    current: Vec<u8>,
    previous: Vec<u8>,
    pass: usize,
}

impl Deref for PhpcsFixer {
    type Target = PhpcsFile;

    fn deref(&self) -> &PhpcsFile {
        &self.file
    }
}

/// Runs process on the file until a pass has nothing to fix.
pub fn fix_file(s: &mut Stream, process: impl Fn(&PhpcsFixer)) -> bool {
    let original = s.phpcs_file();
    let mut file = Rc::clone(&original);
    let mut history = HashMap::new();
    let mut first_conflict = None;
    for pass in 0..MAX_PASSES {
        let fixer = PhpcsFixer {
            file: Rc::clone(&file),
            pass,
            fixes: RefCell::new(Fixes {
                history,
                ..Fixes::default()
            }),
        };
        process(&fixer);
        let fixes = fixer.fixes.into_inner();
        history = fixes.history;
        let next = render(&file, &fixes.done);
        if next.as_ref().is_none_or(|next| *next == file.src) {
            // a conflict drops fixes of this pass, the next one still can apply them
            if fixes.in_conflict {
                first_conflict.get_or_insert_with(|| Rc::clone(&file));
                continue;
            }
            return keep(s, &original, file);
        }
        let next = next.unwrap_or_default();
        if next.len() > original.src.len().max(1000) * MAX_GROWTH {
            break;
        }
        file = Rc::new(PhpcsFile::new(next));
    }
    // the fixes never agree, so keep what they made before the conflict
    first_conflict.is_some_and(|file| keep(s, &original, file))
}

fn keep(s: &mut Stream, original: &PhpcsFile, file: Rc<PhpcsFile>) -> bool {
    if file.src == original.src {
        return false;
    }
    s.replace_range(0, s.len() - 1, lex(&file.src));
    s.keep_phpcs_file(file);
    true
}

/// Runs process for each token that matches.
pub fn fix_tokens(
    s: &mut Stream,
    matches: impl Fn(&PhpcsFile, usize) -> bool,
    process: impl Fn(&PhpcsFixer, usize),
) -> bool {
    fix_file(s, |f| {
        for i in 0..f.len() {
            if matches(f, i) {
                process(f, i);
            }
        }
    })
}

fn render(file: &PhpcsFile, fixes: &HashMap<usize, Vec<u8>>) -> Option<Vec<u8>> {
    if fixes.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(file.src.len());
    for i in 0..file.len() {
        out.extend_from_slice(fixes.get(&i).map_or(file.orig(i), |v| v));
    }
    Some(out)
}

impl PhpcsFixer {
    /// The text of the token with its fix.
    pub fn text(&self, i: usize) -> Vec<u8> {
        let fixes = self.fixes.borrow();
        let in_changeset = fixes.changeset.iter().flatten().find(|(j, _)| *j == i);
        let fixed = in_changeset.map(|(_, v)| v).or_else(|| fixes.done.get(&i));
        fixed.map_or_else(|| self.orig(i).to_vec(), Vec::clone)
    }

    pub fn replace(&self, i: usize, v: impl Into<Vec<u8>>) {
        let fixes = &mut *self.fixes.borrow_mut();
        let v = v.into();
        let Some(changes) = fixes.changeset.as_mut() else {
            self.apply(fixes, i, v);
            return;
        };
        match changes.iter_mut().find(|(j, _)| *j == i) {
            Some(change) => change.1 = v,
            None => changes.push((i, v)),
        }
    }

    pub fn clear(&self, i: usize) {
        self.replace(i, b"");
    }

    pub fn append(&self, i: usize, v: &[u8]) {
        self.replace(i, [&self.text(i), v].concat());
    }

    pub fn prepend(&self, i: usize, v: &[u8]) {
        self.replace(i, [v, &self.text(i)].concat());
    }

    /// Puts v in the place of the tokens, with tabs like Slevomat's FixerHelper.
    pub fn change(&self, start: usize, end: usize, v: &[u8]) {
        (start..=end).for_each(|i| self.clear(i));
        self.replace(start, spaces_to_tabs(v));
    }

    /// Does all fixes of body, or none when one of them is refused.
    pub fn changeset(&self, body: impl FnOnce()) {
        self.fixes.borrow_mut().changeset = Some(Vec::new());
        body();
        let fixes = &mut *self.fixes.borrow_mut();
        let mut applied = Vec::new();
        for (i, v) in fixes.changeset.take().unwrap_or_default() {
            if !self.apply(fixes, i, v) {
                for i in applied {
                    fixes.done.remove(&i);
                }
                return;
            }
            applied.push(i);
        }
    }

    /// Fixer::replaceToken: a token takes one fix per pass, and one that brings
    /// back the text before the last pass ends all fixing in this pass.
    fn apply(&self, fixes: &mut Fixes, i: usize, v: Vec<u8>) -> bool {
        if fixes.in_conflict || fixes.done.contains_key(&i) {
            return false;
        }
        if let Some(fix) = fixes.history.get_mut(&i) {
            if fix.previous == v && fix.pass + 1 == self.pass {
                fixes.in_conflict = true;
                return false;
            }
            fix.previous = std::mem::replace(&mut fix.current, v.clone());
            fix.pass = self.pass;
        } else {
            let fix = Fix {
                current: v.clone(),
                previous: self.orig(i).to_vec(),
                pass: self.pass,
            };
            fixes.history.insert(i, fix);
        }
        fixes.done.insert(i, v);
        true
    }
}
