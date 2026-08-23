use std::fs::File;
use std::io::{Read, Write};
use crate::DbState;
use bincode::config;

const DUMP_FILE: &str = "dump.fdb";

impl DbState {
    pub fn save_to_disk(&self) -> Result<(), String> {
        let mut shards_snapshot = Vec::with_capacity(self.get_shard_count());
        for i in 0..self.get_shard_count() {
            if let Some(shard) = self.get_shard_clone(i) {
                shards_snapshot.push(shard);
            }
        }
        let config = config::standard();
        let encoded: Vec<u8> = bincode::serde::encode_to_vec(&shards_snapshot, config)
            .map_err(|e| format!("Serialization failed: {}", e))?;
        
        let mut file = File::create(DUMP_FILE).map_err(|e| format!("Could not create: {}", e))?;
        file.write_all(&encoded).map_err(|e| format!("Could not write: {}", e))?;
        println!("  Snapshot saved successfully ({} bytes)", encoded.len());
        Ok(())
    }

    pub fn load_from_disk(&self) {
        if let Ok(mut file) = File::open(DUMP_FILE) {
            let mut buffer = Vec::new();
            if file.read_to_end(&mut buffer).is_ok() {
                let config = config::standard();
                if let Ok((shards_data, _)) = bincode::serde::decode_from_slice::<Vec<crate::shard::Shard>, _>(&buffer, config) {
                    for (i, mut shard_data) in shards_data.into_iter().enumerate() {
                        shard_data.rebuild_index(); // <--- بازسازی ایندکس TTL
                        self.replace_shard(i, shard_data);
                    }
                    println!("  Snapshot loaded successfully from {}", DUMP_FILE);
                } else {
                    println!("  Failed to decode snapshot file.");
                }
            }
        }
    }
}