use std::collections::{HashMap, HashSet, BTreeSet};
use std::time::Instant;
use crate::value::{FlashValue, FlashData};
use serde::{Serialize, Deserialize};

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Shard {
    pub data: HashMap<String, FlashValue>,
    pub groups: HashMap<String, HashSet<String>>,
    #[serde(skip)]
    pub ttl_index: BTreeSet<(Instant, String)>,
}

impl Shard {
    pub fn new() -> Self {
        Self { data: HashMap::new(), groups: HashMap::new(), ttl_index: BTreeSet::new() }
    }
    pub fn rebuild_index(&mut self) {
        self.ttl_index.clear();
        for (k, v) in &self.data {
            if let Some(exp) = v.expires_at { self.ttl_index.insert((exp, k.clone())); }
        }
    }
    pub fn set(&mut self, key: String, value: String, ttl_ms: Option<u64>, group: Option<String>) {
        if let Some(old) = self.data.get(&key) {
            if let Some(exp) = old.expires_at { self.ttl_index.remove(&(exp, key.clone())); }
        }
        let flash_val = FlashValue::new_string(value, ttl_ms);
        if let Some(exp) = flash_val.expires_at { self.ttl_index.insert((exp, key.clone())); }
        self.data.insert(key.clone(), flash_val);
        if let Some(grp) = group {
            self.groups.entry(grp).or_insert_with(HashSet::new).insert(key);
        }
    }
    pub fn get(&mut self, key: &str) -> Option<String> {
        let is_expired = self.data.get(key).map(|v| v.is_expired()).unwrap_or(true);
        if is_expired {
            self.remove_key(key);
            return None;
        }
        if let Some(val) = self.data.get(key) {
            let FlashData::String(s) = &val.data; // اینطوری وارنینگ رفع میشه!
            return Some(s.clone());
        }
        None
    }
    pub fn remove_key(&mut self, key: &str) -> bool {
        if let Some(val) = self.data.remove(key) {
            if let Some(exp) = val.expires_at { self.ttl_index.remove(&(exp, key.to_string())); }
            true
        } else { false }
    }
    pub fn remove_expired(&mut self) {
        let now = Instant::now();
        let mut to_remove = Vec::new();
        for &(exp, ref key) in self.ttl_index.iter() {
            if exp <= now { to_remove.push((exp, key.clone())); } else { break; }
        }
        for (exp, key) in to_remove {
            self.ttl_index.remove(&(exp, key.clone()));
            self.data.remove(&key);
        }
    }
    pub fn get_group_keys(&self, group: &str) -> Vec<String> {
        self.groups.get(group).map(|keys| keys.iter().cloned().collect()).unwrap_or_default()
    }
    pub fn delete_group(&mut self, group: &str) -> usize {
        if let Some(keys) = self.groups.remove(group) {
            keys.iter().filter(|k| self.remove_key(k)).count()
        } else { 0 }
    }
}