#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Keyword,
    StringLiteral,
    Comment,
    Number,
    Identifier,
    Punctuation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

pub fn detect_language(path: &str) -> &'static str {
    let ext = path
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "rs" => "rust",
        "dart" => "dart",
        "py" | "pyw" => "python",
        "js" | "mjs" | "cjs" | "jsx" => "javascript",
        "ts" | "mts" | "cts" | "tsx" => "typescript",
        "c" | "h" => "c",
        "cpp" | "cc" | "cxx" | "hpp" | "hh" => "cpp",
        "go" => "go",
        "json" | "jsonc" => "json",
        "yaml" | "yml" => "yaml",
        "toml" => "toml",
        "sh" | "bash" | "zsh" => "shell",
        "sql" => "sql",
        "md" | "markdown" => "markdown",
        _ => "text",
    }
}

fn is_keyword(lang: &str, word: &str) -> bool {
    match lang {
        "rust" | "rs" => matches!(
            word,
            "fn" | "let"
                | "mut"
                | "pub"
                | "struct"
                | "enum"
                | "impl"
                | "trait"
                | "use"
                | "mod"
                | "match"
                | "if"
                | "else"
                | "for"
                | "while"
                | "loop"
                | "return"
                | "async"
                | "await"
                | "const"
                | "true"
                | "false"
        ),
        "dart" => matches!(
            word,
            "class"
                | "final"
                | "const"
                | "var"
                | "void"
                | "return"
                | "if"
                | "else"
                | "for"
                | "while"
                | "switch"
                | "case"
                | "import"
                | "extends"
                | "with"
                | "implements"
                | "async"
                | "await"
                | "true"
                | "false"
                | "null"
                | "required"
                | "override"
        ),
        "python" => matches!(
            word,
            "def" | "class"
                | "import"
                | "from"
                | "as"
                | "return"
                | "if"
                | "elif"
                | "else"
                | "for"
                | "while"
                | "break"
                | "continue"
                | "pass"
                | "try"
                | "except"
                | "finally"
                | "with"
                | "async"
                | "await"
                | "True"
                | "False"
                | "None"
        ),
        "javascript" | "typescript" => matches!(
            word,
            "function" | "const"
                | "let"
                | "var"
                | "class"
                | "return"
                | "if"
                | "else"
                | "for"
                | "while"
                | "switch"
                | "case"
                | "import"
                | "export"
                | "from"
                | "async"
                | "await"
                | "try"
                | "catch"
                | "true"
                | "false"
                | "null"
                | "undefined"
                | "interface"
                | "type"
        ),
        "c" | "cpp" => matches!(
            word,
            "int" | "float"
                | "double"
                | "char"
                | "void"
                | "bool"
                | "struct"
                | "class"
                | "const"
                | "return"
                | "if"
                | "else"
                | "for"
                | "while"
                | "switch"
                | "case"
                | "namespace"
                | "using"
                | "auto"
                | "true"
                | "false"
                | "nullptr"
        ),
        "go" => matches!(
            word,
            "package" | "import"
                | "func"
                | "var"
                | "const"
                | "type"
                | "struct"
                | "interface"
                | "return"
                | "if"
                | "else"
                | "for"
                | "range"
                | "switch"
                | "case"
                | "go"
                | "defer"
                | "true"
                | "false"
                | "nil"
        ),
        "sql" => matches!(
            word.to_ascii_uppercase().as_str(),
            "SELECT"
                | "FROM"
                | "WHERE"
                | "INSERT"
                | "INTO"
                | "UPDATE"
                | "DELETE"
                | "CREATE"
                | "TABLE"
                | "JOIN"
                | "ON"
                | "ORDER"
                | "BY"
                | "GROUP"
                | "LIMIT"
        ),
        "shell" => matches!(
            word,
            "if" | "then" | "else" | "fi" | "for" | "in" | "do" | "done" | "case" | "esac" | "echo"
        ),
        "json" | "yaml" | "toml" => matches!(word, "true" | "false" | "null"),
        _ => false,
    }
}

pub fn tokenize_line(line: &str, lang: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut i = 0;

    while i < chars.len() {
        let (byte_pos, ch) = chars[i];

        if ch.is_whitespace() {
            i += 1;
            continue;
        }

        // Line comment
        if ch == '/' && i + 1 < chars.len() && chars[i + 1].1 == '/' {
            tokens.push(Token {
                kind: TokenKind::Comment,
                start: byte_pos,
                end: line.len(),
            });
            break;
        }

        // String literal
        if ch == '"' || ch == '\'' {
            let quote = ch;
            let start = byte_pos;
            i += 1;
            while i < chars.len() {
                if chars[i].1 == '\\' && i + 1 < chars.len() {
                    i += 2;
                    continue;
                }
                if chars[i].1 == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let end = if i < chars.len() { chars[i].0 } else { line.len() };
            tokens.push(Token {
                kind: TokenKind::StringLiteral,
                start,
                end,
            });
            continue;
        }

        // Number
        if ch.is_ascii_digit() {
            let start = byte_pos;
            while i < chars.len() && (chars[i].1.is_ascii_alphanumeric() || chars[i].1 == '.') {
                i += 1;
            }
            let end = if i < chars.len() { chars[i].0 } else { line.len() };
            tokens.push(Token {
                kind: TokenKind::Number,
                start,
                end,
            });
            continue;
        }

        // Identifier or keyword
        if ch.is_alphabetic() || ch == '_' {
            let start = byte_pos;
            while i < chars.len() && (chars[i].1.is_alphanumeric() || chars[i].1 == '_') {
                i += 1;
            }
            let end = if i < chars.len() { chars[i].0 } else { line.len() };
            let slice = &line[start..end];
            let kind = if is_keyword(lang, slice) {
                TokenKind::Keyword
            } else {
                TokenKind::Identifier
            };
            tokens.push(Token { kind, start, end });
            continue;
        }

        let end = byte_pos + ch.len_utf8();
        tokens.push(Token {
            kind: TokenKind::Punctuation,
            start: byte_pos,
            end,
        });
        i += 1;
    }

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_rust_line() {
        let line = "pub fn main() { // hello";
        let tokens = tokenize_line(line, "rust");
        assert_eq!(tokens[0].kind, TokenKind::Keyword);
        assert_eq!(&line[tokens[0].start..tokens[0].end], "pub");
        assert_eq!(tokens[1].kind, TokenKind::Keyword);
        assert_eq!(tokens.last().unwrap().kind, TokenKind::Comment);
    }
}
