use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;


#[derive(Debug, Serialize, Deserialize)]
pub struct AppointmentResponse {
    pub id: Uuid,
    pub slot_id: Uuid,
    pub patient_id: Uuid,
    pub patient_name: String,
    pub reserved_at: DateTime<Utc>,
    pub status: String,
}
