use async_trait::async_trait;

use crate::modules::appointment_booking::internal::domain::contracts::SlotRepository;
use crate::modules::appointment_booking::internal::domain::models::slot::Slot;

#[async_trait]
pub trait GetAvailableSlotsQuery {
    async fn execute(&self) -> Result<Vec<Slot>, String>;
}

pub struct GetAvailableSlotsQueryHandler<S: SlotRepository> {
    slot_repository: S,
}

impl<S: SlotRepository> GetAvailableSlotsQueryHandler<S> {
    pub fn new(slot_repository: S) -> Self {
        Self { slot_repository }
    }
}

#[async_trait]
impl<S: SlotRepository + Sync + Send> GetAvailableSlotsQuery for GetAvailableSlotsQueryHandler<S> {
    async fn execute(&self) -> Result<Vec<Slot>, String> {
        self.slot_repository.find_available_slots().await
    }
}
