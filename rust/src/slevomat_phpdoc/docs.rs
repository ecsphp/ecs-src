//! Slevomat's parsed doc comments for one pass of a sniff: DocCommentHelper,
//! AnnotationHelper and the parts of TypeHintHelper and NamespaceHelper that
//! read them.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::LazyLock;

use super::{NodeId, Token, Tree, fix_annotation, parse_with_newline};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::PhpcsFixer;
use crate::phpcs_names::{Imports, NameKind, content};
use crate::token::Kind;

#[derive(Clone, Debug)]
pub struct Annotation {
    /// The PhpDocTagNode.
    pub node: NodeId,
    pub name: String,
}

impl Annotation {
    pub fn is_invalid(&self, tree: &Tree) -> bool {
        tree.node(tree.value(self.node)).kind == "InvalidTagValueNode"
    }
}

/// Slevomat's ParsedDocComment.
pub struct ParsedDoc {
    pub open: usize,
    pub close: usize,
    pub tree: Tree,
    pub root: NodeId,
    pub toks: Vec<Token>,
    pub newline: String,
    pub annotations: Vec<Annotation>,
}

/// Slevomat's SniffLocalCache of parsed doc comments for one pass.
pub struct Docs<'a> {
    f: &'a PhpcsFile,
    parsed: RefCell<HashMap<usize, Option<Rc<ParsedDoc>>>>,
    imports: OnceCell<Imports<'a>>,
}

const TEMPLATE_TAGS: [&str; 6] = [
    "@template",
    "@psalm-template",
    "@phpstan-template",
    "@template-covariant",
    "@psalm-template-covariant",
    "@phpstan-template-covariant",
];

const ALIAS_TAGS: [&str; 4] = [
    "@psalm-type",
    "@phpstan-type",
    "@psalm-import-type",
    "@phpstan-import-type",
];

const MODIFIERS: [&[u8]; 11] = [
    b"final",
    b"abstract",
    b"var",
    b"public",
    b"protected",
    b"private",
    b"readonly",
    b"static",
    b"public(set)",
    b"protected(set)",
    b"private(set)",
];

pub fn is_doc_open(f: &PhpcsFile, i: usize) -> bool {
    f.doc(i) == Some(DocPart::Open)
}

/// The comment_closer of a doc comment opener.
pub fn doc_closer(f: &PhpcsFile, open: usize) -> usize {
    (open + 1..f.len())
        .find(|&i| f.doc(i) == Some(DocPart::Close))
        .unwrap_or(f.len() - 1)
}

pub fn is_modifier(f: &PhpcsFile, i: usize) -> bool {
    matches!(f.kind(i), Kind::Keyword | Kind::Ident)
        && MODIFIERS.iter().any(|m| f.orig(i).eq_ignore_ascii_case(m))
}

fn is_class_type_keyword(f: &PhpcsFile, i: usize) -> bool {
    f.is_class_like(i) && !f.is_keyword(f.prev_effective(i), b"new")
}

fn is_attribute_open(f: &PhpcsFile, i: usize) -> bool {
    f.kind(i) == Kind::AttributeStart && f.closer(i).is_some()
}

/// ClassHelper::getClassPointer.
pub fn class_pointer(f: &PhpcsFile, i: usize) -> Option<usize> {
    (0..f.len())
        .filter(|&c| f.is_class_like(c))
        .filter(|&c| {
            f.scope_closer(c)
                .filter(|&close| close > c && close > i)
                .and_then(|close| f.partner(close))
                .is_some_and(|open| open < i)
        })
        .last()
}

/// DocCommentHelper::findDocCommentOpenPointer of a token that is no part of
/// a doc comment.
pub fn doc_open_before(f: &PhpcsFile, i: usize) -> Option<usize> {
    for j in (0..i).rev() {
        if f.doc(j) == Some(DocPart::Close) {
            return (0..=j).rev().find(|&k| is_doc_open(f, k));
        }
        if f.is_any(j, &[b";", b"{", b"}"]) {
            return None;
        }
    }
    None
}

impl<'a> Docs<'a> {
    pub fn new(f: &'a PhpcsFile) -> Self {
        Docs {
            f,
            parsed: RefCell::new(HashMap::new()),
            imports: OnceCell::new(),
        }
    }

    /// DocCommentHelper::parseDocComment, or None where it fails.
    pub fn parse(&self, open: usize) -> Option<Rc<ParsedDoc>> {
        if let Some(p) = self.parsed.borrow().get(&open) {
            return p.clone();
        }
        let close = doc_closer(self.f, open);
        let doc = String::from_utf8_lossy(&content(self.f, open, close)).into_owned();
        let (parsed, toks, newline) = parse_with_newline(doc.trim());
        let p = parsed.map(|(tree, root)| {
            let annotations = tree
                .list(root, 0)
                .iter()
                .filter(|&&c| tree.node(c).kind == "PhpDocTagNode")
                .map(|&c| Annotation {
                    node: c,
                    name: tree.node(c).name.clone(),
                })
                .collect();
            Rc::new(ParsedDoc {
                open,
                close,
                tree,
                root,
                toks,
                newline,
                annotations,
            })
        });
        self.parsed.borrow_mut().insert(open, p.clone());
        p
    }

