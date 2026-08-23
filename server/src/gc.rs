use std::sync::Arc;
use std::time::Duration;
use storage::DbState;
use tokio::time;

/// رفتگر پس‌زمینه (Active Garbage Collector)
pub async fn start_gc(state: Arc<DbState>) {
    let mut interval = time::interval(Duration::from_secs(1));
    
    println!("🧹 Background Garbage Collector started!");

    loop {
        interval.tick().await;
        
        for i in 0..state.get_shard_count() {
            state.clean_shard(i);
            // وقفه یک میلی‌ثانیه‌ای برای نفس کشیدن سرور
            time::sleep(Duration::from_millis(1)).await;
        }
    }
}