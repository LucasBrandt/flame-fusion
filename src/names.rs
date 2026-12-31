// Turning Rust names into Ruby names, and other small text helpers.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use crate::unicode::in_name;

pub fn indent(s: &str) -> String {
    let lines: Vec<String> = s.split('\n').map(|l| if l.is_empty() { String::new() } else { format!("  {}", l) }).collect();
    lines.join("\n")
}

pub fn or_nil(s: String) -> String {
    if s.is_empty() { "nil".to_string() } else { s }
}

pub fn is_word(s: &str) -> bool {
    let mut first = true;
    for c in s.chars() {
        let ok = c == '_' || c.is_ascii_alphabetic() || (!first && c.is_ascii_digit());
        if !ok {
            return false;
        }
        first = false;
    }
    !s.is_empty()
}

// A name for a block's parameter that `inside`, which goes in the block, does not mean anything by.
pub fn free_name(name: &str, inside: &str) -> String {
    let mut out = name.to_string();
    while inside.split(|c: char| !in_name(c)).any(|w| w == out) {
        out.push('_');
    }
    out
}

// Is this variable used in here?
pub fn mentions(text: &str, name: &str) -> bool {
    text.split(|c: char| !in_name(c)).any(|w| w == name)
}

// `return if x` is a modifier in Ruby, not a value.
pub fn jump_value(s: String) -> String {
    if ["if ", "while ", "case "].iter().any(|w| s.starts_with(w)) { format!("({})", s) } else { s }
}

// (Lists of characters that have a name are looked for faster than those written out in place.)
const GAPS: [char; 2] = [' ', '\n'];
const SIGNS: [char; 4] = ['-', '!', '~', '+'];

// Parenthesise unless the text is already a single operand.
pub fn atom(s: &str) -> String {
    if !s.contains(&GAPS) {
        return if s.starts_with(&SIGNS) { format!("({})", s) } else { s.to_string() };
    }
    let mut depth = 0;
    let mut quoted = false;
    let mut escaped = false;
    let mut first = true;
    let mut gap = false;
    let lambda = s.starts_with("->");
    for c in s.chars() {
        // `xs.map { ... }` is one operand; any other top-level space means an operator or keyword.
        if gap {
            if c != '{' || lambda {
                return format!("({})", s);
            }
            gap = false;
        }
        if escaped {
            escaped = false;
            continue;
        }
        if first && SIGNS.contains(&c) {
            return format!("({})", s);
        }
        first = false;
        match c {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '(' | '[' | '{' if !quoted => depth += 1,
            ')' | ']' | '}' if !quoted => depth -= 1,
            ' ' | '\n' if !quoted && depth == 0 => gap = true,
            _ => {}
        }
    }
    s.to_string()
}

// What needs escaping, short of what is not ASCII.
const SPECIAL: [char; 36] = [
    '\0', '\x01', '\x02', '\x03', '\x04', '\x05', '\x06', '\x07', '\x08', '\t', '\n', '\x0b', '\x0c', '\r', '\x0e', '\x0f', '\x10', '\x11', '\x12', '\x13', '\x14', '\x15',
    '\x16', '\x17', '\x18', '\x19', '\x1a', '\x1b', '\x1c', '\x1d', '\x1e', '\x1f', '\x7f', '\\', '"', '#',
];

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    let bytes = s.as_bytes();
    let mut from = 0;
    for (k, _) in s.match_indices(&SPECIAL) {
        push_plain(&s[from..k], &mut out);
        let next = if k + 1 < bytes.len() { bytes[k + 1] } else { b' ' };
        match bytes[k] {
            b'\n' => out.push_str("\\n"),
            b'\t' => out.push_str("\\t"),
            b'\r' => out.push_str("\\r"),
            // `\01` would be octal.
            b'\0' => out.push_str(if next.is_ascii_digit() { "\\u0000" } else { "\\0" }),
            b'\\' => out.push_str("\\\\"),
            b'"' => out.push_str("\\\""),
            b'#' => out.push_str(if b"{$@".contains(&next) { "\\#" } else { "#" }),
            c => out.push_str(&format!("\\u{{{:x}}}", c)),
        }
        from = k + 1;
    }
    push_plain(&s[from..], &mut out);
    out
}

