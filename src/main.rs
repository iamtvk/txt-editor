use buffer::{Cursor, TextBuffer};

mod buffer;

fn main() {
    let mut buffer = TextBuffer::new();
    let mut cursor = Cursor::new(0, 0);

    buffer.insert_char('H', &mut cursor);
    buffer.insert_char('e', &mut cursor);
    buffer.insert_char('l', &mut cursor);
    buffer.insert_char('l', &mut cursor);
    buffer.insert_char('o', &mut cursor);
    buffer.insert_line(&mut cursor);
    buffer.insert_char('a', &mut cursor);
    buffer.insert_char('n', &mut cursor);
    buffer.insert_char('d', &mut cursor);
    buffer.insert_char('i', &mut cursor);
    buffer.insert_char('i', &mut cursor);

    buffer.debug_print(&cursor);

    buffer.backspace(&mut cursor);
    buffer.debug_print(&cursor);
    buffer.move_left(&mut cursor);
    buffer.debug_print(&cursor);

    buffer.move_right(&mut cursor);
    buffer.move_right(&mut cursor);
    buffer.debug_print(&cursor);
}
