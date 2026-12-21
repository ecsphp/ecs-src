/// Lexical category of a token, mirroring blink's `token.Kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Unknown,
    OpenTag,
    CloseTag,
    InlineHtml,
    Whitespace,
    Comment,
    DocComment,
    Variable,
    Ident,
    Keyword,
    Number,
    String,
    Punct,
    AttributeStart,
    AttributeEnd,
}

/// Place of a String token in its string literal: an interpolated string,
/// heredoc or backtick literal splits like token_get_all splits it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Whole,
    Head,
    Mid,
    Tail,
}

use std::rc::Rc;

/// One lexical unit. Values are bytes, not `String`, so files that are not
/// valid UTF-8 round-trip byte for byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub part: Part,
    pub value: Text,
    pub pos: usize,
}

impl Token {
    pub fn new(kind: Kind, value: impl Into<Text>) -> Self {
        Token {
            kind,
            part: Part::Whole,
            value: value.into(),
            pos: 0,
        }
    }

    pub fn is(&self, kind: Kind, value: &[u8]) -> bool {
        self.kind == kind && self.value == value
    }

    pub fn is_trivia(&self) -> bool {
        matches!(
            self.kind,
            Kind::Whitespace | Kind::Comment | Kind::DocComment
        )
    }

    pub fn is_comment(&self) -> bool {
        matches!(self.kind, Kind::Comment | Kind::DocComment)
    }

    /// "// ..." or "# ..."
    pub fn is_line_comment(&self) -> bool {
        self.kind == Kind::Comment && !self.value.starts_with(b"/*")
    }

    /// A name PHP accepts in a cast: int, string, array, ...
    pub fn names_cast_type(&self) -> bool {
        matches!(self.kind, Kind::Ident | Kind::Keyword)
            && matches!(
                self.value.to_ascii_lowercase().as_slice(),
                b"int"
                    | b"integer"
                    | b"bool"
                    | b"boolean"
                    | b"float"
                    | b"double"
                    | b"real"
                    | b"string"
                    | b"array"
                    | b"object"
                    | b"unset"
                    | b"binary"
            )
    }

    /// A native type: int, string, self, ...
    pub fn names_native_type(&self) -> bool {
        matches!(
            self.value.to_ascii_lowercase().as_slice(),
            b"int"
                | b"string"
                | b"bool"
                | b"float"
                | b"void"
                | b"array"
                | b"iterable"
                | b"object"
                | b"mixed"
                | b"null"
                | b"false"
                | b"true"
                | b"never"
                | b"callable"
                | b"self"
                | b"parent"
                | b"static"
        )
    }

    pub fn has_newline(&self) -> bool {
        self.value.iter().any(|c| matches!(c, b'\n' | b'\r'))
    }

    pub fn is_literal(&self) -> bool {
        self.kind == Kind::String && self.part == Part::Whole
    }

    pub fn opens_string(&self) -> bool {
        self.kind == Kind::String && matches!(self.part, Part::Whole | Part::Head)
    }

    pub fn closes_string(&self) -> bool {
        self.kind == Kind::String && matches!(self.part, Part::Whole | Part::Tail)
    }

    /// Whole, Head or Tail of a backtick (shell-exec) literal.
    pub fn is_shell_exec(&self) -> bool {
        if self.kind != Kind::String || self.value.is_empty() {
            return false;
        }
        match self.part {
            Part::Whole | Part::Head => self.value[0] == b'`',
            Part::Tail => self.value[self.value.len() - 1] == b'`',
            Part::Mid => false,
        }
    }

    /// Opens a heredoc or nowdoc (T_START_HEREDOC).
    pub fn starts_heredoc(&self) -> bool {
        let (_, rest) = split_binary_prefix(&self.value);
        self.opens_string() && rest.starts_with(b"<<<")
    }

    /// Closes a heredoc or nowdoc (T_END_HEREDOC).
    pub fn ends_heredoc(&self) -> bool {
        if self.kind != Kind::String || self.value.is_empty() {
            return false;
        }
        match self.part {
            Part::Whole => self.starts_heredoc(),
            Part::Tail => !matches!(self.value[self.value.len() - 1], b'"' | b'`'),
            _ => false,
        }
    }
}

