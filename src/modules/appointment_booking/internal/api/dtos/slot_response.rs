use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct SlotResponse {
    pub id: Uuid,
    pub doctor_id: Uuid,
    pub time: DateTime<Utc>,
    pub is_reserved: bool,
    pub cost: f64,
}
