// 轻量语法高亮引擎：手写 tokenizer，零外部依赖，按语言关键字/类型表着色。

use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tok {
    Keyword,
    Type,
    Str,
    Num,
    Comment,
    Func,
    Macro,
    Attr,
    Var,
}

pub struct Lang {
    pub name: &'static str,
    pub ext: &'static [&'static str],
    pub keywords: &'static [&'static str],
    pub types: &'static [&'static str],
    pub line_comment: &'static [&'static str],
    pub block_comment: Option<(&'static str, &'static str)>,
    pub strings: &'static [char],
    pub raw_string: bool,
    pub char_lit: bool,
    pub triple_quote: bool,
    pub backtick: bool,
    pub dollar_var: bool,
    pub attr_prefix: Option<char>,
    pub markup: bool,
}

const EMPTY: &[&str] = &[];

pub static PLAIN: Lang = Lang {
    name: "Plain Text",
    ext: &["txt", "log", "text", "conf", "ini", "cfg", "env", "csv"],
    keywords: EMPTY,
    types: EMPTY,
    line_comment: EMPTY,
    block_comment: None,
    strings: &[],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: None,
    markup: false,
};

pub static RUST: Lang = Lang {
    name: "Rust",
    ext: &["rs"],
    keywords: &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
        "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait",
        "true", "type", "unsafe", "use", "where", "while", "yield", "union", "macro_rules",
    ],
    types: &[
        "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
        "f32", "f64", "bool", "char", "str", "String", "Vec", "Option", "Result", "Box", "Rc",
        "Arc", "Cell", "RefCell", "Mutex", "RwLock", "HashMap", "HashSet", "BTreeMap", "Cow",
        "Path", "PathBuf", "OsStr", "OsString", "Iterator", "IntoIterator", "Some", "None", "Ok",
        "Err", "Send", "Sync", "Copy", "Clone", "Debug", "Default", "PartialEq", "Eq", "Hash",
        "From", "Into", "Drop", "Fn", "FnMut", "FnOnce", "u128", "Duration", "Instant",
    ],
    line_comment: &["//"],
    block_comment: Some(("/*", "*/")),
    strings: &['"'],
    raw_string: true,
    char_lit: true,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: Some('#'),
    markup: false,
};

pub static PYTHON: Lang = Lang {
    name: "Python",
    ext: &["py", "pyw", "pyi"],
    keywords: &[
        "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
        "elif", "else", "except", "False", "finally", "for", "from", "global", "if", "import",
        "in", "is", "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return", "True",
        "try", "while", "with", "yield", "match", "case", "self", "cls",
    ],
    types: &[
        "int", "float", "str", "bool", "bytes", "list", "dict", "set", "tuple", "object", "type",
        "Exception", "ValueError", "TypeError", "KeyError", "print", "len", "range", "enumerate",
        "zip", "open", "super", "isinstance", "list", "self",
    ],
    line_comment: &["#"],
    block_comment: None,
    strings: &['"', '\''],
    raw_string: false,
    char_lit: false,
    triple_quote: true,
    backtick: false,
    dollar_var: false,
    attr_prefix: Some('@'),
    markup: false,
};

pub static JS: Lang = Lang {
    name: "JavaScript",
    ext: &["js", "mjs", "cjs", "jsx"],
    keywords: &[
        "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger",
        "default", "delete", "do", "else", "export", "extends", "false", "finally", "for",
        "function", "if", "import", "in", "instanceof", "let", "new", "null", "of", "return",
        "static", "super", "switch", "this", "throw", "true", "try", "typeof", "undefined", "var",
        "void", "while", "with", "yield", "get", "set",
    ],
    types: &[
        "Object", "Array", "String", "Number", "Boolean", "Symbol", "Promise", "Map", "Set",
        "JSON", "Math", "Date", "RegExp", "Error", "console", "window", "document", "globalThis",
        "BigInt", "Function", "Buffer", "process",
    ],
    line_comment: &["//"],
    block_comment: Some(("/*", "*/")),
    strings: &['"', '\''],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: true,
    dollar_var: false,
    attr_prefix: Some('@'),
    markup: false,
};