/// Splits the binary-string prefix "b"/"B" off a string token value.
pub fn split_binary_prefix(v: &[u8]) -> (&[u8], &[u8]) {
    if v.len() > 1
        && matches!(v[0], b'b' | b'B')
        && (v[1] == b'\'' || v[1] == b'"' || (v.len() > 3 && &v[1..4] == b"<<<"))
    {
        return v.split_at(1);
    }
    (&v[..0], v)
}

/// The bytes of a token: a range of a shared buffer, usually the source of
/// the file, so lexing a file does not allocate once per token.
#[derive(Clone)]
pub struct Text {
    buf: Rc<[u8]>,
    start: u32,
    len: u32,
}

thread_local! {
    static EMPTY: Rc<[u8]> = Rc::from(&[][..]);
}

impl Text {
    /// The range start..end of buf, which the text shares.
    #[inline]
    pub fn shared(buf: &Rc<[u8]>, start: usize, end: usize) -> Self {
        assert!(start <= end && end <= buf.len() && end <= u32::MAX as usize);
        Text {
            buf: Rc::clone(buf),
            start: start as u32,
            len: (end - start) as u32,
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        self
    }

    fn edit(&mut self, f: impl FnOnce(&mut Vec<u8>)) {
        let mut v = self.to_vec();
        f(&mut v);
        *self = Text::from(v);
    }

    pub fn clear(&mut self) {
        *self = Text::default();
    }

    pub fn push(&mut self, c: u8) {
        self.edit(|v| v.push(c));
    }

    pub fn remove(&mut self, i: usize) -> u8 {
        let mut c = 0;
        self.edit(|v| c = v.remove(i));
        c
    }

    pub fn insert(&mut self, i: usize, c: u8) {
        self.edit(|v| v.insert(i, c));
    }

    pub fn truncate(&mut self, len: usize) {
        if len < self.len as usize {
            self.len = len as u32;
        }
    }

    pub fn extend_from_slice(&mut self, s: &[u8]) {
        self.edit(|v| v.extend_from_slice(s));
    }

    pub fn pop(&mut self) -> Option<u8> {
        let c = self.last().copied();
        if c.is_some() {
            self.len -= 1;
        }
        c
    }

    pub fn resize(&mut self, len: usize, c: u8) {
        self.edit(|v| v.resize(len, c));
    }

    pub fn retain(&mut self, f: impl FnMut(&u8) -> bool) {
        self.edit(|v| v.retain(f));
    }

    pub fn splice<R, I>(&mut self, range: R, with: I)
    where
        R: std::ops::RangeBounds<usize>,
        I: IntoIterator<Item = u8>,
    {
        self.edit(|v| {
            v.splice(range, with);
        });
    }
}

impl<'a> Extend<&'a u8> for Text {
    #[inline]
    fn extend<I: IntoIterator<Item = &'a u8>>(&mut self, it: I) {
        self.edit(|v| v.extend(it));
    }
}

impl Extend<u8> for Text {
    #[inline]
    fn extend<I: IntoIterator<Item = u8>>(&mut self, it: I) {
        self.edit(|v| v.extend(it));
    }
}

impl Default for Text {
    fn default() -> Self {
        Text {
            buf: EMPTY.with(Rc::clone),
            start: 0,
            len: 0,
        }
    }
}

impl std::ops::Deref for Text {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        let (start, len) = (self.start as usize, self.len as usize);
        // SAFETY: start + len stays within buf: shared() is the only
        // constructor of a partial range, and it checks it in debug builds;
        // truncate() and pop() only shrink len. The bounds check would cost
        // about a tenth of the CPU time of a run with many rules.
        unsafe { self.buf.get_unchecked(start..start + len) }
    }
}

impl std::ops::DerefMut for Text {
    fn deref_mut(&mut self) -> &mut [u8] {
        if Rc::get_mut(&mut self.buf).is_none()
            || self.start != 0
            || self.len as usize != self.buf.len()
        {
            *self = Text::from(self.to_vec());
        }
        Rc::get_mut(&mut self.buf).expect("unique")
    }
}

impl AsRef<[u8]> for Text {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl std::borrow::Borrow<[u8]> for Text {
    #[inline]
    fn borrow(&self) -> &[u8] {
        self
    }
}

impl std::fmt::Debug for Text {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}

impl PartialEq for Text {
    #[inline]
    fn eq(&self, o: &Text) -> bool {
        **self == **o
    }
}

impl Eq for Text {}

impl std::hash::Hash for Text {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        (**self).hash(h);
    }
}

