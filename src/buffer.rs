pub struct Cursor {
    row: usize,
    col: usize,
}

impl Cursor {
    pub fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }
}

pub struct TextBuffer {
    lines: Vec<String>,
}

impl TextBuffer {
    pub fn new() -> Self {
        TextBuffer {
            lines: vec![String::new()],
        }
    }
    pub fn insert_char(&mut self, c: char, cursor: &mut Cursor) {
        if let Some(line) = self.lines.get_mut(cursor.row) {
            line.insert(cursor.col, c);
            cursor.col += 1;
        }
    }
    pub fn insert_line(&mut self, cursor: &mut Cursor) {
        if let Some(line) = self.lines.get_mut(cursor.row) {
            let rest = line.split_off(cursor.col);
            self.lines.insert(cursor.row + 1, rest);
            cursor.row += 1;
            cursor.col = 0;
        }
    }
    pub fn backspace(&mut self, cursor: &mut Cursor) {
        if cursor.col > 0 {
            if let Some(line) = self.lines.get_mut(cursor.row) {
                line.remove(cursor.col - 1);
                cursor.col -= 1;
            }
        } else if cursor.row > 0 {
            let removed = self.lines.remove(cursor.row);
            cursor.row -= 1;
            cursor.col = self.lines[cursor.row].len();
            self.lines[cursor.row].push_str(&removed);
        }
    }

    pub fn move_left(&mut self, cursor: &mut Cursor) {
        if cursor.col > 0 {
            cursor.col -= 1;
        } else if cursor.row > 0 {
            cursor.row -= 1;
            cursor.col = self.lines[cursor.row].len();
        }
    }
    pub fn move_right(&mut self, cursor: &mut Cursor) {
        if cursor.col < self.lines[cursor.row].len() {
            cursor.col += 1;
        } else if cursor.row + 1 < self.lines.len() {
            cursor.row += 1;
            cursor.col = 0;
        }
    }

    pub fn debug_print(&self, cursor: &Cursor) {
        for (i, line) in self.lines.iter().enumerate() {
            if i == cursor.row {
                let (left, right) = line.split_at(cursor.col);
                println!("{}|{}", left, right);
            } else {
                println!("{}", line);
            }
        }
        println!("cursor at row={} col={}", cursor.row, cursor.col);
    }
}
