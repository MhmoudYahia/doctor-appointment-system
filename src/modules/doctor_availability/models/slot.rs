use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Slot {
    pub id: Uuid,
    pub time: NaiveDateTime,
    pub doctor_id: Uuid,
    pub is_reserved: bool,
    pub cost: f64,
}