use async_trait::async_trait;

use crate::modules::doctor_appointment_management::internal::core::{
    contracts::NotificationService, models::Appointment,
};
#[derive(Clone)]
pub struct LoggingNotificationService;

#[async_trait]
impl NotificationService for LoggingNotificationService {
    async fn notify_appointment_status_changed(
        &self,
        appointment: &Appointment,
        doctor_name: &str,
    ) -> Result<(), String> {
        // In a real app, this would send an email, SMS, or push notification
        println!(
            "Appointment status changed: ID={}, Patient={}, Doctor={}, Status={:?}",
            appointment.id, appointment.patient_name, doctor_name, appointment.status
        );
        Ok(())
    }
}