    /// AnnotationHelper::getAnnotations of a doc comment opener, only those
    /// named name unless it is empty.
    pub fn annotations(&self, open: usize, name: &str) -> Vec<Annotation> {
        let Some(p) = self.parse(open) else {
            return Vec::new();
        };
        p.annotations
            .iter()
            .filter(|a| name.is_empty() || a.name == name)
            .cloned()
            .collect()
    }

    /// Replaces target with an IdentifierTypeNode or ConstFetchNode named
    /// replacement, as AnnotationHelper::fixAnnotation. False where the
    /// printer throws, which aborts the whole file in ECS.
    pub fn fix(&self, fixer: &PhpcsFixer, open: usize, target: NodeId, replacement: &str) -> bool {
        let Some(p) = self.parse(open) else {
            return false;
        };
        let kind = p.tree.node(target).kind;
        if !matches!(kind, "IdentifierTypeNode" | "ConstFetchNode") {
            return false;
        }
        let mut tree = p.tree.clone();
        let fixed = tree.add(kind, Vec::new());
        tree.node_mut(fixed).name = replacement.to_string();
        self.fix_node(fixer, open, tree, target, fixed)
    }

    /// fix with target swapped for fixed, a node of tree: a copy of the
    /// parsed doc comment's tree with fixed added.
    pub fn fix_node(
        &self,
        fixer: &PhpcsFixer,
        open: usize,
        mut tree: Tree,
        target: NodeId,
        fixed: NodeId,
    ) -> bool {
        let Some(p) = self.parse(open) else {
            return false;
        };
        let Some(out) = fix_annotation(&mut tree, p.root, &p.toks, &p.newline, target, fixed)
        else {
            return false;
        };
        fixer.changeset(|| fixer.change(p.open, p.close, out.as_bytes()));
        true
    }

