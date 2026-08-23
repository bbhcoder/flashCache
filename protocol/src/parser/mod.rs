pub mod cursor;
pub mod integer;
pub mod string;
pub mod array;

use core::error::Result;
use core::types::Command;
use self::cursor::Cursor;
use self::array::parse_command_array;

// برگرداندن همزمان کامند و تعداد بایت‌های خوانده شده
pub fn parse(buffer: &[u8]) -> Result<(Command, usize)> {
    let mut cursor = Cursor::new(buffer);
    let cmd = parse_command_array(&mut cursor)?;
    Ok((cmd, cursor.position()))
}