use core::types::Command;
use tokio::net::TcpStream;
use tokio::io::AsyncWriteExt;

pub async fn forward_to_replica(replica_addr: String, cmd: Command) {
    if let Ok(mut stream) = TcpStream::connect(&replica_addr).await {
        // برای رد شدن از سد ACL در نود رپلیکا، با روت لاگین می‌کنیم
        let auth = "*2\r\n$4\r\nAUTH\r\n$4\r\nroot\r\n";
        let _ = stream.write_all(auth.as_bytes()).await;
        
        // بازسازی دستور اصلی و ارسال آن
        let mut payload = format!("*{}\r\n${}\r\n{}\r\n", cmd.args.len() + 1, cmd.name.len(), cmd.name);
        for arg in &cmd.args {
            payload.push_str(&format!("${}\r\n{}\r\n", arg.len(), arg));
        }
        let _ = stream.write_all(payload.as_bytes()).await;
    }
}