fn push_plain(s: &str, out: &mut String) {
    if s.is_ascii() {
        out.push_str(s);
        return;
    }
    for c in s.chars() {
        if c.is_control() || c >= crate::places::FIRST_MARK { out.push_str(&format!("\\u{{{:x}}}", c as u32)) } else { out.push(c) }
    }
}

pub fn quoted(s: &str) -> String {
    format!("\"{}\"", escape(s))
}

pub fn char_lit(c: char) -> String {
    let s = c.to_string();
    if is_word(&s) { format!(":{}", s) } else { format!(":\"{}\"", escape(&s)) }
}

fn is_keyword(name: &str) -> bool {
    [
        "alias", "and", "begin", "BEGIN", "case", "class", "def", "do", "end", "END", "ensure", "module", "next",
        "__FILE__", "__LINE__", "__ENCODING__", "nil", "not", "or", "redo", "rescue", "retry", "then", "undef", "unless", "until", "when", "yield", "defined", "elsif",
        "__method__", "raise", "catch", "throw", "puts", "print", "method", "lambda", "proc", "it", "self", "super",
        "exit", "in", "if", "else", "for", "while", "return", "break", "true", "false",
    ]
    .contains(&name)
}

// `r#type`, as opposed to `r#1`: a macro's own `r`.
pub fn is_raw(name: &str) -> bool {
    name.starts_with("r#") && !name[2..].starts_with(|c: char| c.is_ascii_digit())
}

pub fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

// The 1 of `_1`, as the second field of a tuple is called. (One that somebody named so is `r#_1`.)
pub fn position(field: &str) -> Option<&str> {
    field.strip_prefix('_').filter(|n| is_digits(n))
}

// How the runtime is told which field: `1` or `:name`.
pub fn field_key(field: &str) -> String {
    position(field).map_or_else(|| format!(":{}", ident(field)), str::to_string)
}

pub fn named_field(name: String) -> String {
    if position(&name).is_some() { format!("r#{}", name) } else { name }
}

// `_1` is what a block is given.
fn is_numbered(name: &str) -> bool {
    name.len() == 2 && name.starts_with('_') && name.ends_with(|c: char| c.is_ascii_digit() && c != '0')
}

// `class` becomes `class_`, so what is called `class_` has to be `class__`.
fn evading(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let bare = name.trim_end_matches('_');
    if taken(name) || bare.len() < name.len() && bare != "self" && taken(bare) { format!("{}_", name) } else { name.to_string() }
}

// Local and field names: only Ruby's keywords need dodging. `x#3` is a macro's own `x`.
pub fn ident(name: &str) -> String {
    if position(name).is_some() {
        return name.to_string();
    }
    let name = if is_raw(name) { &name[2..] } else { name };
    let name = match name.find('#') {
        Some(i) => &name[..i],
        None => name,
    };
    // A capital would make it a constant. (And a `_A` next to it moves on: fields have only this.)
    if name.trim_start_matches('_').starts_with(|c: char| c.is_uppercase()) {
        return format!("_{}", name);
    }
    evading(name, |n| is_keyword(n) || is_numbered(n))
}

// What every object of the runtime's answers to already, so that a field needs another way in.
pub fn is_object_method(name: &str) -> bool {
    [
        "part", "take_part", "copy_part", "with_parts", "trade_part", "adopt_part", "hollow", "husk", "put_in", "look_in",
        "bit_dup", "clamp", "class", "clone", "cmp", "deep_dup", "define_singleton_method", "discr_key", "display", "dup", "enum_for",
        "extend", "fmt", "fmt_debug", "freeze", "hash", "hash_into", "inspect", "instance_eval",
        "allocate", "deconstruct", "deconstruct_keys", "order_key", "replace",
        "initialize", "initialize_clone", "initialize_copy", "initialize_dup", "respond_to_missing", // private, whoever writes them "instance_exec", "instance_variable_get",
        "instance_variable_set", "instance_variables", "itself", "method", "methods", "move_out", "object_id", "partial_cmp",
        "private_methods", "protected_methods", "public_method", "public_methods", "public_send", "ref_at",
        "remove_instance_variable", "send", "singleton_class", "singleton_method", "singleton_methods", "source", "tap", "then",
        "thaw", "to_enum", "to_s", "yield_self", "discr",
    ]
    .contains(&name) || name.starts_with("__")
}

