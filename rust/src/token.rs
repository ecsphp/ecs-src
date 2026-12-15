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

/// One lexical unit. Values are bytes, not `String`, so files that are not
/// valid UTF-8 round-trip byte for byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub part: Part,
    pub value: Vec<u8>,
    pub pos: usize,
}

impl Token {
    pub fn new(kind: Kind, value: impl Into<Vec<u8>>) -> Self {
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