pub static TS: Lang = Lang {
    name: "TypeScript",
    ext: &["ts", "tsx", "mts", "cts"],
    keywords: &[
        "abstract", "as", "async", "await", "break", "case", "catch", "class", "const",
        "constructor", "continue", "declare", "default", "delete", "do", "else", "enum", "export",
        "extends", "false", "finally", "for", "from", "function", "get", "if", "implements",
        "import", "in", "infer", "instanceof", "interface", "is", "keyof", "let", "namespace",
        "new", "null", "of", "private", "protected", "public", "readonly", "return", "satisfies",
        "set", "static", "super", "switch", "this", "throw", "true", "try", "type", "typeof",
        "undefined", "var", "void", "while", "yield",
    ],
    types: &[
        "any", "unknown", "never", "string", "number", "boolean", "object", "symbol", "bigint",
        "void", "Object", "Array", "Promise", "Record", "Partial", "Readonly", "Map", "Set",
        "JSON", "Math", "console",
    ],
    line_comment: &["//"],
    block_comment: Some(("/*", "*/")),
    strings: &['"', '\''],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: true,
    dollar_var: false,
    attr_prefix: Some('@'),
    markup: false,
};

pub static C: Lang = Lang {
    name: "C",
    ext: &["c", "h"],
    keywords: &[
        "auto", "break", "case", "const", "continue", "default", "do", "else", "enum", "extern",
        "for", "goto", "if", "inline", "register", "restrict", "return", "sizeof", "static",
        "struct", "switch", "typedef", "union", "volatile", "while", "NULL", "define", "include",
        "ifdef", "ifndef", "endif", "pragma",
    ],
    types: &[
        "char", "double", "float", "int", "long", "short", "signed", "unsigned", "void", "size_t",
        "ssize_t", "int8_t", "int16_t", "int32_t", "int64_t", "uint8_t", "uint16_t", "uint32_t",
        "uint64_t", "bool", "FILE", "va_list",
    ],
    line_comment: &["//"],
    block_comment: Some(("/*", "*/")),
    strings: &['"'],
    raw_string: false,
    char_lit: true,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: Some('#'),
    markup: false,
};

pub static CPP: Lang = Lang {
    name: "C++",
    ext: &["cpp", "cc", "cxx", "hpp", "hh", "hxx", "ino"],
    keywords: &[
        "alignas", "alignof", "and", "asm", "auto", "break", "case", "catch", "class", "concept",
        "const", "consteval", "constexpr", "constinit", "continue", "co_await", "co_return",
        "co_yield", "decltype", "default", "delete", "do", "else", "enum", "explicit", "export",
        "extern", "false", "final", "for", "friend", "goto", "if", "inline", "mutable",
        "namespace", "new", "noexcept", "not", "nullptr", "operator", "or", "override", "private",
        "protected", "public", "requires", "return", "sizeof", "static", "static_assert",
        "struct", "switch", "template", "this", "throw", "true", "try", "typedef", "typename",
        "union", "using", "virtual", "volatile", "while",
    ],
    types: &[
        "bool", "char", "double", "float", "int", "long", "short", "signed", "unsigned", "void",
        "wchar_t", "size_t", "string", "vector", "map", "unordered_map", "set", "shared_ptr",
        "unique_ptr", "optional", "variant", "string_view", "span", "thread", "mutex",
    ],
    line_comment: &["//"],
    block_comment: Some(("/*", "*/")),
    strings: &['"'],
    raw_string: true,
    char_lit: true,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: Some('#'),
    markup: false,
};

pub static GO: Lang = Lang {
    name: "Go",
    ext: &["go"],
    keywords: &[
        "break", "case", "chan", "const", "continue", "default", "defer", "else", "fallthrough",
        "for", "func", "go", "goto", "if", "import", "interface", "map", "package", "range",
        "return", "select", "struct", "switch", "type", "var",
    ],
    types: &[
        "bool", "byte", "complex64", "complex128", "error", "float32", "float64", "int", "int8",
        "int16", "int32", "int64", "rune", "string", "uint", "uint8", "uint16", "uint32",
        "uint64", "uintptr", "any", "nil", "true", "false", "make", "new", "len", "cap", "append",
        "fmt", "Println", "Sprintf",
    ],
    line_comment: &["//"],
    block_comment: Some(("/*", "*/")),
    strings: &['"'],
    raw_string: true,
    char_lit: true,
    triple_quote: false,
    backtick: true,
    dollar_var: false,
    attr_prefix: None,
    markup: false,
};

