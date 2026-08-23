use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::time::Instant;

// تنظیمات فشار سنگین
const CONCURRENCY: usize = 50; // ۵۰ کانکشن همزمان
const REQ_PER_CONN: usize = 2000; // هر کانکشن ۲۰۰۰ درخواست SET و ۲۰۰۰ درخواست GET

#[tokio::main]
async fn main() {
    println!("🚀 Starting Flash Cache Stress Test...");
    println!("🔗 Concurrent Connections: {}", CONCURRENCY);
    println!("📦 Total Requests: {}", CONCURRENCY * REQ_PER_CONN * 2);
    
    let start = Instant::now();
    let mut tasks = vec![];

    for i in 0..CONCURRENCY {
        tasks.push(tokio::spawn(async move {
            // اتصال به سرور
            let mut stream = match TcpStream::connect("127.0.0.1:6379").await {
                Ok(s) => s,
                Err(_) => return, // اگر وصل نشد بیخیال شو
            };
            let mut buf = vec![0; 1024];

            // لاگین با روت (برای عبور از سد ACL)
            let _ = stream.write_all(b"*2\r\n$4\r\nAUTH\r\n$4\r\nroot\r\n").await;
            let _ = stream.read(&mut buf).await;

            // شلیک درخواست‌ها
            for j in 0..REQ_PER_CONN {
                let key = format!("bench_key_{}_{}", i, j);
                
                // درخواست SET
                let set_cmd = format!("*3\r\n$3\r\nSET\r\n${}\r\n{}\r\n$5\r\nvalue\r\n", key.len(), key);
                let _ = stream.write_all(set_cmd.as_bytes()).await;
                let _ = stream.read(&mut buf).await;

                // درخواست GET
                let get_cmd = format!("*2\r\n$3\r\nGET\r\n${}\r\n{}\r\n", key.len(), key);
                let _ = stream.write_all(get_cmd.as_bytes()).await;
                let _ = stream.read(&mut buf).await;
            }
        }));
    }

    // منتظر موندن تا تمام کانکشن‌ها کارشون تموم بشه
    for t in tasks {
        let _ = t.await;
    }

    // محاسبه نتیجه
    let elapsed = start.elapsed().as_secs_f64();
    let total_reqs = CONCURRENCY * REQ_PER_CONN * 2;
    let qps = (total_reqs as f64) / elapsed;

    println!("=========================================");
    println!("✅ Benchmark finished in {:.2} seconds.", elapsed);
    println!("🔥 Performance: {:.2} QPS (Requests per second)", qps);
    println!("=========================================");
}