// Method names the runtime or Ruby itself relies on.
pub fn method_ident(name: &str) -> String {
    let taken = [
        "part", "take_part", "copy_part", "with_parts", "trade_part", "adopt_part", "hollow", "husk", "put_in", "look_in", "debug_names", "shown_names",
        "method_added", "const_added", "singleton_method_added", "singleton_method_removed", "singleton_method_undefined", "respond_to_missing", "instance_variables_to_inspect",
        "initialize_clone", "initialize_dup",
        "class", "hash", "send", "inspect", "to_s", "freeze", "dup", "method", "methods", "object_id", "display",
        "then", "tap", "extend", "initialize", "replace", "ref_at", "discr", "instance_variable_get", "deconstruct",
        "deconstruct_keys", "allocate", "raise", "catch", "throw", "puts", "print", "public_send", "fields", "itself",
        "singleton_class", "deep_dup", "bit_dup", "thaw", "initialize_copy", "instance_variables", "is_a", "respond_to", "move_out",
        "order_key", "drop_fields", "__id__", "__send__", "define_singleton_method", "instance_exec", "instance_variable_set",
        "method_missing", "define_fields", "write_fields", "field_names", "positional", "rust_name", "specialize", "named_in_rust",
        "to_ary", "to_hash", "to_int", "to_io", "to_open", "to_path", "to_proc", "to_regexp", "to_str", // Ruby asks anybody for these
        "tuple_fields", "inherited", "constants", "const_set", "attr_reader", "attr_writer", "instance_methods",
        "instance_method", "remove_instance_variable", "module_eval", "clamp", "debug", "variant", "tuple", "unit", "named", "name", "define_method", "private",
        "public", "include", "loop", "exit", "sleep", "rand", "format", "eql", "equal", "clone", "frozen", "coerce",
        "instance_eval", "class_eval", "source", "cmp", "partial_cmp", "fmt", "fmt_debug", "hash_into", "discr_key", "root", "cmp_", "is_a", "const_get", "superclass", "ancestors", "enum_for", "to_enum", "source_default",
    ];
    let name = name.trim_start_matches("r#");
    evading(name, |n| is_numbered(n) || n == "_0" || taken.contains(&n) || is_keyword(n))
}

// The runtime, and those parts of it that only some programs need, in this order: `work` says which.
pub const RUNTIME: [(&str, &str); 17] = [
    ("rust", include_str!("../runtime/rust.rb")),
    ("memory", include_str!("../runtime/memory.rb")),
    ("test", include_str!("../runtime/test.rb")),
    ("closures", include_str!("../runtime/closures.rb")),
    ("folds", include_str!("../runtime/folds.rb")),
    ("zips", include_str!("../runtime/zips.rb")),
    ("iters", include_str!("../runtime/iters.rb")),
    ("drops", include_str!("../runtime/drops.rb")),
    ("sort", include_str!("../runtime/sort.rb")),
    ("selves", include_str!("../runtime/selves.rb")),
    ("orders", include_str!("../runtime/orders.rb")),
    ("cells", include_str!("../runtime/cells.rb")),
    ("refresh", include_str!("../runtime/refresh.rb")),
    ("btree", include_str!("../runtime/btree.rb")),
    ("growth", include_str!("../runtime/growth.rb")),
    ("heap", include_str!("../runtime/heap.rb")),
    ("os", include_str!("../runtime/os.rb")),
];

fn begins_line(text: &str, at: usize) -> bool {
    let mut at = at;
    while at > 0 && text.as_bytes()[at - 1] == b' ' {
        at -= 1;
    }
    at == 0 || text.as_bytes()[at - 1] == b'\n'
}

