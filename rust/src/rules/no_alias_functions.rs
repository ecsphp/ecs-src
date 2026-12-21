use crate::calls::{called, is_global_call};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Calls functions by their main name, not by an alias.
pub struct NoAliasFunctions;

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

    fn is_candidate(&self, s: &Stream) -> bool {
        let x = s.index();
        ALIASES.iter().any(|(name, _)| x.has_word(name))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in called(s, |_| true) {
            let name = s.at(i).value.to_ascii_lowercase();
            let alias = ALIASES.binary_search_by_key(&name.as_slice(), |(alias, _)| alias);
            if let Ok(alias) = alias
                && is_global_call(s, i)
            {
                s.set_value(i, ALIASES[alias].1);
                changed = true;
            }
        }
        changed
    }
}

/// Sorted aliases with the main name of the function.
const ALIASES: &[(&[u8], &[u8])] = &[
    (b"chop", b"rtrim"),
    (b"close", b"closedir"),
    (b"diskfreespace", b"disk_free_space"),
    (b"dns_check_record", b"checkdnsrr"),
    (b"dns_get_mx", b"getmxrr"),
    (b"doubleval", b"floatval"),
    (b"fputs", b"fwrite"),
    (b"get_required_files", b"get_included_files"),
    (b"imap_create", b"imap_createmailbox"),
    (b"imap_fetchtext", b"imap_body"),
    (b"imap_header", b"imap_headerinfo"),
    (b"imap_listmailbox", b"imap_list"),
    (b"imap_listsubscribed", b"imap_lsub"),
    (b"imap_rename", b"imap_renamemailbox"),
    (b"imap_scan", b"imap_listscan"),
    (b"imap_scanmailbox", b"imap_listscan"),
    (b"ini_alter", b"ini_set"),
    (b"is_double", b"is_float"),
    (b"is_integer", b"is_int"),
    (b"is_long", b"is_int"),
    (b"is_real", b"is_float"),
    (b"is_writeable", b"is_writable"),
    (b"join", b"implode"),
    (b"key_exists", b"array_key_exists"),
    (b"magic_quotes_runtime", b"set_magic_quotes_runtime"),
    (b"pg_exec", b"pg_query"),
    (b"pos", b"current"),
    (b"session_commit", b"session_write_close"),
    (b"set_file_buffer", b"stream_set_write_buffer"),
    (b"show_source", b"highlight_file"),
    (b"sizeof", b"count"),
    (b"socket_get_status", b"stream_get_meta_data"),
    (b"socket_getopt", b"socket_get_option"),
    (b"socket_set_blocking", b"stream_set_blocking"),
    (b"socket_set_timeout", b"stream_set_timeout"),
    (b"socket_setopt", b"socket_set_option"),
    (b"strchr", b"strstr"),
    (b"stream_register_wrapper", b"stream_wrapper_register"),
    (b"user_error", b"trigger_error"),
];
