use std::path::Path;

use crate::workspace;
use crate::{ENGINE_NAME, ENGINE_VERSION};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// Handles a simple line-based command protocol over stdin/stdout so Flutter
/// (or any desktop frontend) can communicate with the Rust engine with zero
/// external dependencies.
///
/// Commands:
///   PING
///   VERSION
///   LIST <path>
///   READ <path>
///   SEARCH <root>|<query>
pub fn handle_command(line: &str) -> String {
    let trimmed = line.trim();
    if trimmed == "PING" {
        return "{\"ok\":true,\"result\":\"PONG\"}".to_string();
    }
    if trimmed == "VERSION" {
        return format!(
            "{{\"ok\":true,\"name\":\"{}\",\"version\":\"{}\"}}",
            escape_json(ENGINE_NAME),
            escape_json(ENGINE_VERSION)
        );
    }
    if let Some(arg) = trimmed.strip_prefix("LIST ") {
        match workspace::list_directory(Path::new(arg)) {
            Ok(entries) => {
                let items: Vec<String> = entries
                    .into_iter()
                    .map(|e| {
                        format!(
                            "{{\"name\":\"{}\",\"path\":\"{}\",\"isDir\":{},\"size\":{}}}",
                            escape_json(&e.name),
                            escape_json(&e.path.to_string_lossy()),
                            e.is_dir,
                            e.size
                        )
                    })
                    .collect();
                return format!("{{\"ok\":true,\"entries\":[{}]}}", items.join(","));
            }
            Err(err) => {
                return format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&err.to_string()));
            }
        }
    }
    if let Some(arg) = trimmed.strip_prefix("READ ") {
        match workspace::read_file(Path::new(arg)) {
            Ok(content) => {
                return format!("{{\"ok\":true,\"content\":\"{}\"}}", escape_json(&content));
            }
            Err(err) => {
                return format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&err.to_string()));
            }
        }
    }
    if let Some(arg) = trimmed.strip_prefix("SEARCH ") {
        if let Some((root, query)) = arg.split_once('|') {
            match workspace::search_in_workspace(Path::new(root), query, 50) {
                Ok(hits) => {
                    let items: Vec<String> = hits
                        .into_iter()
                        .map(|h| {
                            format!(
                                "{{\"path\":\"{}\",\"line\":{},\"preview\":\"{}\"}}",
                                escape_json(&h.path.to_string_lossy()),
                                h.line,
                                escape_json(&h.preview)
                            )
                        })
                        .collect();
                    return format!("{{\"ok\":true,\"hits\":[{}]}}", items.join(","));
                }
                Err(err) => {
                    return format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&err.to_string()));
                }
            }
        }
    }
    "{\"ok\":false,\"error\":\"unknown command\"}".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_and_version() {
        assert_eq!(handle_command("PING"), "{\"ok\":true,\"result\":\"PONG\"}");
        assert!(handle_command("VERSION").contains("0.0.1-alpha"));
    }
}
