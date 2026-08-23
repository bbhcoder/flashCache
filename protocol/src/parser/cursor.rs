use core::error::{FlashError, Result};

pub struct Cursor<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8]) -> Self { Self { data, position: 0 } }
    pub fn position(&self) -> usize { self.position } // <--- این اضافه شد
    pub fn peek(&self) -> Result<u8> {
        if self.position >= self.data.len() { Err(FlashError::Incomplete) } 
        else { Ok(self.data[self.position]) }
    }
    pub fn advance(&mut self, amount: usize) { self.position += amount; }
    pub fn read_until_crlf(&mut self) -> Result<&'a [u8]> {
        let start = self.position;
        while self.position + 1 < self.data.len() {
            if self.data[self.position] == b'\r' && self.data[self.position + 1] == b'\n' {
                let result = &self.data[start..self.position];
                self.position += 2;
                return Ok(result);
            }
            self.position += 1;
        }
        Err(FlashError::Incomplete)
    }
}