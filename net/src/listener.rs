use std::sync::Arc;
use tokio::net::TcpListener;
use storage::DbState;
use crate::worker::handle_connection;

/// راه‌اندازی سرور TCP و گوش دادن به پورت
pub async fn start_server(addr: &str, state: Arc<DbState>) -> std::io::Result<()> {
    // بایند کردن سرور به آدرس و پورت مشخص
    let listener = TcpListener::bind(addr).await?;
    println!("🚀 Flash Cache is running on {}...", addr);

    loop {
        // منتظر می‌مونیم تا یک کلاینت جدید وصل بشه
        let (stream, socket_addr) = listener.accept().await?;
        println!("🟢 New connection from {}", socket_addr);
        
        // یک کپی از Arc می‌گیریم تا بتونیم رفرنس دیتابیس رو به Task جدید بدیم
        let state_clone = state.clone();
        
        // اسپان کردن یک Task مستقل در توکیو (جادوی اصلی اینجاست!)
        tokio::spawn(async move {
            handle_connection(stream, state_clone).await;
            println!("🔴 Connection closed: {}", socket_addr);
        });
    }
}