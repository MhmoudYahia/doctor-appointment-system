use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::doctor_appointment_management::internal::core::models::Appointment;

#[async_trait]
pub trait AppointmentRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Appointment>, String>;
    async fn find_upcoming_by_doctor_id(
        &self,
        doctor_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<Appointment>, String>;
    async fn update(&self, appointment: &Appointment) -> Result<(), String>;
}
