use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct Appointment {
    pub id: Uuid,
    pub slot_id: Uuid,
    pub patient_id: Uuid,
    pub patient_name: String,
    pub reserved_at: DateTime<Utc>,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub status: AppointmentStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AppointmentStatus {
    Reserved,
    Cancelled,
    Completed,
}

impl Appointment {
    pub fn new(slot_id: Uuid, patient_id: Uuid, patient_name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            slot_id,
            patient_id,
            patient_name,
            reserved_at: Utc::now(),
            cancelled_at: None,
            status: AppointmentStatus::Reserved,
        }
    }

    pub fn mark_as_completed(&mut self) -> Result<(), String> {
        if self.status == AppointmentStatus::Cancelled {
            return Err("Cannot complete a cancelled appointment".to_string());
        }
        self.status = AppointmentStatus::Completed;
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), String> {
        if self.status == AppointmentStatus::Completed {
            return Err("Cannot cancel a completed appointment".to_string());
        }
        self.status = AppointmentStatus::Cancelled;
        Ok(())
    }
}
