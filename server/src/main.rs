pub mod gc;
pub mod autoscaler;
use std::env;
use std::sync::Arc;
use storage::DbState;
use net::listener::start_server;
use crate::gc::start_gc;
use crate::autoscaler::start_autoscaler;
use protocol::parser; 
use exec::{context::Context, dispatcher}; 

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let port = if args.len() > 1 { &args[1] } else { "6379" };
    let address = format!("127.0.0.1:{}", port);

    println!("=========================================");
    println!("⚡ Flash Cache Node Starting on {}...", address);
    
    let state = DbState::new(address.clone());
    state.load_from_disk(); // لود کردن اسنپ‌شات

    // بازگردانی ۱۰۰ درصدی دیتا از روی AOF 
    println!("🔄 Replaying AOF for Data Restoration...");
    let aof_data = state.aof.read_all();
    let mut offset = 0;
    let mut replay_ctx = Context::new();
    replay_ctx.login("root".to_string()); // با روت وارد می‌شیم تا محدودیت نداشته باشیم

    let mut replay_count = 0;
    while offset < aof_data.len() {
        if let Ok((cmd, pos)) = parser::parse(&aof_data[offset..]) {
            let _ = dispatcher::execute(cmd, &state, &mut replay_ctx);
            offset += pos;
            replay_count += 1;
        } else { break; }
    }
    println!("✅ AOF Replay completed: {} commands restored.", replay_count);
    println!("=========================================");

    let shared_state = Arc::new(state);
    tokio::spawn(start_gc(shared_state.clone()));
    tokio::spawn(start_autoscaler(shared_state.clone()));

    start_server(&address, shared_state).await?;
    Ok(())
}