// Whether the runtime defines a method of this name anywhere. (Those of `heap` are its own business.)
fn in_runtime(name: &str) -> bool {
    static NAMES: OnceLock<HashSet<&str>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let parts = || RUNTIME.iter().filter(|(name, _)| *name != "heap").map(|(_, part)| *part);
        let defined = parts().flat_map(|part| part.split("def ").skip(1)).map(|rest| rest.trim_start_matches("self.")).map(|rest| &rest[..rest.find([' ', '(', '\n', '?', '!', '=', '.', ';', '[', '#', '<', '>', '+', '-', '*', '/', '%', '&', '|', '^', '~', '"', '`', ')', ',', ':']).unwrap_or(rest.len())]);
        let readers = parts().flat_map(|part| part.match_indices("attr_").map(move |(at, _)| (part, at))).filter(|(part, at)| begins_line(part, *at));
        let readers = readers.map(|(part, at)| &part[at..]).map(|rest| &rest[..rest.find('\n').unwrap_or(rest.len())]);
        let read = readers.flat_map(|line| line.split(" #").next().unwrap().split(':').skip(1)).map(|word| word.trim_end_matches([',', ' ']));
        defined.chain(read).collect()
    });
    names.contains(name)
}

// What the runtime calls on a pointer, or on anything that may be one.
pub const OF_POINTERS: [&str; 66] = [
    "addr", "address", "align_behind", "align_offset", "aligned", "at", "behind", "between", "byte_sub", "cast", "cell", "code", "copied_whole", "copy_from", "copy_numbers", "copy_pieces", "drop_in_place",
    "drop_items", "empty_field", "extra", "field", "is_null", "item", "len", "linked", "live", "lost", "map_addr", "mem", "move", "narrow", "nowhere", "offset", "offset_from", "one_object", "owner", "peek",
    "place", "poke", "ptr_mut", "put_pieces", "raw", "read", "replace", "same_place", "second", "settle", "size_behind", "slice", "slice_at", "slice_of", "stretch", "sub", "swap", "swap_with", "taken", "type",
    "unsize", "unwrapped", "with_addr", "wrapped", "wrapping", "wrapping_add", "wrapping_sub", "write", "write_bytes",
];

