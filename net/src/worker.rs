use std::sync::Arc;
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use storage::DbState;
use exec::context::Context;
use exec::dispatcher;
use protocol::parser;
use core::error::FlashError;

pub async fn handle_connection(mut stream: TcpStream, state: Arc<DbState>) {
    let mut buf = vec![0; 8192];
    let mut ctx = Context::new();
    let mut buf_len = 0;

    loop {
        match stream.read(&mut buf[buf_len..]).await {
            Ok(0) => break,
            Ok(n) => {
                buf_len += n;
                let mut offset = 0;
                
                // اجرای تمام دستورات موجود در بافر (پشتیبانی از Pipeline و AOF)
                while offset < buf_len {
                    match parser::parse(&buf[offset..buf_len]) {
                        Ok((cmd, pos)) => {
                            offset += pos;
                            let response = match dispatcher::execute(cmd, &state, &mut ctx) {
                                Ok(res) => format!("+{}\r\n", res),
                                Err(FlashError::InvalidProtocol(e)) => format!("-{}\r\n", e),
                                Err(_) => "-ERR internal error\r\n".to_string(),
                            };
                            let _ = stream.write_all(response.as_bytes()).await;
                        },
                        Err(FlashError::Incomplete) => break, // دیتای ناقص
                        Err(_) => {
                            let _ = stream.write_all(b"-ERR protocol error\r\n").await;
                            return;
                        }
                    }
                }
                if offset > 0 {
                    buf.copy_within(offset..buf_len, 0);
                    buf_len -= offset;
                }
            }
            Err(_) => break,
        }
    }
}