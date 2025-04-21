use async_trait::async_trait;
use uuid::Uuid;

use crate::modules::appointment_booking::internal::domain::contracts::{
    AppointmentRepository, SlotRepository,
};
use crate::modules::appointment_booking::internal::domain::models::Appointment;

pub struct BookAppointmentCommand {
    pub slot_id: Uuid,
    pub patient_id: Uuid,
    pub patient_name: String,
}

#[async_trait]
pub trait BookAppointmentHandler {
    async fn handle(&self, command: BookAppointmentCommand) -> Result<Appointment, String>;
}

pub struct BookAppointmentService<A: AppointmentRepository, S: SlotRepository> {
    appointment_repository: A,
    slot_repository: S,
}

impl<A: AppointmentRepository, S: SlotRepository> BookAppointmentService<A, S> {
    pub fn new(appointment_repository: A, slot_repository: S) -> Self {
        Self {
            appointment_repository,
            slot_repository,
        }
    }
}

#[async_trait]
impl<A: AppointmentRepository + Sync + Send, S: SlotRepository + Sync + Send> BookAppointmentHandler
    for BookAppointmentService<A, S>
{
    async fn handle(&self, command: BookAppointmentCommand) -> Result<Appointment, String> {
        // Check if the slot exists and is not reserved
        let mut slot = match self.slot_repository.find_by_id(command.slot_id).await? {
            Some(slot) => slot,
            None => return Err("Slot not found".to_string()),
        };

        if slot.is_reserved {
            return Err("Slot is already reserved".to_string());
        }

        // Check if patient already has an appointment at the same time
        let patient_appointments = self
            .appointment_repository
            .find_by_patient_id(command.patient_id)
            .await?;
        for appointment in patient_appointments {
            let appointment_slot = self
                .slot_repository
                .find_by_id(appointment.slot_id)
                .await?
                .ok_or_else(|| "Referenced slot not found".to_string())?;

            if appointment_slot.time == slot.time {
                return Err("Patient already has an appointment at this time".to_string());
            }
        }

        // Create an appointment
        let appointment =
            Appointment::new(command.slot_id, command.patient_id, command.patient_name);

        // Reserve the slot
        slot.reserve()?;
        self.slot_repository.update(slot).await?;

        // Save the appointment
        let saved_appointment = self.appointment_repository.save(appointment).await?;

        Ok(saved_appointment)
    }
}
