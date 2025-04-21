use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AppointmentStatus {
    Scheduled,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Appointment {
    pub id: Uuid,
    pub slot_id: Uuid,
    pub patient_id: Uuid,
    pub patient_name: String,
    pub reserved_at: DateTime<Utc>,
    pub status: AppointmentStatus,
}

impl Appointment {
    pub fn mark_as_completed(&mut self) -> Result<(), String> {
        match self.status {
            AppointmentStatus::Scheduled => {
                self.status = AppointmentStatus::Completed;
                Ok(())
            }
            AppointmentStatus::Cancelled => {
                Err("Cannot complete a cancelled appointment".to_string())
            }
            AppointmentStatus::Completed => Err("Appointment already completed".to_string()),
        }
    }

    pub fn cancel(&mut self) -> Result<(), String> {
        match self.status {
            AppointmentStatus::Scheduled => {
                self.status = AppointmentStatus::Cancelled;
                Ok(())
            }
            AppointmentStatus::Completed => {
                Err("Cannot cancel a completed appointment".to_string())
            }
            AppointmentStatus::Cancelled => Err("Appointment already cancelled".to_string()),
        }
    }

    pub fn is_upcoming(&self, now: DateTime<Utc>) -> bool {
        // In a real implementation, you would compare with the slot time
        // For now, we'll just check if the reservation time is in the future
        self.reserved_at > now && self.status == AppointmentStatus::Scheduled
    }
}