// Methods on Ruby's own classes must not shadow the ones that are already there.
pub fn core_method_ident(name: &str) -> String {
    let taken = [
        "__id__", "__send__", "allocate", "make", "name", "new", "abs", "abs2", "add", "angle", "append", "append_all", "append_as_bytes", "arg",
        "arity", "as_chunks_mut", "as_i128", "as_i16", "as_i32", "as_i64", "as_i8", "as_isize", "as_mut_ptr",
        "as_ptr", "as_rchunks_mut", "as_u128", "as_u16", "as_u32", "as_u64", "as_u8", "as_usize", "assoc",
        "at", "at_unchecked", "at_unchecked_ref", "b", "binary_search", "binary_search_by",
        "binary_search_by_key", "binding", "bit_length", "bits_of", "bounds", "bsearch", "bsearch_index",
        "byte_fetch", "byte_get", "byte_slice", "bytes_at", "byteindex", "byterindex", "bytes", "bytesize", "byteslice", "bytesplice", "call",
        "capitalize", "casecmp", "ceil", "ceil_f", "ceildiv", "center", "chain", "char_indices", "chars",
        "chars_iter", "chomp", "chop", "chr", "chunk", "chunk_by", "chunk_by_mut", "chunk_views",
        "chunk_while", "chunks", "chunks_exact", "chunks_exact_mut", "chunks_mut", "clamp", "classify",
        "clear", "codepoints", "collect", "collect_concat", "combination", "compact", "compare_by_identity",
        "concat", "conj", "conjugate", "contains", "copy_from_slice", "count", "count_ones", "count_zeros",
        "crypt", "curry", "cycle", "deconstruct", "dedup", "deep_dup", "default", "default_proc",
        "define_singleton_method", "delete", "delete_at", "delete_if", "delete_prefix", "delete_suffix",
        "denominator", "detect", "difference", "dig", "digits", "disjoint", "div", "div_ceil", "div_euclid",
        "divide", "divmod", "downcase", "downto", "drain", "drain_all", "drain_bytes", "drop", "drop_while",
        "dump", "dup", "each", "each_byte", "each_char", "each_codepoint", "each_cons", "each_entry",
        "each_grapheme_cluster", "each_index", "each_key", "each_line", "each_pair", "each_slice",
        "each_value", "each_with_index", "each_with_object", "encode", "encoding", "ends_with", "entries",
        "entry", "except", "f32", "fdiv", "fetch", "fetch_values", "fill", "fill_with", "filter",
        "filter_map", "find", "find_all", "find_index", "find_pat", "first", "first_chunk_mut", "first_mut",
        "first_mut_ref", "first_opt", "flat_map", "flat_mut", "flatten", "floor", "floor_f", "force_encoding",
        "gcd", "gcdlcm", "get", "get_disjoint", "get_disjoint_ref", "get_key_value", "get_mut", "get_mut_ref",
        "get_range", "get_slice", "getbyte", "grapheme_clusters", "grep", "grep_v", "group_by", "grouped",
        "gsub", "hash", "hex", "i", "i128", "i16", "i32", "i64", "i8", "id2name", "imag", "imaginary",
        "index", "initialize", "inject", "insert", "insert_at", "insert_byte", "instance_exec",
        "instance_variable_set", "intern", "intersection", "invert", "is_char_boundary", "is_digit",
        "is_sorted", "isize", "iter", "iter_mut", "iter_mut_ref", "join", "join_slices", "keep_if", "key",
        "keys", "last", "last_chunk_mut", "last_mut", "last_mut_ref", "last_opt", "lazy", "lcm",
        "leading_zeros", "leading_zeros_one", "length", "lines", "ljust", "ln", "log10", "log2", "lstrip",
        "magnitude", "map", "match", "match_indices", "matches", "max", "max_by", "max_f", "merge",
        "method_missing", "min", "min_by", "min_f", "minmax", "minmax_by", "modulo", "mul_add", "next_down", "next_float", "next_up",
        "next_power_of_two", "numerator", "oct", "ord", "pack", "parameters", "parse", "partition",
        "partition_point", "parts_around", "parts_around_ref", "pattern", "permutation", "phase", "polar",
        "pop", "pop_char", "pop_opt", "pow", "powf", "pred", "prepend", "prev_float", "private_methods",
        "product", "protected_methods", "public_method", "public_methods", "push", "quo", "rassoc",
        "rationalize", "rchunks", "rchunks_exact", "rchunks_exact_mut", "rchunks_mut", "real", "rect",
        "rectangular", "reduce", "ref_at", "refs", "refs_ref", "rehash", "reject", "rem_euclid_f",
        "remainder", "remove", "remove_at", "remove_char", "remove_entry", "remove_instance_variable",
        "remove_opt", "repeated_combination", "repeated_permutation", "replace", "replace_item",
        "replace_pat", "reset", "resize", "retain", "retain_chars", "retain_ref", "reverse", "reverse_bits",
        "reverse_each", "rfind", "rfind_pat", "rindex", "rjust", "rotate", "rotate_left", "round", "round_f",
        "rpartition", "rsplit", "rsplit_iter", "rsplit_mut", "rsplit_once", "rsplit_slice_once", "rsplitn",
        "rsplitn_mut", "rstrip", "ruby2_keywords", "sample", "scan", "scrub", "select", "set", "setbyte",
        "shift", "shift_opt", "shl", "shr", "shuffle", "signum", "singleton_method", "singleton_method_added",
        "singleton_methods", "size", "slice", "slice_after", "slice_at", "slice_before", "slice_mut",
        "slice_when", "sort", "sort_by", "source_location", "split", "split_at", "split_at_mut",
        "split_at_mut_checked", "split_first", "split_first_mut", "split_first_mut_ref", "split_inclusive",
        "split_inclusive_mut", "split_iter", "split_last", "split_last_chunk_mut", "split_last_mut",
        "split_last_mut_ref", "split_off", "split_once", "split_slice", "split_slice_mut", "split_slice_once",
        "split_terminator", "splitn", "splitn_mut", "sqrt", "squeeze", "starts_with", "step", "store",
        "strip", "strip_prefix", "strip_suffix", "sub", "subtract", "succ", "sum", "swap", "swap_bytes",
        "swap_remove", "swap_with_slice", "swapcase", "take", "take_item", "take_while", "tally", "tdiv",
        "times", "to_a", "to_ary", "to_bytes", "to_c", "to_digit", "to_f", "to_f_once", "to_h", "to_hash",
        "to_i", "to_int", "to_proc", "to_r", "to_set", "to_str", "to_sym", "tr", "tr_s", "trailing_zeros",
        "transform_keys", "transform_values", "transpose", "trem", "trim", "trim_end", "trim_end_matches",
        "trim_matches", "trim_start", "trim_start_matches", "trunc_f", "truncate", "u128", "u16", "u32",
        "u64", "u8", "undump", "unicode_normalize", "union", "uniq", "unpack", "unpack1", "unshift", "upcase",
        "update", "upto", "usize", "v", "values", "values_at", "values_mut", "values_mut_ref", "view",
        "windows", "wrapping_shl", "wrapping_shr", "write_all", "write_fmt", "yield_self", "zip",
    ];
    let ours = evading(name, |n| taken.contains(&n) || in_runtime(n));
    if ours == name { method_ident(name) } else { ours }
}

