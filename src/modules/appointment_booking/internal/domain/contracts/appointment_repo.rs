use async_trait::async_trait;
use uuid::Uuid;

use crate::modules::appointment_booking::internal::domain::models::Appointment;

#[async_trait]
pub trait AppointmentRepository {
    async fn save(&self, appointment: Appointment) -> Result<Appointment, String>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Appointment>, String>;
    async fn find_by_slot_id(&self, slot_id: Uuid) -> Result<Option<Appointment>, String>;
    async fn find_by_patient_id(&self, patient_id: Uuid) -> Result<Vec<Appointment>, String>;
    async fn delete(&self, id: Uuid) -> Result<(), String>;
}
