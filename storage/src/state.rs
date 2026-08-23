use std::sync::RwLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use crate::shard::Shard;
use crate::acl::AclManager;
use crate::cluster::{Cluster, stable_hash};
use crate::aof::Aof;

const NUM_SHARDS: usize = 16;

pub struct DbState {
    shards: Vec<RwLock<Shard>>,
    pub acl: RwLock<AclManager>,
    pub cluster: RwLock<Cluster>,
    pub req_counter: AtomicUsize,
    pub scale_up_threshold: AtomicUsize,
    pub scale_down_threshold: AtomicUsize,
    pub aof: Aof,
}



impl DbState {
    pub fn new(me: String) -> Self {
        let mut shards = Vec::with_capacity(NUM_SHARDS);
        let port = me.split(':').last().unwrap_or("6379");
        let aof_path = format!("appendonly_{}.aof", port);
        for _ in 0..NUM_SHARDS { shards.push(RwLock::new(Shard::new())); }
        Self { 
            shards, 
            acl: RwLock::new(AclManager::new()),
            cluster: RwLock::new(Cluster::new(me)),
            req_counter: AtomicUsize::new(0),
            scale_up_threshold: AtomicUsize::new(5000),
            scale_down_threshold: AtomicUsize::new(1000),
            aof: Aof::new(&aof_path),
        }
    }

    pub fn inc_req(&self) { self.req_counter.fetch_add(1, Ordering::Relaxed); }
    pub fn reset_req(&self) -> usize { self.req_counter.swap(0, Ordering::Relaxed) }

    pub fn get_shard_index(key: &str) -> usize { (stable_hash(key) as usize) % NUM_SHARDS }
    pub fn get_shard(&self, key: &str) -> &RwLock<Shard> { &self.shards[Self::get_shard_index(key)] }
    pub fn get_shard_count(&self) -> usize { NUM_SHARDS }
    pub fn clean_shard(&self, index: usize) {
        if let Ok(mut shard) = self.shards[index].write() { shard.remove_expired(); }
    }

    pub fn get_group_keys(&self, group: &str) -> Vec<String> {
        self.shards.iter().filter_map(|s| s.read().ok())
            .flat_map(|shard| shard.get_group_keys(group)).collect()
    }

    pub fn delete_group(&self, group: &str) -> usize {
        self.shards.iter().filter_map(|s| s.write().ok())
            .map(|mut shard| shard.delete_group(group)).sum()
    }

    pub fn get_shard_clone(&self, index: usize) -> Option<Shard> {
        self.shards.get(index).and_then(|s| s.read().ok().map(|locked| locked.clone()))
    }

    pub fn replace_shard(&self, index: usize, new_data: Shard) {
        if let Some(shard) = self.shards.get(index) {
            if let Ok(mut lock) = shard.write() { *lock = new_data; }
        }
    }
}

impl Default for DbState {
    fn default() -> Self { Self::new("127.0.0.1:6379".to_string()) }
}