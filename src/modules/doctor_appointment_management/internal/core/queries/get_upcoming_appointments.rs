use async_trait::async_trait;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::doctor_appointment_management::internal::core::{
    contracts::AppointmentRepository,
    models::{Appointment, AppointmentStatus},
};

#[derive(Debug, Serialize, Deserialize)]
pub struct AppointmentDto {
    pub id: Uuid,
    pub patient_name: String,
    pub reserved_at: String,
    pub status: String,
}

pub struct GetUpcomingAppointmentsQuery {
    pub doctor_id: Uuid,
}

#[async_trait]
pub trait GetUpcomingAppointmentsHandler {
    async fn handle(
        &self,
        query: GetUpcomingAppointmentsQuery,
    ) -> Result<Vec<AppointmentDto>, String>;
}

pub struct GetUpcomingAppointmentsService<R>
where
    R: AppointmentRepository,
{
    appointment_repository: R,
}

impl<R> GetUpcomingAppointmentsService<R>
where
    R: AppointmentRepository,
{
    pub fn new(appointment_repository: R) -> Self {
        Self {
            appointment_repository,
        }
    }
}

#[async_trait]
impl<R> GetUpcomingAppointmentsHandler for GetUpcomingAppointmentsService<R>
where
    R: AppointmentRepository + Send + Sync,
{
    async fn handle(
        &self,
        query: GetUpcomingAppointmentsQuery,
    ) -> Result<Vec<AppointmentDto>, String> {
        let now = Utc::now();
        let appointments = self
            .appointment_repository
            .find_upcoming_by_doctor_id(query.doctor_id, now)
            .await?;

        let dtos = appointments
            .into_iter()
            .map(|app| AppointmentDto {
                id: app.id,
                patient_name: app.patient_name,
                reserved_at: app.reserved_at.to_string(),
                status: format!("{:?}", app.status),
            })
            .collect();

        Ok(dtos)
    }
}
