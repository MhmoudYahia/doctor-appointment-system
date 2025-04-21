use async_trait::async_trait;
use uuid::Uuid;

use crate::modules::appointment_booking::internal::domain::models::Slot;

#[async_trait]
pub trait SlotRepository {
    async fn save(&self, slot: Slot) -> Result<Slot, String>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Slot>, String>;
    async fn find_available_slots(&self) -> Result<Vec<Slot>, String>;
    async fn find_by_doctor_id(&self, doctor_id: Uuid) -> Result<Vec<Slot>, String>;
    async fn update(&self, slot: Slot) -> Result<Slot, String>;
}