pub static JAVA: Lang = Lang {
    name: "Java",
    ext: &["java", "kt", "kts"],
    keywords: &[
        "abstract", "assert", "break", "case", "catch", "class", "const", "continue", "default",
        "do", "else", "enum", "extends", "final", "finally", "for", "goto", "if", "implements",
        "import", "instanceof", "interface", "native", "new", "package", "private", "protected",
        "public", "return", "static", "strictfp", "super", "switch", "synchronized", "this",
        "throw", "throws", "transient", "try", "volatile", "while", "var", "val", "fun", "object",
        "when", "data", "sealed", "override", "open", "suspend",
    ],
    types: &[
        "boolean", "byte", "char", "double", "float", "int", "long", "short", "void", "String",
        "Integer", "Long", "Double", "Float", "Boolean", "List", "Map", "Set", "ArrayList",
        "HashMap", "Optional", "Stream", "Object", "null", "true", "false",
    ],
    line_comment: &["//"],
    block_comment: Some(("/*", "*/")),
    strings: &['"'],
    raw_string: false,
    char_lit: true,
    triple_quote: true,
    backtick: false,
    dollar_var: false,
    attr_prefix: Some('@'),
    markup: false,
};

pub static TOML: Lang = Lang {
    name: "TOML",
    ext: &["toml", "lock"],
    keywords: &["true", "false"],
    types: EMPTY,
    line_comment: &["#"],
    block_comment: None,
    strings: &['"', '\''],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: None,
    markup: false,
};

pub static JSON: Lang = Lang {
    name: "JSON",
    ext: &["json", "jsonc", "webmanifest"],
    keywords: &["true", "false", "null"],
    types: EMPTY,
    line_comment: &["//"],
    block_comment: Some(("/*", "*/")),
    strings: &['"'],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: None,
    markup: false,
};

pub static YAML: Lang = Lang {
    name: "YAML",
    ext: &["yml", "yaml"],
    keywords: &["true", "false", "null", "yes", "no", "on", "off"],
    types: EMPTY,
    line_comment: &["#"],
    block_comment: None,
    strings: &['"', '\''],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: None,
    markup: false,
};

pub static SH: Lang = Lang {
    name: "Shell",
    ext: &["sh", "bash", "zsh", "fish", "profile", "bashrc"],
    keywords: &[
        "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac",
        "function", "in", "return", "break", "continue", "export", "local", "readonly", "declare",
        "unset", "alias", "source", "echo", "cd", "exit", "set", "shift", "trap", "eval", "exec",
        "sudo", "test",
    ],
    types: EMPTY,
    line_comment: &["#"],
    block_comment: None,
    strings: &['"', '\''],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: true,
    dollar_var: true,
    attr_prefix: None,
    markup: false,
};

pub static MARKDOWN: Lang = Lang {
    name: "Markdown",
    ext: &["md", "markdown", "mdx"],
    keywords: EMPTY,
    types: EMPTY,
    line_comment: EMPTY,
    block_comment: None,
    strings: &[],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: true,
    dollar_var: false,
    attr_prefix: None,
    markup: true,
};

pub static HTML: Lang = Lang {
    name: "HTML",
    ext: &["html", "htm", "xml", "svg", "vue", "svelte"],
    keywords: EMPTY,
    types: EMPTY,
    line_comment: EMPTY,
    block_comment: Some(("<!--", "-->")),
    strings: &['"', '\''],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: None,
    markup: false,
};

pub static CSS: Lang = Lang {
    name: "CSS",
    ext: &["css", "scss", "sass", "less"],
    keywords: EMPTY,
    types: EMPTY,
    line_comment: EMPTY,
    block_comment: Some(("/*", "*/")),
    strings: &['"', '\''],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: Some('@'),
    markup: false,
};

