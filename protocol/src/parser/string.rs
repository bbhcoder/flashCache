use core::error::{FlashError, Result};
use crate::parser::cursor::Cursor;
use crate::parser::integer::parse_integer;

/// فرمت RESP برای رشته: $طول\r\nداده\r\n
pub fn parse_bulk_string(cursor: &mut Cursor) -> Result<String> {
    // بایت اول باید '$' باشد، اگر نیست خطا بده
    if cursor.peek()? != b'$' {
        return Err(FlashError::InvalidProtocol("Expected '$' for bulk string".into()));
    }
    cursor.advance(1); // رد شدن از '$'

    // خواندن طول رشته
    let len = parse_integer(cursor)?;
    
    // در RESP، طول 1- یعنی رشته وجود ندارد (Null)
    if len == -1 {
        return Err(FlashError::InvalidProtocol("Null strings not supported in commands".into()));
    }
    
    let len = len as usize;

    // حالا خود داده را تا انتهای خط می‌خوانیم
    let data = cursor.read_until_crlf()?;
    
    // آیا داده‌ای که خواندیم به اندازه طولی است که ادعا کرده بود؟
    if data.len() != len {
        return Err(FlashError::InvalidProtocol("String length mismatch".into()));
    }

    // تبدیل به رشته ایمن
    String::from_utf8(data.to_vec())
        .map_err(|_| FlashError::InvalidProtocol("Invalid UTF-8 string".into()))
}