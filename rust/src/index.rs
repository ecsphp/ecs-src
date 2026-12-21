//! Which token kinds and words a stream holds, so a rule can skip a file that
//! cannot concern it without walking its tokens. Port of blink's
//! `internal/tokens/index.go`, like PHP-CS-Fixer's Tokens::isTokenKindFound.

use crate::token::{Kind, Token};

/// Filter size in 64-bit words: 8192 bits keep false positives around 1% for
/// a file of a thousand distinct words.
const WORDS: usize = 128;

/// May answer "present" for a word that is not there, never the reverse:
/// words go into a Bloom filter, and a word with a non-ASCII byte makes every
/// has_word answer true.
pub struct Index {
    kinds: u32,
    non_ascii: bool,
    words: [u64; WORDS],
}

impl Index {
    pub fn new(toks: &[Token]) -> Self {
        let mut x = Index {
            kinds: 0,
            non_ascii: false,
            words: [0; WORDS],
        };
        for t in toks {
            x.kinds |= 1 << t.kind as u32;
            if t.kind != Kind::Ident && t.kind != Kind::Keyword {
                continue;
            }
            let Some(h) = word_hash(&t.value) else {
                x.non_ascii = true;
                continue;
            };
            let (a, b) = word_bits(h);
            x.words[a / 64] |= 1 << (a % 64);
            x.words[b / 64] |= 1 << (b % 64);
        }
        x
    }

    /// A token of kind k is in the stream.
    pub fn has_kind(&self, k: Kind) -> bool {
        self.kinds & (1 << k as u32) != 0
    }

    /// An Ident or Keyword token may spell w, ignoring ASCII case. A false
    /// answer is certain; a true one may not be.
    pub fn has_word(&self, w: &[u8]) -> bool {
        if self.non_ascii {
            return true;
        }
        let Some(h) = word_hash(w) else {
            return true;
        };
        let (a, b) = word_bits(h);
        self.words[a / 64] & (1 << (a % 64)) != 0 && self.words[b / 64] & (1 << (b % 64)) != 0
    }

    /// has_word holds for one of ws.
    pub fn has_any_word(&self, ws: &[&[u8]]) -> bool {
        ws.iter().any(|w| self.has_word(w))
    }
}

/// FNV-1a over w with ASCII letters lowercased, None when w is not all ASCII.
fn word_hash(w: &[u8]) -> Option<u64> {
    let mut h: u64 = 14695981039346656037;
    for &c in w {
        if c >= 0x80 {
            return None;
        }
        h ^= u64::from(c.to_ascii_lowercase());
        h = h.wrapping_mul(1099511628211);
    }
    Some(h)
}

/// The word's two filter bits, from two halves of its hash.
fn word_bits(h: u64) -> (usize, usize) {
    let bits = (WORDS * 64) as u64;
    ((h % bits) as usize, ((h >> 32) % bits) as usize)
}