pub static SQL: Lang = Lang {
    name: "SQL",
    ext: &["sql"],
    keywords: &[
        "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE",
        "CREATE", "TABLE", "ALTER", "DROP", "INDEX", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER",
        "ON", "GROUP", "BY", "ORDER", "HAVING", "LIMIT", "OFFSET", "AS", "AND", "OR", "NOT",
        "NULL", "DISTINCT", "UNION", "ALL", "CASE", "WHEN", "THEN", "ELSE", "END", "select",
        "from", "where", "insert", "into", "values", "update", "set", "delete", "create",
        "table", "and", "or", "not", "null",
    ],
    types: &["INT", "TEXT", "VARCHAR", "BLOB", "REAL", "INTEGER", "BOOLEAN", "DATE", "TIMESTAMP"],
    line_comment: &["--"],
    block_comment: Some(("/*", "*/")),
    strings: &['"', '\''],
    raw_string: false,
    char_lit: false,
    triple_quote: false,
    backtick: false,
    dollar_var: false,
    attr_prefix: None,
    markup: false,
};

pub static ALL: &[&Lang] = &[
    &RUST, &PYTHON, &JS, &TS, &C, &CPP, &GO, &JAVA, &TOML, &JSON, &YAML, &SH, &MARKDOWN,
    &HTML, &CSS, &SQL, &PLAIN,
];