pub fn free_ident(canon: &str) -> String {
    let taken = [
        "abort", "at_exit", "autoload", "binding", "caller", "caller_locations", "gem", "set_trace_func", "trace_var", "untrace_var", "eval", "exec", "fail", "fork", "gets", "global_variables",
        "load", "local_variables", "open", "p", "pp", "printf", "putc", "readline", "readlines", "require", "select",
        "spawn", "sprintf", "srand", "syscall", "system", "test", "trap", "warn", "zip", "map", "max", "min", "pop",
        "push", "sort", "sum", "size", "fetch", "each", "iter", "count", "first", "last", "reverse", "new", "default",
        "from", "v", "fmt", "cmp", "drop", "some", "none", "ok", "err", "next", "unwrap", "try", "get", "set", "take",
        "Integer", "Float", "String", "Array", "Hash", "Rational", "Complex", "using", "ruby2_keywords",
    ];
    let flat = canon.replace("r#", "").replace("crate::", "").replace("::", "_");
    if method_ident(&flat) != flat || taken.contains(&flat.as_str()) { format!("fn_{}", flat) } else { flat }
}

pub fn operator(trait_name: &str) -> &str {
    match trait_name {
        "Add" => "+",
        "Sub" => "-",
        "Mul" => "*",
        "Div" => "/",
        "Rem" => "%",
        "BitAnd" => "&",
        "BitOr" => "|",
        "BitXor" => "^",
        "Shl" => "<<",
        "Shr" => ">>",
        "Neg" => "-@",
        "Not" => "!",
        "PartialEq" => "==",
        "Index" => "[]",
        _ => "",
    }
}

pub fn core_class(name: &str) -> String {
    let ruby = match name {
        "f64" | "Float" => "Float",
        "kept box" => "Rust::Held",
        "f32" => "Rust::F32",
        "str" | "String" => "String",
        "char" => "Symbol",
        "Vec" | "Array" | "VecDeque" | "LinkedList" => "Array",
        "tuple" => "Tuple",
        "HashMap" => "Hash",
        "HashSet" => "Set",
        "Int" => "Integer",
        "fn" => "Proc",
        "()" => "NilClass",
        "bool" => "Rust::Bool",
        "*ptr" | "NonNull" => "Rust::Ptr",
        "UnsafeCell" => "Rust::Cell",
        "Lazy" => "Rust::Lazy",
        "Thread" => "Rust::ThreadHandle",
        "Ref" | "RefMut" | "PeekMut" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard" => "Rust::Guard",
        "SyncSender" => "Rust::SyncSender",
        _ if name.starts_with("Atomic") => "Rust::Atomic",
        _ if name.starts_with("dyn ") => "Object", // whatever is in the box
        _ if name.starts_with("Range") => "Rust::Bounds",
        _ if !crate::library::native(name).is_empty() => crate::library::native(name),
        _ => return if crate::infer::is_int(name) { "Integer".to_string() } else { format!("Rust::{}", name) },
    };
    ruby.to_string()
}

