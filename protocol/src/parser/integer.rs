use core::error::{FlashError, Result};
use crate::parser::cursor::Cursor;

/// یک عدد صحیح را تا پایان خط (\r\n) می‌خواند و تبدیل می‌کند
pub fn parse_integer(cursor: &mut Cursor) -> Result<i64> {
    let line = cursor.read_until_crlf()?;
    
    // تبدیل آرایه بایت به رشته معتبر utf-8
    let s = std::str::from_utf8(line)
        .map_err(|_| FlashError::InvalidProtocol("Invalid UTF-8 in integer".into()))?;
        
    // تبدیل رشته به عدد صحیح
    s.parse::<i64>()
        .map_err(|_| FlashError::InvalidProtocol("Failed to parse integer".into()))
}