pub fn lang_for_path(path: &Path) -> &'static Lang {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "cargo.toml" | "cargo.lock" | "makefile" | "dockerfile" | "gemfile" => return &TOML,
        ".bashrc" | ".zshrc" | ".profile" | ".bash_profile" => return &SH,
        "cmakelists.txt" => return &PLAIN,
        _ => {}
    }
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let ext = ext.to_ascii_lowercase();
        for l in ALL {
            if l.ext.contains(&ext.as_str()) {
                return l;
            }
        }
    }
    &PLAIN
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn tokenize(lang: &Lang, text: &str) -> Vec<(usize, usize, Tok)> {
    let mut out: Vec<(usize, usize, Tok)> = Vec::new();
    if lang.markup {
        tokenize_markup(text, &mut out);
        return out;
    }
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;
    while i < n {
        let c = text[i..].chars().next().unwrap();
        let clen = c.len_utf8();

        let mut matched_line = false;
        for lc in lang.line_comment {
            if text[i..].starts_with(lc) {
                let end = text[i..].find('\n').map(|p| i + p).unwrap_or(n);
                out.push((i, end, Tok::Comment));
                i = end;
                matched_line = true;
                break;
            }
        }
        if matched_line {
            continue;
        }

        if let Some((open, close)) = lang.block_comment {
            if text[i..].starts_with(open) {
                let end = match text[i + open.len()..].find(close) {
                    Some(p) => i + open.len() + p + close.len(),
                    None => n,
                };
                out.push((i, end, Tok::Comment));
                i = end;
                continue;
            }
        }

        if lang.raw_string && c == 'r' && !text[..i].ends_with(|ch: char| is_ident(ch)) {
            let mut j = i + 1;
            let mut hashes = 0usize;
            while j < n && bytes[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < n && bytes[j] == b'"' {
                let close: String = format!("\"{}", "#".repeat(hashes));
                let end = match text[j + 1..].find(&close) {
                    Some(p) => j + 1 + p + close.len(),
                    None => n,
                };
                out.push((i, end, Tok::Str));
                i = end;
                continue;
            }
        }

        if lang.triple_quote && (c == '"' || c == '\'') {
            let triple: String = std::iter::repeat(c).take(3).collect();
            if text[i..].starts_with(&triple) {
                let end = match text[i + 3..].find(&triple) {
                    Some(p) => i + 3 + p + 3,
                    None => n,
                };
                out.push((i, end, Tok::Str));
                i = end;
                continue;
            }
        }

        if lang.strings.contains(&c) || (lang.backtick && c == '`') {
            let mut j = i + clen;
            let mut escaped = false;
            while j < n {
                let ch = text[j..].chars().next().unwrap();
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == c {
                    j += ch.len_utf8();
                    break;
                } else if ch == '\n' && c != '`' {
                    break;
                }
                j += ch.len_utf8();
            }
            out.push((i, j.min(n), Tok::Str));
            i = j.min(n);
            continue;
        }

        if lang.char_lit && c == '\'' {
            let mut j = i + 1;
            let mut escaped = false;
            while j < n {
                let ch = text[j..].chars().next().unwrap();
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '\'' {
                    j += 1;
                    out.push((i, j, Tok::Str));
                    i = j;
                    break;
                } else if ch == '\n' || j - i > 12 {
                    break;
                }
                j += ch.len_utf8();
            }
            if i == j || bytes.get(i) == Some(&b'\'') {
            }
            if i >= n {
                break;
            }
            if out.last().map(|t| t.0) == Some(i) {
                continue;
            }
            i += clen;
            continue;
        }

        if c.is_ascii_digit() {
            let mut j = i;
            let mut seen_dot = false;
            while j < n {
                let ch = bytes[j] as char;
                if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' {
                    if ch == '.' {
                        if seen_dot {
                            break;
                        }
                        seen_dot = true;
                    }
                    j += 1;
                } else {
                    break;
                }
            }
            out.push((i, j, Tok::Num));
            i = j;
            continue;
        }

        if let Some(ap) = lang.attr_prefix {
            if c == ap {
                let mut j = i + clen;
                if j < n && bytes[j] == b'[' {
                    let end = match text[j..].find(']') {
                        Some(p) => j + p + 1,
                        None => (j + 24).min(n),
                    };
                    out.push((i, end, Tok::Attr));
                    i = end;
                    continue;
                }
                let start = j;
                while j < n {
                    let ch = text[j..].chars().next().unwrap();
                    if is_ident(ch) {
                        j += ch.len_utf8();
                    } else {
                        break;
                    }
                }
                if j > start {
                    out.push((i, j, Tok::Attr));
                    i = j;
                    continue;
                }
                i += clen;
                continue;
            }
        }

        if lang.dollar_var && c == '$' {
            let mut j = i + 1;
            if j < n && bytes[j] == b'{' {
                let end = text[j..].find('}').map(|p| j + p + 1).unwrap_or((j + 24).min(n));
                out.push((i, end, Tok::Var));
                i = end;
                continue;
            }
            while j < n {
                let ch = text[j..].chars().next().unwrap();
                if is_ident(ch) {
                    j += ch.len_utf8();
                } else {
                    break;
                }
            }
            if j > i + 1 {
                out.push((i, j, Tok::Var));
                i = j;
                continue;
            }
            i += clen;
            continue;
        }

        if is_ident_start(c) {
            let start = i;
            let mut j = i;
            while j < n {
                let ch = text[j..].chars().next().unwrap();
                if is_ident(ch) {
                    j += ch.len_utf8();
                } else {
                    break;
                }
            }
            let word = &text[start..j];
            let tok = if lang.keywords.contains(&word) {
                Tok::Keyword
            } else if lang.types.contains(&word) {
                Tok::Type
            } else {
                let mut k = j;
                while k < n && (bytes[k] == b' ') {
                    k += 1;
                }
                if k < n && bytes[k] == b'!' && lang.raw_string {
                    out.push((start, j, Tok::Macro));
                    i = j;
                    continue;
                }
                let mut k2 = j;
                while k2 < n && (bytes[k2] == b' ') {
                    k2 += 1;
                }
                if k2 < n && bytes[k2] == b'(' {
                    Tok::Func
                } else if word.chars().next().map(|ch| ch.is_uppercase()).unwrap_or(false) {
                    Tok::Type
                } else {
                    i = j;
                    continue;
                }
            };
            out.push((start, j, tok));
            i = j;
            continue;
        }

        i += clen;
    }
    out
}

fn tokenize_markup(text: &str, out: &mut Vec<(usize, usize, Tok)>) {
    let mut offset = 0usize;
    let mut in_fence = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            out.push((offset, offset + line.trim_end_matches('\n').len(), Tok::Comment));
        } else if in_fence {
            out.push((offset, offset + line.trim_end_matches('\n').len(), Tok::Str));
        } else if trimmed.starts_with('#') {
            out.push((offset, offset + line.trim_end_matches('\n').len(), Tok::Keyword));
        } else if trimmed.starts_with('>') {
            out.push((offset, offset + line.trim_end_matches('\n').len(), Tok::Comment));
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            out.push((offset, offset + trimmed.len().min(2), Tok::Macro));
        } else if trimmed.starts_with('|') || trimmed.starts_with("---") {
            out.push((offset, offset + line.trim_end_matches('\n').len(), Tok::Type));
        }
        let mut search = 0usize;
        while let Some(p) = line[search..].find('`') {
            let abs = search + p;
            if let Some(q) = line[abs + 1..].find('`') {
                out.push((offset + abs, offset + abs + 1 + q + 1, Tok::Str));
                search = abs + 1 + q + 1;
            } else {
                break;
            }
        }
        offset += line.len();
    }
}