pub fn int_bits(name: &str) -> u32 {
    match name {
        "i8" | "u8" => 8,
        "i16" | "u16" => 16,
        "i32" | "u32" | "f32" => 32,
        "i128" | "u128" => 128,
        _ => 64,
    }
}

pub fn is_signed(name: &str) -> bool {
    name.starts_with('i')
}

pub fn int_const(ty: &str, name: &str) -> String {
    let bits = int_bits(ty);
    if name == "BITS" {
        return bits.to_string();
    }
    let min = name == "MIN";
    if !is_signed(ty) {
        if min {
            return "0".to_string();
        }
        return if bits == 128 { u128::MAX.to_string() } else { ((1u128 << bits) - 1).to_string() };
    }
    let half = 1u128 << (bits - 1);
    if min { format!("-{}", half) } else { (half - 1).to_string() }
}

// `s as to`, for a whole operand s. Small types need no question whether it fits already: that would take longer.
pub fn cut_to(s: &str, to: &str) -> String {
    match to {
        "u8" => format!("{} & 0xff", s),
        "u16" => format!("{} & 0xffff", s),
        "u32" => format!("{} & 0xffff_ffff", s),
        _ => format!("{}.as_{}", s, to),
    }
}

pub fn int_fits(from: &str, to: &str) -> bool {
    let (a, b) = (int_bits(from), int_bits(to));
    if is_signed(from) == is_signed(to) {
        return a <= b;
    }
    !is_signed(from) && a < b
}

pub fn braces(params: &str, body: &str) -> String {
    braces_at("", params, body)
}

// The same with a marker of src/places.rs in them.
pub fn braces_at(mark: &str, params: &str, body: &str) -> String {
    let head = if params.is_empty() { format!("{{{}", mark) } else { format!("{{{} |{}|", mark, params) };
    if body.contains("\n") {
        return format!("{}\n{}\n}}", head, indent(body));
    }
    if body.is_empty() {
        return format!("{} }}", head);
    }
    format!("{} {} }}", head, body)
}

pub fn strip_parens(s: &str) -> String {
    if s.starts_with('(') && s.ends_with(')') {
        let inner = &s[1..s.len() - 1];
        let mut depth = 0;
        for c in inner.chars() {
            if c == '(' {
                depth += 1;
            } else if c == ')' {
                depth -= 1;
                if depth < 0 {
                    return s.to_string();
                }
            }
        }
        return inner.to_string();
    }
    s.to_string()
}

fn capitalize(s: &str) -> String {
    match s.chars().next() {
        Some(c) => format!("{}{}", c.to_uppercase(), &s[c.len_utf8()..]),
        None => String::new(),
    }
}

// Rust type names that would clobber a Ruby class get a trailing underscore.
pub fn type_name(canon: &str) -> String {
    thread_local!(static KNOWN: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new()));
    if let Some(name) = KNOWN.with_borrow(|k| k.get(canon).cloned()) {
        return name;
    }
    let mut name = new_type_name(&canon.replace("r#", ""));
    // `a::b::D` next to `struct ABD`
    let flat = canon.replace("crate::", "");
    while KNOWN.with_borrow(|k| k.iter().any(|(c, n)| *n == name && c.replace("crate::", "") != flat)) {
        name.push('_');
    }
    KNOWN.with_borrow_mut(|k| k.insert(canon.to_string(), name.clone()));
    name
}