impl PartialOrd for Text {
    #[inline]
    fn partial_cmp(&self, o: &Text) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Text {
    #[inline]
    fn cmp(&self, o: &Text) -> std::cmp::Ordering {
        (**self).cmp(&**o)
    }
}

impl From<&[u8]> for Text {
    fn from(s: &[u8]) -> Self {
        if s.is_empty() {
            return Text::default();
        }
        Text {
            buf: Rc::from(s),
            start: 0,
            len: s.len() as u32,
        }
    }
}

impl From<Vec<u8>> for Text {
    fn from(v: Vec<u8>) -> Self {
        Text::from(v.as_slice())
    }
}

impl From<&Vec<u8>> for Text {
    #[inline]
    fn from(v: &Vec<u8>) -> Self {
        Text::from(v.as_slice())
    }
}

impl From<&mut [u8]> for Text {
    #[inline]
    fn from(s: &mut [u8]) -> Self {
        Text::from(&*s)
    }
}

impl<const N: usize> From<&[u8; N]> for Text {
    #[inline]
    fn from(s: &[u8; N]) -> Self {
        Text::from(&s[..])
    }
}

impl<const N: usize> From<[u8; N]> for Text {
    #[inline]
    fn from(s: [u8; N]) -> Self {
        Text::from(&s[..])
    }
}

impl From<&str> for Text {
    #[inline]
    fn from(s: &str) -> Self {
        Text::from(s.as_bytes())
    }
}

impl From<String> for Text {
    #[inline]
    fn from(s: String) -> Self {
        Text::from(s.into_bytes())
    }
}

impl From<&Text> for Text {
    #[inline]
    fn from(t: &Text) -> Self {
        t.clone()
    }
}

impl From<Text> for Vec<u8> {
    fn from(t: Text) -> Self {
        t.to_vec()
    }
}

impl From<std::borrow::Cow<'_, [u8]>> for Text {
    #[inline]
    fn from(c: std::borrow::Cow<'_, [u8]>) -> Self {
        match c {
            std::borrow::Cow::Borrowed(s) => Text::from(s),
            std::borrow::Cow::Owned(v) => Text::from(v),
        }
    }
}

impl FromIterator<u8> for Text {
    #[inline]
    fn from_iter<I: IntoIterator<Item = u8>>(it: I) -> Self {
        Text::from(it.into_iter().collect::<Vec<u8>>())
    }
}

impl IntoIterator for Text {
    type Item = u8;
    type IntoIter = std::vec::IntoIter<u8>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        Vec::from(self).into_iter()
    }
}

impl<'a> IntoIterator for &'a Text {
    type Item = &'a u8;
    type IntoIter = std::slice::Iter<'a, u8>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl PartialEq<[u8]> for Text {
    #[inline]
    fn eq(&self, o: &[u8]) -> bool {
        **self == *o
    }
}

impl PartialEq<&[u8]> for Text {
    #[inline]
    fn eq(&self, o: &&[u8]) -> bool {
        **self == **o
    }
}

impl<const N: usize> PartialEq<[u8; N]> for Text {
    #[inline]
    fn eq(&self, o: &[u8; N]) -> bool {
        **self == o[..]
    }
}

impl<const N: usize> PartialEq<&[u8; N]> for Text {
    #[inline]
    fn eq(&self, o: &&[u8; N]) -> bool {
        **self == o[..]
    }
}

impl PartialEq<Vec<u8>> for Text {
    #[inline]
    fn eq(&self, o: &Vec<u8>) -> bool {
        **self == **o
    }
}

impl PartialEq<Text> for [u8] {
    #[inline]
    fn eq(&self, o: &Text) -> bool {
        *self == **o
    }
}

impl PartialEq<Text> for &[u8] {
    #[inline]
    fn eq(&self, o: &Text) -> bool {
        **self == **o
    }
}

impl<const N: usize> PartialEq<Text> for [u8; N] {
    #[inline]
    fn eq(&self, o: &Text) -> bool {
        self[..] == **o
    }
}

impl<const N: usize> PartialEq<Text> for &[u8; N] {
    #[inline]
    fn eq(&self, o: &Text) -> bool {
        self[..] == **o
    }
}

impl PartialEq<Text> for Vec<u8> {
    #[inline]
    fn eq(&self, o: &Text) -> bool {
        **self == **o
    }
}