    pub fn imports(&self) -> &Imports<'a> {
        self.imports.get_or_init(|| Imports::new(self.f))
    }

    /// DocCommentHelper::isInline.
    pub fn is_inline(&self, open: usize) -> bool {
        let f = self.f;
        let next = f.next(doc_closer(f, open) + 1, |i| !f.is_space(i));
        if next.is_some_and(|n| {
            is_modifier(f, n) || is_class_type_keyword(f, n) || is_attribute_open(f, n)
        }) {
            return false;
        }
        self.parse(open)
            .is_some_and(|p| p.annotations.iter().any(|a| is_inline_var_tag(&a.name)))
    }

    /// DocCommentHelper::findDocCommentOwnerPointer.
    pub fn doc_owner(&self, open: usize) -> Option<usize> {
        if self.is_inline(open) {
            return None;
        }
        let f = self.f;
        let mut i = doc_closer(f, open) + 1;
        while i < f.len() {
            if is_doc_open(f, i) {
                return None;
            }
            if is_attribute_open(f, i) {
                i = f.closer(i).unwrap_or(i);
            } else if f.is_any_keyword(i, &[b"function", b"const"])
                || is_class_type_keyword(f, i)
                || (f.kind(i) == Kind::Variable && f.orig(i) != b"$")
            {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    /// TypeHintHelper::isTypeDefinedInAnnotation for a doc comment opener.
    pub fn is_type_defined_in_annotation(&self, open: usize, name: &str) -> bool {
        self.template_names(open).contains(name) || self.is_alias(open, name)
    }

    pub fn template_names_of(&self, open: usize) -> HashSet<String> {
        let mut out = HashSet::new();
        let Some(p) = self.parse(open) else {
            return out;
        };
        for tag in TEMPLATE_TAGS {
            for a in self.annotations(open, tag) {
                if !a.is_invalid(&p.tree) {
                    out.insert(p.tree.node(p.tree.value(a.node)).name.clone());
                }
            }
        }
        out
    }

    pub fn template_names(&self, open: usize) -> HashSet<String> {
        let f = self.f;
        let mut names = HashSet::new();
        if let Some(owner) = self.doc_owner(open) {
            if is_class_type_keyword(f, owner) {
                return self.template_names_of(open);
            }
            if f.is_keyword(owner, b"function") {
                names = self.template_names_of(open);
            }
        }
        let class_doc = class_pointer(f, open).and_then(|class| doc_open_before(f, class));
        if let Some(class_doc) = class_doc {
            names.extend(self.template_names_of(class_doc));
        }
        names
    }

    pub fn is_alias(&self, open: usize, name: &str) -> bool {
        let f = self.f;
        let class_doc = match self.doc_owner(open) {
            Some(owner) if is_class_type_keyword(f, owner) => Some(open),
            _ => class_pointer(f, open).and_then(|class| doc_open_before(f, class)),
        };
        let Some(class_doc) = class_doc else {
            return false;
        };
        let Some(p) = self.parse(class_doc) else {
            return false;
        };
        ALIAS_TAGS.iter().any(|tag| {
            self.annotations(class_doc, tag).iter().any(|a| {
                let v = p.tree.node(p.tree.value(a.node));
                match v.kind {
                    "TypeAliasTagValueNode" => v.name == name,
                    "TypeAliasImportTagValueNode" => v.imported_as == name || v.name == name,
                    _ => false,
                }
            })
        })
    }

    /// NamespaceHelper::resolveName for a constant.
    pub fn resolve_constant_name(&self, name: &str, pointer: usize) -> String {
        if name.starts_with('\\') {
            return name.to_string();
        }
        let imports = self.imports();
        if let Some(import) = imports.find(pointer, NameKind::Constant, name.as_bytes()) {
            return format!("\\{}", String::from_utf8_lossy(&import.full_name));
        }
        if let Some((first, rest)) = name.split_once('\\')
            && let Some(import) = imports.find(pointer, NameKind::Constant, first.as_bytes())
        {
            return format!("\\{}\\{rest}", String::from_utf8_lossy(&import.full_name));
        }
        if is_defined_constant(name) {
            return format!("\\{name}");
        }
        self.namespaced(name, pointer)
    }

    pub fn namespaced(&self, name: &str, pointer: usize) -> String {
        let f = self.f;
        let namespace = (0..pointer).rev().find(|&i| f.is_keyword(i, b"namespace"));
        match namespace.and_then(|ns| f.next_effective(ns + 1)) {
            Some(n) => format!("\\{}\\{name}", String::from_utf8_lossy(f.content(n))),
            None => format!("\\{name}"),
        }
    }
}

/// `(?i)^@(?:(?:phpstan|psalm)-)?var`
fn is_inline_var_tag(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let rest = lower.strip_prefix('@').unwrap_or("");
    let rest = rest
        .strip_prefix("phpstan-")
        .or_else(|| rest.strip_prefix("psalm-"))
        .unwrap_or(rest);
    lower.starts_with('@') && rest.starts_with("var")
}

/// defined() in the PHP that runs ECS, for its core and bundled extensions'
/// constants and those PHP_CodeSniffer defines.
pub fn is_defined_constant(name: &str) -> bool {
    static NAMES: LazyLock<HashSet<&str>> =
        LazyLock::new(|| CONSTANT_NAMES.split_whitespace().collect());
    matches!(
        name.to_ascii_lowercase().as_str(),
        "true" | "false" | "null"
    ) || NAMES.contains(name)
}

const CONSTANT_NAMES: &str = "
ABDAY_1 ABDAY_2 ABDAY_3 ABDAY_4 ABDAY_5 ABDAY_6 ABDAY_7 ABMON_1 ABMON_10 ABMON_11 ABMON_12
ABMON_2 ABMON_3 ABMON_4 ABMON_5 ABMON_6 ABMON_7 ABMON_8 ABMON_9 ALT_DIGITS AM_STR
ARRAY_FILTER_USE_BOTH ARRAY_FILTER_USE_KEY ASSERT_ACTIVE ASSERT_BAIL ASSERT_CALLBACK
ASSERT_EXCEPTION ASSERT_WARNING CASE_LOWER CASE_UPPER CHAR_MAX CODESET CONNECTION_ABORTED
CONNECTION_NORMAL CONNECTION_TIMEOUT COUNT_NORMAL COUNT_RECURSIVE CREDITS_ALL CREDITS_DOCS
CREDITS_FULLPAGE CREDITS_GENERAL CREDITS_GROUP CREDITS_MODULES CREDITS_QA CREDITS_SAPI CRNCYSTR
CRYPT_BLOWFISH CRYPT_EXT_DES CRYPT_MD5 CRYPT_SALT_LENGTH CRYPT_SHA256 CRYPT_SHA512
CRYPT_STD_DES CURRENCY_SYMBOL DATE_ATOM DATE_COOKIE DATE_ISO8601 DATE_ISO8601_EXPANDED
DATE_RFC1036 DATE_RFC1123 DATE_RFC2822 DATE_RFC3339 DATE_RFC3339_EXTENDED DATE_RFC7231
DATE_RFC822 DATE_RFC850 DATE_RSS DATE_W3C DAY_1 DAY_2 DAY_3 DAY_4 DAY_5 DAY_6 DAY_7
DEBUG_BACKTRACE_IGNORE_ARGS DEBUG_BACKTRACE_PROVIDE_OBJECT DECIMAL_POINT DEFAULT_INCLUDE_PATH
DIRECTORY_SEPARATOR DNS_A DNS_A6 DNS_AAAA DNS_ALL DNS_ANY DNS_CAA DNS_CNAME DNS_HINFO DNS_MX
DNS_NAPTR DNS_NS DNS_PTR DNS_SOA DNS_SRV DNS_TXT D_FMT D_T_FMT ENT_COMPAT ENT_DISALLOWED
ENT_HTML401 ENT_HTML5 ENT_IGNORE ENT_NOQUOTES ENT_QUOTES ENT_SUBSTITUTE ENT_XHTML ENT_XML1 ERA
ERA_D_FMT ERA_D_T_FMT ERA_T_FMT ERA_YEAR EXTR_IF_EXISTS EXTR_OVERWRITE EXTR_PREFIX_ALL
EXTR_PREFIX_IF_EXISTS EXTR_PREFIX_INVALID EXTR_PREFIX_SAME EXTR_REFS EXTR_SKIP E_ALL
E_COMPILE_ERROR E_COMPILE_WARNING E_CORE_ERROR E_CORE_WARNING E_DEPRECATED E_ERROR E_NOTICE
E_PARSE E_RECOVERABLE_ERROR E_STRICT E_USER_DEPRECATED E_USER_ERROR E_USER_NOTICE
E_USER_WARNING E_WARNING FALSE FILE_APPEND FILE_BINARY FILE_IGNORE_NEW_LINES
FILE_NO_DEFAULT_CONTEXT FILE_SKIP_EMPTY_LINES FILE_TEXT FILE_USE_INCLUDE_PATH FILTER_CALLBACK
FILTER_DEFAULT FILTER_FLAG_ALLOW_FRACTION FILTER_FLAG_ALLOW_HEX FILTER_FLAG_ALLOW_OCTAL
FILTER_FLAG_ALLOW_SCIENTIFIC FILTER_FLAG_ALLOW_THOUSAND FILTER_FLAG_EMAIL_UNICODE
FILTER_FLAG_EMPTY_STRING_NULL FILTER_FLAG_ENCODE_AMP FILTER_FLAG_ENCODE_HIGH
FILTER_FLAG_ENCODE_LOW FILTER_FLAG_GLOBAL_RANGE FILTER_FLAG_HOSTNAME FILTER_FLAG_IPV4
FILTER_FLAG_IPV6 FILTER_FLAG_NONE FILTER_FLAG_NO_ENCODE_QUOTES FILTER_FLAG_NO_PRIV_RANGE
FILTER_FLAG_NO_RES_RANGE FILTER_FLAG_PATH_REQUIRED FILTER_FLAG_QUERY_REQUIRED
FILTER_FLAG_STRIP_BACKTICK FILTER_FLAG_STRIP_HIGH FILTER_FLAG_STRIP_LOW FILTER_FORCE_ARRAY
FILTER_NULL_ON_FAILURE FILTER_REQUIRE_ARRAY FILTER_REQUIRE_SCALAR FILTER_SANITIZE_ADD_SLASHES
FILTER_SANITIZE_EMAIL FILTER_SANITIZE_ENCODED FILTER_SANITIZE_FULL_SPECIAL_CHARS
FILTER_SANITIZE_NUMBER_FLOAT FILTER_SANITIZE_NUMBER_INT FILTER_SANITIZE_SPECIAL_CHARS
FILTER_SANITIZE_STRING FILTER_SANITIZE_STRIPPED FILTER_SANITIZE_URL FILTER_UNSAFE_RAW
FILTER_VALIDATE_BOOL FILTER_VALIDATE_BOOLEAN FILTER_VALIDATE_DOMAIN FILTER_VALIDATE_EMAIL
FILTER_VALIDATE_FLOAT FILTER_VALIDATE_INT FILTER_VALIDATE_IP FILTER_VALIDATE_MAC
FILTER_VALIDATE_REGEXP FILTER_VALIDATE_URL FNM_CASEFOLD FNM_NOESCAPE FNM_PATHNAME FNM_PERIOD
FRAC_DIGITS GLOB_AVAILABLE_FLAGS GLOB_BRACE GLOB_ERR GLOB_MARK GLOB_NOCHECK GLOB_NOESCAPE
GLOB_NOSORT GLOB_ONLYDIR GROUPING HASH_HMAC HTML_ENTITIES HTML_SPECIALCHARS ICONV_IMPL
ICONV_MIME_DECODE_CONTINUE_ON_ERROR ICONV_MIME_DECODE_STRICT ICONV_VERSION IMAGETYPE_AVIF
IMAGETYPE_BMP IMAGETYPE_COUNT IMAGETYPE_GIF IMAGETYPE_ICO IMAGETYPE_IFF IMAGETYPE_JB2
IMAGETYPE_JP2 IMAGETYPE_JPC IMAGETYPE_JPEG IMAGETYPE_JPEG2000 IMAGETYPE_JPX IMAGETYPE_PNG
IMAGETYPE_PSD IMAGETYPE_SWC IMAGETYPE_SWF IMAGETYPE_TIFF_II IMAGETYPE_TIFF_MM IMAGETYPE_UNKNOWN
IMAGETYPE_WBMP IMAGETYPE_WEBP IMAGETYPE_XBM INF INFO_ALL INFO_CONFIGURATION INFO_CREDITS
INFO_ENVIRONMENT INFO_GENERAL INFO_LICENSE INFO_MODULES INFO_VARIABLES INI_ALL INI_PERDIR
INI_SCANNER_NORMAL INI_SCANNER_RAW INI_SCANNER_TYPED INI_SYSTEM INI_USER INPUT_COOKIE INPUT_ENV
INPUT_GET INPUT_POST INPUT_SERVER INT_CURR_SYMBOL INT_FRAC_DIGITS JSON_BIGINT_AS_STRING
JSON_ERROR_CTRL_CHAR JSON_ERROR_DEPTH JSON_ERROR_INF_OR_NAN JSON_ERROR_INVALID_PROPERTY_NAME
JSON_ERROR_NONE JSON_ERROR_NON_BACKED_ENUM JSON_ERROR_RECURSION JSON_ERROR_STATE_MISMATCH
JSON_ERROR_SYNTAX JSON_ERROR_UNSUPPORTED_TYPE JSON_ERROR_UTF16 JSON_ERROR_UTF8
JSON_FORCE_OBJECT JSON_HEX_AMP JSON_HEX_APOS JSON_HEX_QUOT JSON_HEX_TAG
JSON_INVALID_UTF8_IGNORE JSON_INVALID_UTF8_SUBSTITUTE JSON_NUMERIC_CHECK JSON_OBJECT_AS_ARRAY
JSON_PARTIAL_OUTPUT_ON_ERROR JSON_PRESERVE_ZERO_FRACTION JSON_PRETTY_PRINT JSON_THROW_ON_ERROR
JSON_UNESCAPED_LINE_TERMINATORS JSON_UNESCAPED_SLASHES JSON_UNESCAPED_UNICODE LC_ALL LC_COLLATE
LC_CTYPE LC_MESSAGES LC_MONETARY LC_NUMERIC LC_TIME LIBXML_BIGLINES LIBXML_COMPACT
LIBXML_DOTTED_VERSION LIBXML_DTDATTR LIBXML_DTDLOAD LIBXML_DTDVALID LIBXML_ERR_ERROR
LIBXML_ERR_FATAL LIBXML_ERR_NONE LIBXML_ERR_WARNING LIBXML_HTML_NODEFDTD LIBXML_HTML_NOIMPLIED
LIBXML_LOADED_VERSION LIBXML_NOBLANKS LIBXML_NOCDATA LIBXML_NOEMPTYTAG LIBXML_NOENT
LIBXML_NOERROR LIBXML_NONET LIBXML_NOWARNING LIBXML_NOXMLDECL LIBXML_NSCLEAN LIBXML_PARSEHUGE
LIBXML_PEDANTIC LIBXML_RECOVER LIBXML_SCHEMA_CREATE LIBXML_VERSION LIBXML_XINCLUDE LOCK_EX
LOCK_NB LOCK_SH LOCK_UN LOG_ALERT LOG_AUTH LOG_AUTHPRIV LOG_CONS LOG_CRIT LOG_CRON LOG_DAEMON
LOG_DEBUG LOG_EMERG LOG_ERR LOG_INFO LOG_KERN LOG_LOCAL0 LOG_LOCAL1 LOG_LOCAL2 LOG_LOCAL3
LOG_LOCAL4 LOG_LOCAL5 LOG_LOCAL6 LOG_LOCAL7 LOG_LPR LOG_MAIL LOG_NDELAY LOG_NEWS LOG_NOTICE
LOG_NOWAIT LOG_ODELAY LOG_PERROR LOG_PID LOG_SYSLOG LOG_USER LOG_UUCP LOG_WARNING MB_CASE_FOLD
MB_CASE_FOLD_SIMPLE MB_CASE_LOWER MB_CASE_LOWER_SIMPLE MB_CASE_TITLE MB_CASE_TITLE_SIMPLE
MB_CASE_UPPER MB_CASE_UPPER_SIMPLE MB_ONIGURUMA_VERSION MHASH_ADLER32 MHASH_CRC32 MHASH_CRC32B
MHASH_CRC32C MHASH_FNV132 MHASH_FNV164 MHASH_FNV1A32 MHASH_FNV1A64 MHASH_GOST MHASH_HAVAL128
MHASH_HAVAL160 MHASH_HAVAL192 MHASH_HAVAL224 MHASH_HAVAL256 MHASH_JOAAT MHASH_MD2 MHASH_MD4
MHASH_MD5 MHASH_MURMUR3A MHASH_MURMUR3C MHASH_MURMUR3F MHASH_RIPEMD128 MHASH_RIPEMD160
MHASH_RIPEMD256 MHASH_RIPEMD320 MHASH_SHA1 MHASH_SHA224 MHASH_SHA256 MHASH_SHA384 MHASH_SHA512
MHASH_SNEFRU256 MHASH_TIGER MHASH_TIGER128 MHASH_TIGER160 MHASH_WHIRLPOOL MHASH_XXH128
MHASH_XXH3 MHASH_XXH32 MHASH_XXH64 MON_1 MON_10 MON_11 MON_12 MON_2 MON_3 MON_4 MON_5 MON_6
MON_7 MON_8 MON_9 MON_DECIMAL_POINT MON_GROUPING MON_THOUSANDS_SEP MT_RAND_MT19937 MT_RAND_PHP
M_1_PI M_2_PI M_2_SQRTPI M_E M_EULER M_LN10 M_LN2 M_LNPI M_LOG10E M_LOG2E M_PI M_PI_2 M_PI_4
M_SQRT1_2 M_SQRT2 M_SQRT3 M_SQRTPI NAN NEGATIVE_SIGN NOEXPR NOSTR NULL N_CS_PRECEDES
N_SEP_BY_SPACE N_SIGN_POSN PASSWORD_ARGON2I PASSWORD_ARGON2ID
PASSWORD_ARGON2_DEFAULT_MEMORY_COST PASSWORD_ARGON2_DEFAULT_THREADS
PASSWORD_ARGON2_DEFAULT_TIME_COST PASSWORD_ARGON2_PROVIDER PASSWORD_BCRYPT
PASSWORD_BCRYPT_DEFAULT_COST PASSWORD_DEFAULT PATHINFO_ALL PATHINFO_BASENAME PATHINFO_DIRNAME
PATHINFO_EXTENSION PATHINFO_FILENAME PATH_SEPARATOR PCRE_JIT_SUPPORT PCRE_VERSION
PCRE_VERSION_MAJOR PCRE_VERSION_MINOR PEAR_EXTENSION_DIR PEAR_INSTALL_DIR PHP_BINARY PHP_BINDIR
PHP_CLI_PROCESS_TITLE PHP_CODESNIFFER_CBF PHP_CODESNIFFER_VERBOSITY PHP_CONFIG_FILE_PATH
PHP_CONFIG_FILE_SCAN_DIR PHP_DATADIR PHP_DEBUG PHP_EOL PHP_EXTENSION_DIR PHP_EXTRA_VERSION
PHP_FD_SETSIZE PHP_FLOAT_DIG PHP_FLOAT_EPSILON PHP_FLOAT_MAX PHP_FLOAT_MIN PHP_INT_MAX
PHP_INT_MIN PHP_INT_SIZE PHP_LIBDIR PHP_LOCALSTATEDIR PHP_MAJOR_VERSION PHP_MANDIR
PHP_MAXPATHLEN PHP_MINOR_VERSION PHP_OS PHP_OS_FAMILY PHP_OUTPUT_HANDLER_CLEAN
PHP_OUTPUT_HANDLER_CLEANABLE PHP_OUTPUT_HANDLER_CONT PHP_OUTPUT_HANDLER_DISABLED
PHP_OUTPUT_HANDLER_END PHP_OUTPUT_HANDLER_FINAL PHP_OUTPUT_HANDLER_FLUSH
PHP_OUTPUT_HANDLER_FLUSHABLE PHP_OUTPUT_HANDLER_PROCESSED PHP_OUTPUT_HANDLER_REMOVABLE
PHP_OUTPUT_HANDLER_START PHP_OUTPUT_HANDLER_STARTED PHP_OUTPUT_HANDLER_STDFLAGS
PHP_OUTPUT_HANDLER_WRITE PHP_PREFIX PHP_QUERY_RFC1738 PHP_QUERY_RFC3986 PHP_RELEASE_VERSION
PHP_ROUND_HALF_DOWN PHP_ROUND_HALF_EVEN PHP_ROUND_HALF_ODD PHP_ROUND_HALF_UP PHP_SAPI
PHP_SBINDIR PHP_SHLIB_SUFFIX PHP_SYSCONFDIR PHP_URL_FRAGMENT PHP_URL_HOST PHP_URL_PASS
PHP_URL_PATH PHP_URL_PORT PHP_URL_QUERY PHP_URL_SCHEME PHP_URL_USER PHP_VERSION PHP_VERSION_ID
PHP_ZTS PM_STR POSITIVE_SIGN PREG_BACKTRACK_LIMIT_ERROR PREG_BAD_UTF8_ERROR
PREG_BAD_UTF8_OFFSET_ERROR PREG_GREP_INVERT PREG_INTERNAL_ERROR PREG_JIT_STACKLIMIT_ERROR
PREG_NO_ERROR PREG_OFFSET_CAPTURE PREG_PATTERN_ORDER PREG_RECURSION_LIMIT_ERROR PREG_SET_ORDER
PREG_SPLIT_DELIM_CAPTURE PREG_SPLIT_NO_EMPTY PREG_SPLIT_OFFSET_CAPTURE PREG_UNMATCHED_AS_NULL
PSFS_ERR_FATAL PSFS_FEED_ME PSFS_FLAG_FLUSH_CLOSE PSFS_FLAG_FLUSH_INC PSFS_FLAG_NORMAL
PSFS_PASS_ON P_CS_PRECEDES P_SEP_BY_SPACE P_SIGN_POSN RADIXCHAR SCANDIR_SORT_ASCENDING
SCANDIR_SORT_DESCENDING SCANDIR_SORT_NONE SEEK_CUR SEEK_END SEEK_SET SORT_ASC SORT_DESC
SORT_FLAG_CASE SORT_LOCALE_STRING SORT_NATURAL SORT_NUMERIC SORT_REGULAR SORT_STRING STDERR
STDIN STDOUT STREAM_BUFFER_FULL STREAM_BUFFER_LINE STREAM_BUFFER_NONE STREAM_CAST_AS_STREAM
STREAM_CAST_FOR_SELECT STREAM_CLIENT_ASYNC_CONNECT STREAM_CLIENT_CONNECT
STREAM_CLIENT_PERSISTENT STREAM_CRYPTO_METHOD_ANY_CLIENT STREAM_CRYPTO_METHOD_ANY_SERVER
STREAM_CRYPTO_METHOD_SSLv23_CLIENT STREAM_CRYPTO_METHOD_SSLv23_SERVER
STREAM_CRYPTO_METHOD_SSLv2_CLIENT STREAM_CRYPTO_METHOD_SSLv2_SERVER
STREAM_CRYPTO_METHOD_SSLv3_CLIENT STREAM_CRYPTO_METHOD_SSLv3_SERVER
STREAM_CRYPTO_METHOD_TLS_CLIENT STREAM_CRYPTO_METHOD_TLS_SERVER
STREAM_CRYPTO_METHOD_TLSv1_0_CLIENT STREAM_CRYPTO_METHOD_TLSv1_0_SERVER
STREAM_CRYPTO_METHOD_TLSv1_1_CLIENT STREAM_CRYPTO_METHOD_TLSv1_1_SERVER
STREAM_CRYPTO_METHOD_TLSv1_2_CLIENT STREAM_CRYPTO_METHOD_TLSv1_2_SERVER
STREAM_CRYPTO_METHOD_TLSv1_3_CLIENT STREAM_CRYPTO_METHOD_TLSv1_3_SERVER
STREAM_CRYPTO_PROTO_SSLv3 STREAM_CRYPTO_PROTO_TLSv1_0 STREAM_CRYPTO_PROTO_TLSv1_1
STREAM_CRYPTO_PROTO_TLSv1_2 STREAM_CRYPTO_PROTO_TLSv1_3 STREAM_FILTER_ALL STREAM_FILTER_READ
STREAM_FILTER_WRITE STREAM_IGNORE_URL STREAM_IPPROTO_ICMP STREAM_IPPROTO_IP STREAM_IPPROTO_RAW
STREAM_IPPROTO_TCP STREAM_IPPROTO_UDP STREAM_IS_URL STREAM_META_ACCESS STREAM_META_GROUP
STREAM_META_GROUP_NAME STREAM_META_OWNER STREAM_META_OWNER_NAME STREAM_META_TOUCH
STREAM_MKDIR_RECURSIVE STREAM_MUST_SEEK STREAM_NOTIFY_AUTH_REQUIRED STREAM_NOTIFY_AUTH_RESULT
STREAM_NOTIFY_COMPLETED STREAM_NOTIFY_CONNECT STREAM_NOTIFY_FAILURE STREAM_NOTIFY_FILE_SIZE_IS
STREAM_NOTIFY_MIME_TYPE_IS STREAM_NOTIFY_PROGRESS STREAM_NOTIFY_REDIRECTED
STREAM_NOTIFY_RESOLVE STREAM_NOTIFY_SEVERITY_ERR STREAM_NOTIFY_SEVERITY_INFO
STREAM_NOTIFY_SEVERITY_WARN STREAM_OOB STREAM_OPTION_BLOCKING STREAM_OPTION_READ_BUFFER
STREAM_OPTION_READ_TIMEOUT STREAM_OPTION_WRITE_BUFFER STREAM_PEEK STREAM_PF_INET
STREAM_PF_INET6 STREAM_PF_UNIX STREAM_REPORT_ERRORS STREAM_SERVER_BIND STREAM_SERVER_LISTEN
STREAM_SHUT_RD STREAM_SHUT_RDWR STREAM_SHUT_WR STREAM_SOCK_DGRAM STREAM_SOCK_RAW
STREAM_SOCK_RDM STREAM_SOCK_SEQPACKET STREAM_SOCK_STREAM STREAM_URL_STAT_LINK
STREAM_URL_STAT_QUIET STREAM_USE_PATH STR_PAD_BOTH STR_PAD_LEFT STR_PAD_RIGHT
SUNFUNCS_RET_DOUBLE SUNFUNCS_RET_STRING SUNFUNCS_RET_TIMESTAMP THOUSANDS_SEP THOUSEP
TOKEN_PARSE TRUE T_ABSTRACT T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG
T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG T_AND_EQUAL T_ARRAY T_ARRAY_CAST T_AS T_ATTRIBUTE
T_BAD_CHARACTER T_BOOLEAN_AND T_BOOLEAN_OR T_BOOL_CAST T_BREAK T_CALLABLE T_CASE T_CATCH
T_CLASS T_CLASS_C T_CLONE T_CLOSE_TAG T_COALESCE T_COALESCE_EQUAL T_COMMENT T_CONCAT_EQUAL
T_CONST T_CONSTANT_ENCAPSED_STRING T_CONTINUE T_CURLY_OPEN T_DEC T_DECLARE T_DEFAULT T_DIR
T_DIV_EQUAL T_DNUMBER T_DO T_DOC_COMMENT T_DOLLAR_OPEN_CURLY_BRACES T_DOUBLE_ARROW
T_DOUBLE_CAST T_DOUBLE_COLON T_ECHO T_ELLIPSIS T_ELSE T_ELSEIF T_EMPTY
T_ENCAPSED_AND_WHITESPACE T_ENDDECLARE T_ENDFOR T_ENDFOREACH T_ENDIF T_ENDSWITCH T_ENDWHILE
T_END_HEREDOC T_ENUM T_EVAL T_EXIT T_EXTENDS T_FILE T_FINAL T_FINALLY T_FMT T_FMT_AMPM T_FN
T_FOR T_FOREACH T_FUNCTION T_FUNC_C T_GLOBAL T_GOTO T_HALT_COMPILER T_IF T_IMPLEMENTS T_INC
T_INCLUDE T_INCLUDE_ONCE T_INLINE_HTML T_INSTANCEOF T_INSTEADOF T_INTERFACE T_INT_CAST T_ISSET
T_IS_EQUAL T_IS_GREATER_OR_EQUAL T_IS_IDENTICAL T_IS_NOT_EQUAL T_IS_NOT_IDENTICAL
T_IS_SMALLER_OR_EQUAL T_LINE T_LIST T_LNUMBER T_LOGICAL_AND T_LOGICAL_OR T_LOGICAL_XOR T_MATCH
T_METHOD_C T_MINUS_EQUAL T_MOD_EQUAL T_MUL_EQUAL T_NAMESPACE T_NAME_FULLY_QUALIFIED
T_NAME_QUALIFIED T_NAME_RELATIVE T_NEW T_NS_C T_NS_SEPARATOR T_NULLSAFE_OBJECT_OPERATOR
T_NUM_STRING T_OBJECT_CAST T_OBJECT_OPERATOR T_OPEN_TAG T_OPEN_TAG_WITH_ECHO T_OR_EQUAL
T_PAAMAYIM_NEKUDOTAYIM T_PLUS_EQUAL T_POW T_POW_EQUAL T_PRINT T_PRIVATE T_PRIVATE_SET
T_PROPERTY_C T_PROTECTED T_PROTECTED_SET T_PUBLIC T_PUBLIC_SET T_READONLY T_REQUIRE
T_REQUIRE_ONCE T_RETURN T_SL T_SL_EQUAL T_SPACESHIP T_SR T_SR_EQUAL T_START_HEREDOC T_STATIC
T_STRING T_STRING_CAST T_STRING_VARNAME T_SWITCH T_THROW T_TRAIT T_TRAIT_C T_TRY T_UNSET
T_UNSET_CAST T_USE T_VAR T_VARIABLE T_WHILE T_WHITESPACE T_XOR_EQUAL T_YIELD T_YIELD_FROM
UPLOAD_ERR_CANT_WRITE UPLOAD_ERR_EXTENSION UPLOAD_ERR_FORM_SIZE UPLOAD_ERR_INI_SIZE
UPLOAD_ERR_NO_FILE UPLOAD_ERR_NO_TMP_DIR UPLOAD_ERR_OK UPLOAD_ERR_PARTIAL YESEXPR YESSTR
ZEND_DEBUG_BUILD ZEND_THREAD_SAFE";

#[cfg(test)]
mod tests {
    use super::*;

    fn file(src: &str) -> PhpcsFile {
        PhpcsFile::new(src.as_bytes().to_vec())
    }

    fn find(f: &PhpcsFile, v: &str) -> usize {
        (0..f.len()).find(|&i| f.orig(i) == v.as_bytes()).unwrap()
    }

    const CLASS: &str = "<?php\nnamespace App;\n\n/**\n * @template T\n * @phpstan-type Row array<int>\n */\nclass Foo\n{\n    /**\n     * @param int $a\n     * @param T $b\n     * @return void\n     */\n    public function run($a, $b) {}\n}\n";

    #[test]
    fn annotations() {
        let f = file(CLASS);
        let docs = Docs::new(&f);
        let open = (0..f.len()).filter(|&i| is_doc_open(&f, i)).nth(1).unwrap();
        let names: Vec<_> = docs
            .annotations(open, "")
            .into_iter()
            .map(|a| a.name)
            .collect();
        assert_eq!(names, ["@param", "@param", "@return"]);
        assert_eq!(docs.annotations(open, "@param").len(), 2);
    }

    #[test]
    fn doc_owner_and_template_names() {
        let f = file(CLASS);
        let docs = Docs::new(&f);
        let opens: Vec<_> = (0..f.len()).filter(|&i| is_doc_open(&f, i)).collect();
        assert_eq!(docs.doc_owner(opens[1]), Some(find(&f, "function")));
        assert_eq!(docs.doc_owner(opens[0]), Some(find(&f, "class")));
        assert_eq!(class_pointer(&f, opens[1]), Some(find(&f, "class")));
        assert_eq!(doc_open_before(&f, find(&f, "class")), Some(opens[0]));
        assert!(docs.is_type_defined_in_annotation(opens[1], "T"));
        assert!(docs.is_type_defined_in_annotation(opens[1], "Row"));
        assert!(!docs.is_type_defined_in_annotation(opens[1], "Foo"));
    }

    #[test]
    fn inline() {
        let f = file("<?php\n/** @var int $a */\n$a = 1;\n/** @var int */\nprivate $b;\n");
        let docs = Docs::new(&f);
        let opens: Vec<_> = (0..f.len()).filter(|&i| is_doc_open(&f, i)).collect();
        assert!(docs.is_inline(opens[0]));
        assert_eq!(docs.doc_owner(opens[0]), None);
        assert!(!docs.is_inline(opens[1]));
    }

    #[test]
    fn resolve_constant_name() {
        let f = file("<?php\nnamespace App;\nuse const Lib\\LIMIT;\nuse const Lib\\Sub;\nfoo();\n");
        let docs = Docs::new(&f);
        let at = find(&f, "foo");
        assert_eq!(docs.resolve_constant_name("LIMIT", at), "\\Lib\\LIMIT");
        assert_eq!(docs.resolve_constant_name("Sub\\X", at), "\\Lib\\Sub\\X");
        assert_eq!(docs.resolve_constant_name("PHP_EOL", at), "\\PHP_EOL");
        assert_eq!(docs.resolve_constant_name("null", at), "\\null");
        assert_eq!(docs.resolve_constant_name("MINE", at), "\\App\\MINE");
        assert_eq!(docs.resolve_constant_name("\\X", at), "\\X");
    }

    #[test]
    fn inline_var_tag() {
        assert!(is_inline_var_tag("@var"));
        assert!(is_inline_var_tag("@PHPStan-var"));
        assert!(is_inline_var_tag("@psalm-variable"));
        assert!(!is_inline_var_tag("@param"));
        assert!(!is_inline_var_tag("var"));
    }
}
