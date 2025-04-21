use crate::modules::doctor_appointment_management::internal::core::models::Appointment;
use async_trait::async_trait;

#[async_trait]
pub trait NotificationService {
    async fn notify_appointment_status_changed(
        &self,
        appointment: &Appointment,
        doctor_name: &str,
    ) -> Result<(), String>;
}
