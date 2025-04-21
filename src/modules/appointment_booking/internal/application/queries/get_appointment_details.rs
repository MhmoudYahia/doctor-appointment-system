use async_trait::async_trait;
use uuid::Uuid;

use crate::modules::appointment_booking::internal::domain::contracts::AppointmentRepository;
use crate::modules::appointment_booking::internal::domain::models::appointment::Appointment;

#[async_trait]
pub trait GetAppointmentDetailsQuery {
    async fn execute(&self, appointment_id: Uuid) -> Result<Option<Appointment>, String>;
}

pub struct GetAppointmentDetailsQueryHandler<A: AppointmentRepository> {
    appointment_repository: A,
}

impl<A: AppointmentRepository> GetAppointmentDetailsQueryHandler<A> {
    pub fn new(appointment_repository: A) -> Self {
        Self {
            appointment_repository,
        }
    }
}

#[async_trait]
impl<A: AppointmentRepository + Sync + Send> GetAppointmentDetailsQuery
    for GetAppointmentDetailsQueryHandler<A>
{
    async fn execute(&self, appointment_id: Uuid) -> Result<Option<Appointment>, String> {
        self.appointment_repository.find_by_id(appointment_id).await
    }
}
