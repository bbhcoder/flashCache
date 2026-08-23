use std::collections::BTreeMap;

pub fn stable_hash(key: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in key.bytes() { hash ^= byte as u64; hash = hash.wrapping_mul(0x100000001b3); }
    hash
}

pub struct Cluster {
    pub me: String,
    ring: BTreeMap<u64, String>,
    pub active_nodes: Vec<String>,
}

impl Cluster {
    pub fn new(me: String) -> Self {
        let mut c = Self { me: me.clone(), ring: BTreeMap::new(), active_nodes: vec![] };
        c.add_node("127.0.0.1:6379"); c.add_node("127.0.0.1:6380"); c.add_node("127.0.0.1:6381");
        c
    }
    pub fn add_node(&mut self, addr: &str) {
        if !self.active_nodes.contains(&addr.to_string()) {
            self.active_nodes.push(addr.to_string());
            for i in 0..3 { self.ring.insert(stable_hash(&format!("{}#{}", addr, i)), addr.to_string()); }
            println!("🟢 Cluster: Node {} added to Hash Ring.", addr);
        }
    }
    pub fn remove_node(&mut self, addr: &str) {
        if self.active_nodes.contains(&addr.to_string()) {
            self.active_nodes.retain(|x| x != addr);
            for i in 0..3 { self.ring.remove(&stable_hash(&format!("{}#{}", addr, i))); }
            println!("🔴 Cluster: Node {} removed from Hash Ring.", addr);
        }
    }
    pub fn get_route(&self, routing_key: &str) -> (String, String) {
        if self.ring.is_empty() { return (self.me.clone(), self.me.clone()); }
        let h = stable_hash(routing_key);
        let primary = if let Some((_, addr)) = self.ring.range(h..).next() { addr.clone() } 
                      else { self.ring.iter().next().unwrap().1.clone() };
        
        let mut replica = primary.clone();
        for (_, addr) in self.ring.iter().cycle() { 
            if *addr != primary { replica = addr.clone(); break; }
        }
        (primary, replica)
    }
}