#![deny(clippy::all)]

use napi::bindgen_prelude::*;
use napi_derive::napi;
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;
use tokio::sync::Mutex;

#[napi]
pub struct FlashClient {
    stream: Arc<Mutex<Option<TcpStream>>>,
}

#[napi]
impl FlashClient {
    #[napi(constructor)]
    pub fn new() -> Self {
        Self { stream: Arc::new(Mutex::new(None)) }
    }

    #[napi]
    pub async fn connect(&self, addr: String) -> Result<()> {
        let stream = TcpStream::connect(addr).await
            .map_err(|e| Error::new(Status::GenericFailure, format!("Connection failed: {}", e)))?;
        *self.stream.lock().await = Some(stream);
        Ok(())
    }

    #[napi]
    pub async fn execute(&self, args: Vec<String>) -> Result<String> {
        let mut lock = self.stream.lock().await;
        if let Some(stream) = lock.as_mut() {
            // تبدیل آرایه‌ی جاوااسکریپتی به پروتکل RESP
            let mut payload = format!("*{}\r\n", args.len());
            for arg in args {
                payload.push_str(&format!("${}\r\n{}\r\n", arg.len(), arg));
            }
            
            stream.write_all(payload.as_bytes()).await
                .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
            
            let mut buf = vec![0; 8192];
            let n = stream.read(&mut buf).await
                .map_err(|e| Error::new(Status::GenericFailure, e.to_string()))?;
            
            if n == 0 {
                return Err(Error::new(Status::GenericFailure, "Connection closed by server"));
            }
            
            let response = String::from_utf8_lossy(&buf[..n]).to_string();
            // تمیز کردن پیشوندهای پروتکل برای راحتی برنامه‌نویس‌های JS
            let display = response.trim()
                .strip_prefix('+').unwrap_or_else(|| {
                    response.trim().strip_prefix('-').unwrap_or(response.trim())
                });
                
            Ok(display.to_string())
        } else {
            Err(Error::new(Status::GenericFailure, "Client is not connected!"))
        }
    }
}