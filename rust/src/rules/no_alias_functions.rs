use crate::calls::{called, is_global_call};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

type Alias = (&'static [u8], &'static [u8]);

/// Calls functions by their main name, not by an alias.
#[derive(Clone)]
pub struct NoAliasFunctions {
    /// Sorted aliases of the configured sets with the main name of the function.
    aliases: Vec<Alias>,
}

impl Default for NoAliasFunctions {
    fn default() -> Self {
        NoAliasFunctions::of_sets(&["@internal", "@IMAP", "@pg"])
    }
}

impl NoAliasFunctions {
    fn of_sets(names: &[&str]) -> Self {
        let mut aliases: Vec<Alias> = Vec::new();
        for name in names {
            let wanted = SETS.iter().filter(|set| *name == "@all" || set.0 == *name);
            aliases.extend(wanted.flat_map(|set| set.1));
            if *name == "@all" {
                break;
            }
        }
        aliases.sort();
        aliases.dedup();
        NoAliasFunctions { aliases }
    }
}

impl Fixer for NoAliasFunctions {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\NoAliasFunctionsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/NoAliasFunctionsFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let names: Vec<&str> = match options.get("sets") {
            Some(Value::Array(sets)) => sets.iter().filter_map(Value::as_str).collect(),
            // a PHP list with gaps, as array_diff gives, is dumped as an object
            Some(Value::Object(sets)) => sets.iter().filter_map(|set| set.1.as_str()).collect(),
            _ => return Some(Box::new(self.clone())),
        };
        Some(Box::new(NoAliasFunctions::of_sets(&names)))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let x = s.index();
        self.aliases.iter().any(|(name, _)| x.has_word(name))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in called(s, |_| true) {
            let name = s.at(i).value.to_ascii_lowercase();
            let alias = self
                .aliases
                .binary_search_by_key(&name.as_slice(), |(alias, _)| alias);
            let Ok(alias) = alias else {
                continue;
            };
            let main = self.aliases[alias].1;
            // mktime() is time() only without arguments
            let takes_arguments = main == b"time"
                && !s.is_punct(s.next_meaningful(i).and_then(|o| s.next_meaningful(o)), b")");
            if is_global_call(s, i) && !takes_arguments {
                s.set_value(i, main);
                changed = true;
            }
        }
        changed
    }
}

/// The sets of PHP-CS-Fixer, in its order.
const SETS: &[(&str, &[Alias])] = &[
    (
        "@internal",
        &[
            (b"diskfreespace", b"disk_free_space"),
            (b"dns_check_record", b"checkdnsrr"),
            (b"dns_get_mx", b"getmxrr"),
            (b"session_commit", b"session_write_close"),
            (b"stream_register_wrapper", b"stream_wrapper_register"),
            (b"set_file_buffer", b"stream_set_write_buffer"),
            (b"socket_set_blocking", b"stream_set_blocking"),
            (b"socket_get_status", b"stream_get_meta_data"),
            (b"socket_set_timeout", b"stream_set_timeout"),
            (b"socket_getopt", b"socket_get_option"),
            (b"socket_setopt", b"socket_set_option"),
            (b"chop", b"rtrim"),
            (b"close", b"closedir"),
            (b"doubleval", b"floatval"),
            (b"fputs", b"fwrite"),
            (b"get_required_files", b"get_included_files"),
            (b"ini_alter", b"ini_set"),
            (b"is_double", b"is_float"),
            (b"is_integer", b"is_int"),
            (b"is_long", b"is_int"),
            (b"is_real", b"is_float"),
            (b"is_writeable", b"is_writable"),
            (b"join", b"implode"),
            (b"key_exists", b"array_key_exists"),
            (b"magic_quotes_runtime", b"set_magic_quotes_runtime"),
            (b"pos", b"current"),
            (b"show_source", b"highlight_file"),
            (b"sizeof", b"count"),
            (b"strchr", b"strstr"),
            (b"user_error", b"trigger_error"),
        ],
    ),
    (
        "@IMAP",
        &[
            (b"imap_create", b"imap_createmailbox"),
            (b"imap_fetchtext", b"imap_body"),
            (b"imap_header", b"imap_headerinfo"),
            (b"imap_listmailbox", b"imap_list"),
            (b"imap_listsubscribed", b"imap_lsub"),
            (b"imap_rename", b"imap_renamemailbox"),
            (b"imap_scan", b"imap_listscan"),
            (b"imap_scanmailbox", b"imap_listscan"),
        ],
    ),
    (
        "@ldap",
        &[
            (b"ldap_close", b"ldap_unbind"),
            (b"ldap_modify", b"ldap_mod_replace"),
        ],
    ),
    (
        "@mysqli",
        &[
            (b"mysqli_execute", b"mysqli_stmt_execute"),
            (b"mysqli_set_opt", b"mysqli_options"),
            (b"mysqli_escape_string", b"mysqli_real_escape_string"),
        ],
    ),
    (
        "@pg",
        &[
            (b"pg_exec", b"pg_query"),
        ],
    ),
    (
        "@oci",
        &[
            (b"oci_free_cursor", b"oci_free_statement"),
        ],
    ),
    (
        "@odbc",
        &[
            (b"odbc_do", b"odbc_exec"),
            (b"odbc_field_precision", b"odbc_field_len"),
        ],
    ),
    (
        "@mbreg",
        &[
            (b"mbereg", b"mb_ereg"),
            (b"mbereg_match", b"mb_ereg_match"),
            (b"mbereg_replace", b"mb_ereg_replace"),
            (b"mbereg_search", b"mb_ereg_search"),
            (b"mbereg_search_getpos", b"mb_ereg_search_getpos"),
            (b"mbereg_search_getregs", b"mb_ereg_search_getregs"),
            (b"mbereg_search_init", b"mb_ereg_search_init"),
            (b"mbereg_search_pos", b"mb_ereg_search_pos"),
            (b"mbereg_search_regs", b"mb_ereg_search_regs"),
            (b"mbereg_search_setpos", b"mb_ereg_search_setpos"),
            (b"mberegi", b"mb_eregi"),
            (b"mberegi_replace", b"mb_eregi_replace"),
            (b"mbregex_encoding", b"mb_regex_encoding"),
            (b"mbsplit", b"mb_split"),
        ],
    ),
    (
        "@openssl",
        &[
            (b"openssl_get_publickey", b"openssl_pkey_get_public"),
            (b"openssl_get_privatekey", b"openssl_pkey_get_private"),
        ],
    ),
    (
        "@sodium",
        &[
            (b"sodium_crypto_scalarmult_base", b"sodium_crypto_box_publickey_from_secretkey"),
        ],
    ),
    (
        "@exif",
        &[
            (b"read_exif_data", b"exif_read_data"),
        ],
    ),
    (
        "@ftp",
        &[
            (b"ftp_quit", b"ftp_close"),
        ],
    ),
    (
        "@posix",
        &[
            (b"posix_errno", b"posix_get_last_error"),
        ],
    ),
    (
        "@pcntl",
        &[
            (b"pcntl_errno", b"pcntl_get_last_error"),
        ],
    ),
    (
        "@time",
        &[
            (b"mktime", b"time"),
            (b"gmmktime", b"time"),
        ],
    ),
];
