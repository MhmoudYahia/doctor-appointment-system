use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Slot {
    pub id: Uuid,
    pub doctor_id: Uuid,
    pub time: DateTime<Utc>,
    pub is_reserved: bool,
    pub cost: f64,
}

impl Slot {
    pub fn new(doctor_id: Uuid, time: DateTime<Utc>, cost: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            doctor_id,
            time,
            is_reserved: false,
            cost,
        }
    }

    pub fn reserve(&mut self) -> Result<(), String> {
        if self.is_reserved {
            return Err("Slot is already reserved".to_string());
        }
        self.is_reserved = true;
        Ok(())
    }

    pub fn release(&mut self) -> Result<(), String> {
        if !self.is_reserved {
            return Err("Slot is not reserved".to_string());
        }
        self.is_reserved = false;
        Ok(())
    }
}
