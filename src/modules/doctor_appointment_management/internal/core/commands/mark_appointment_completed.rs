use async_trait::async_trait;
use uuid::Uuid;

use crate::modules::doctor_appointment_management::internal::core::contracts::{
    AppointmentRepository, NotificationService,
};

pub struct MarkAppointmentCompletedCommand {
    pub appointment_id: Uuid,
    pub doctor_name: String,
}

#[async_trait]
pub trait MarkAppointmentCompletedHandler {
    async fn handle(&self, command: MarkAppointmentCompletedCommand) -> Result<(), String>;
}

pub struct MarkAppointmentCompletedService<R, N>
where
    R: AppointmentRepository,
    N: NotificationService,
{
    appointment_repository: R,
    notification_service: N,
}

impl<R, N> MarkAppointmentCompletedService<R, N>
where
    R: AppointmentRepository,
    N: NotificationService,
{
    pub fn new(appointment_repository: R, notification_service: N) -> Self {
        Self {
            appointment_repository,
            notification_service,
        }
    }
}

#[async_trait]
impl<R, N> MarkAppointmentCompletedHandler for MarkAppointmentCompletedService<R, N>
where
    R: AppointmentRepository + Send + Sync,
    N: NotificationService + Send + Sync,
{
    async fn handle(&self, command: MarkAppointmentCompletedCommand) -> Result<(), String> {
        // Find appointment
        let mut appointment = match self
            .appointment_repository
            .find_by_id(command.appointment_id)
            .await?
        {
            Some(appointment) => appointment,
            None => return Err("Appointment not found".to_string()),
        };

        // Mark as completed
        appointment.mark_as_completed()?;

        // Update in repository
        self.appointment_repository.update(&appointment).await?;

        // Send notification
        self.notification_service
            .notify_appointment_status_changed(&appointment, &command.doctor_name)
            .await?;

        Ok(())
    }
}