// What Ruby's own constants are called, in the versions we support, with the libraries that the runtime
// may load; and those of the runtime. `struct Gem` would otherwise be a surprise for RubyGems.
pub const TAKEN: &[&str] = &[
    "ARGF", "ARGV", "Addrinfo", "BEGIN", "END", "ArgumentError", "Array", "BasicObject", "BasicSocket", "Binding", "Class",
    "ClosedQueueError", "Comparable", "Complex", "ConditionVariable", "Data", "DidYouMean", "Dir", "ENV",
    "EOFError", "Encoding", "EncodingError", "Enumerable", "Enumerator", "Err", "Errno", "ErrorHighlight",
    "Etc", "Exception", "FalseClass", "Fiber", "FiberError", "Fiddle", "File", "FileTest", "Float",
    "FloatDomainError", "FrozenError", "GC", "Gem", "Hash", "IO", "IOError", "IPSocket", "IndexError",
    "Integer", "Interrupt", "Kernel", "KeyError", "LoadError", "LocalJumpError", "Marshal", "MatchData", "Math",
    "Method", "Module", "Monitor", "MonitorMixin", "Mutex", "NameError", "NilClass", "NoMatchingPatternError",
    "NoMatchingPatternKeyError", "NoMemoryError", "NoMethodError", "None", "NotImplementedError", "Numeric",
    "Object", "ObjectSpace", "Ok", "Pathname", "Prism", "Proc", "Process", "Queue", "Ractor", "Random", "Range",
    "RangeError", "Rational", "RbConfig", "Refinement", "Regexp", "RegexpError", "Ruby", "RubyVM",
    "RuntimeError", "Rust", "ScriptError", "SecurityError", "Set", "Signal", "SignalException", "SizedQueue",
    "Socket", "SocketError", "Some", "SortedSet", "StandardError", "Std", "StopIteration", "String", "StringIO",
    "Struct", "Symbol", "SyntaxError", "SyntaxSuggest", "SystemCallError", "SystemExit", "SystemStackError",
    "TCPServer", "TCPSocket", "Test", "Thread", "ThreadError", "ThreadGroup", "Time", "TracePoint",
    "TrueClass", "Tuple", "TypeError", "UDPSocket", "UNIXServer", "UNIXSocket", "UnboundMethod",
    "UncaughtThrowError", "UnicodeNormalize", "Warning", "ZeroDivisionError",
];

fn new_type_name(canon: &str) -> String {
    if canon.starts_with("std::") {
        return format!("Std::{}", type_name(&canon[5..]).trim_end_matches('_'));
    }
    let flat = canon.replace("crate::", "");
    let parts: Vec<String> = flat.split("::").map(|p| p.split('_').map(|w| capitalize(w)).collect::<Vec<_>>().join("_")).collect();
    let mut name = parts.join("");
    let last = flat.rsplit("::").next().unwrap_or_default();
    if last.trim_start_matches("r#").starts_with(|c: char| c.is_lowercase()) {
        name.push('_'); // `struct transparent` next to `struct Transparent`
    }
    if !name.starts_with(|c: char| c.is_uppercase()) {
        name = format!("N{}", name); // `__Private`, and letters that have no capitals
    }
    if TAKEN.contains(&name.as_str()) { format!("{}_", name) } else { name }
}

// Whether Ruby itself has a constant or global variable called this.
pub fn is_taken(name: &str) -> bool {
    if name == "BEGIN" || name == "END" || name.ends_with("::BEGIN") || name.ends_with("::END") {
        return true; // words of Ruby's own, wherever they stand
    }
    TAKEN.contains(&name) || ["ARGV", "ARGF", "STDIN", "STDOUT", "STDERR", "TOPLEVEL_BINDING", "CROSS_COMPILING"].contains(&name) || name.starts_with("RUBY") && !name.ends_with('_')
        || ["$stdin", "$stdout", "$stderr", "$debug", "$verbose"].contains(&name)
}

// `Vec<Option<i32>>` as part of a method name: vec_option_i32.
pub fn label(types: &str) -> String {
    let mut out = String::new();
    let types = types.replace("std::", "").replace("<()", "<unit").replace("(()", "(unit").replace("[()", "[unit").replace("&()", "&unit").replace("mut ()", "mut unit").replace(", ()", ", unit").replace(" ()", " unit");
    let types = if types.starts_with("()") { types.replacen("()", "unit", 1) } else { types };
    let marked = types.contains('{');
    let mut aside = false; // in what `show` says of a function besides its type: `{unsafe ~0'0:0}`
    for c in types.chars() {
        if marked {
            aside = c == '{' || aside && c != '}';
        }
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if c == '!' {
            out.push_str("never");
        } else if !out.is_empty() && !out.ends_with('_') && (!aside || c == '{') {
            out.push('_');
        }
    }
    out.trim_end_matches('_').to_string()
}
