use core::error::{FlashError, Result};
use core::types::Command;
use crate::parser::cursor::Cursor;
use crate::parser::integer::parse_integer;
use crate::parser::string::parse_bulk_string;

/// فرمت RESP برای آرایه: *تعداد\r\nآیتم‌ها...
pub fn parse_command_array(cursor: &mut Cursor) -> Result<Command> {
    // باید با '*' شروع شود
    if cursor.peek()? != b'*' {
        return Err(FlashError::InvalidProtocol("Commands must be RESP arrays starting with '*'".into()));
    }
    cursor.advance(1); // رد شدن از '*'

    let count = parse_integer(cursor)?;
    
    if count <= 0 {
        return Err(FlashError::InvalidProtocol("Empty command array".into()));
    }

    let mut elements = Vec::with_capacity(count as usize);

    // در یک حلقه، به تعداد آیتم‌ها، رشته می‌خوانیم
    for _ in 0..count {
        let string_element = parse_bulk_string(cursor)?;
        elements.push(string_element);
    }

    // اولین آیتم، نام دستور (مثل GET) و بقیه آرگومان‌ها هستند
    let name = elements[0].to_uppercase(); // دستورات case-insensitive هستند
    let args = elements.into_iter().skip(1).collect();

    Ok(Command::new(name, args))
}