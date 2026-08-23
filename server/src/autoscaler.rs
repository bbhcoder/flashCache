use std::sync::Arc;
use std::time::Duration;
use storage::DbState;
use tokio::time;
use std::sync::atomic::Ordering;

// برای تست دستی، آستانه‌ها رو خیلی پایین در نظر گرفتیم
const SCALE_UP_THRESHOLD: usize = 5; 
const SCALE_DOWN_THRESHOLD: usize = 1;

pub async fn start_autoscaler(state: Arc<DbState>) {
    let mut interval = time::interval(Duration::from_secs(1));
    println!("📈 Auto-Scaler is monitoring QPS...");
    
    let mut next_node_port = 6382;

    loop {
        interval.tick().await;
        let qps = state.reset_req();
        
        let _up_threshold = state.scale_up_threshold.load(Ordering::Relaxed);
        let _down_threshold = state.scale_down_threshold.load(Ordering::Relaxed);

        if qps >= SCALE_UP_THRESHOLD {
            let new_node = format!("127.0.0.1:{}", next_node_port);
            println!("⚠️ HIGH LOAD DETECTED ({} req/sec) -> Scaling UP: {}", qps, new_node);
            state.cluster.write().unwrap().add_node(&new_node);
            next_node_port += 1;
        } else if qps <= SCALE_DOWN_THRESHOLD && next_node_port > 6382 {
            let last_node = format!("127.0.0.1:{}", next_node_port - 1);
            println!("📉 LOW LOAD ({} req/sec) -> Scaling DOWN: {}", qps, last_node);
            state.cluster.write().unwrap().remove_node(&last_node);
            next_node_port -= 1;
        }
    }
}