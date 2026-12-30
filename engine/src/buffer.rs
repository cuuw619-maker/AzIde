#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug)]
struct Snapshot {
    lines: Vec<String>,
    cursor: Position,
}

#[derive(Clone, Debug)]
pub struct TextBuffer {
    lines: Vec<String>,
    cursor: Position,
    dirty: bool,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextBuffer {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            cursor: Position { line: 0, column: 0 },
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn from_text(text: &str) -> Self {
        let normalized = text.replace("\r\n", "\n");
        let lines: Vec<String> = if normalized.is_empty() {
            vec![String::new()]
        } else {
            normalized.split('\n').map(|s| s.to_string()).collect()
        };
        Self {
            lines,
            cursor: Position { line: 0, column: 0 },
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn cursor(&self) -> &Position {
        &self.cursor
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }

    pub fn set_cursor(&mut self, line: usize, column: usize) {
        let clamped_line = line.min(self.lines.len().saturating_sub(1));
        let max_col = self.lines[clamped_line].chars().count();
        self.cursor = Position {
            line: clamped_line,
            column: column.min(max_col),
        };
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(Snapshot {
            lines: self.lines.clone(),
            cursor: self.cursor.clone(),
        });
        if self.undo_stack.len() > 256 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn char_to_byte_index(s: &str, char_idx: usize) -> usize {
        s.char_indices()
            .nth(char_idx)
            .map(|(idx, _)| idx)
            .unwrap_or(s.len())
    }

    pub fn insert_text(&mut self, text: &str) {
        self.push_undo();
        let normalized = text.replace("\r\n", "\n");
        let parts: Vec<&str> = normalized.split('\n').collect();

        let line_idx = self.cursor.line;
        let byte_idx = Self::char_to_byte_index(&self.lines[line_idx], self.cursor.column);
        let tail = self.lines[line_idx].split_off(byte_idx);

        if parts.len() == 1 {
            self.lines[line_idx].push_str(parts[0]);
            self.lines[line_idx].push_str(&tail);
            self.cursor.column += parts[0].chars().count();
        } else {
            self.lines[line_idx].push_str(parts[0]);
            for (offset, part) in parts[1..parts.len() - 1].iter().enumerate() {
                self.lines.insert(line_idx + 1 + offset, (*part).to_string());
            }
            let last = parts[parts.len() - 1];
            let last_line_idx = line_idx + parts.len() - 1;
            let mut new_last = last.to_string();
            new_last.push_str(&tail);
            self.lines.insert(last_line_idx, new_last);
            self.cursor.line = last_line_idx;
            self.cursor.column = last.chars().count();
        }
        self.dirty = true;
    }

    pub fn backspace(&mut self) -> bool {
        if self.cursor.line == 0 && self.cursor.column == 0 {
            return false;
        }
        self.push_undo();
        if self.cursor.column > 0 {
            let line = &mut self.lines[self.cursor.line];
            let start = Self::char_to_byte_index(line, self.cursor.column - 1);
            let end = Self::char_to_byte_index(line, self.cursor.column);
            line.replace_range(start..end, "");
            self.cursor.column -= 1;
        } else {
            let current = self.lines.remove(self.cursor.line);
            self.cursor.line -= 1;
            let prev_len = self.lines[self.cursor.line].chars().count();
            self.lines[self.cursor.line].push_str(&current);
            self.cursor.column = prev_len;
        }
        self.dirty = true;
        true
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(Snapshot {
                lines: self.lines.clone(),
                cursor: self.cursor.clone(),
            });
            self.lines = prev.lines;
            self.cursor = prev.cursor;
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(Snapshot {
                lines: self.lines.clone(),
                cursor: self.cursor.clone(),
            });
            self.lines = next.lines;
            self.cursor = next.cursor;
            self.dirty = true;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_undo_redo() {
        let mut buf = TextBuffer::from_text("hello world");
        buf.set_cursor(0, 6);
        buf.insert_text("Rust ");
        assert_eq!(buf.text(), "hello Rust world");
        assert!(buf.is_dirty());
        assert!(buf.undo());
        assert_eq!(buf.text(), "hello world");
        assert!(buf.redo());
        assert_eq!(buf.text(), "hello Rust world");
    }

    #[test]
    fn multiline_insert_and_backspace() {
        let mut buf = TextBuffer::from_text("ab");
        buf.set_cursor(0, 1);
        buf.insert_text("\nX\n");
        assert_eq!(buf.text(), "a\nX\nb");
        assert_eq!(buf.cursor(), &Position { line: 2, column: 0 });
        assert!(buf.backspace());
        assert_eq!(buf.text(), "a\nXb");
    }
}
