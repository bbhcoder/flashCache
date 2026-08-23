use std::time::Instant;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FlashData {
    String(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlashValue {
    pub data: FlashData,
    #[serde(with = "instant_serde")]
    pub expires_at: Option<Instant>,
}

mod instant_serde {
    use std::time::{Instant, Duration}; // <--- SystemTime از اینجا حذف شد
    use serde::{Deserialize, Serialize, Serializer, Deserializer};

    pub fn serialize<S>(instant: &Option<Instant>, serializer: S) -> Result<S::Ok, S::Error>
    where S: Serializer, {
        let duration = instant.map(|i| {
            let now = Instant::now();
            if i > now { i.duration_since(now) } else { Duration::ZERO }
        });
        duration.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Instant>, D::Error>
    where D: Deserializer<'de>, {
        let duration: Option<Duration> = Option::deserialize(deserializer)?;
        Ok(duration.map(|d| Instant::now() + d))
    }
}

impl FlashValue {
    pub fn new_string(val: String, ttl_ms: Option<u64>) -> Self {
        let expires_at = ttl_ms.map(|ms| Instant::now() + std::time::Duration::from_millis(ms));
        Self { data: FlashData::String(val), expires_at }
    }
    
    pub fn is_expired(&self) -> bool {
        self.expires_at.map(|exp| Instant::now() >= exp).unwrap_or(false)
    }
}