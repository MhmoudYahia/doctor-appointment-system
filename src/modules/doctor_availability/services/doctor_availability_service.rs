use crate::modules::doctor_availability::models::Slot;
use crate::modules::doctor_availability::repositories::SlotRepository;
use std::sync::Arc;
use uuid::Uuid;
use chrono::Local;

pub struct DoctorAvailabilityService {
    slot_repository: Arc<dyn SlotRepository>,
}

impl DoctorAvailabilityService {
    pub fn new(slot_repository: Arc<dyn SlotRepository>) -> Self {
        DoctorAvailabilityService { slot_repository }
    }

    pub async fn list_slots(&self) -> Result<Vec<Slot>, String> {
        self.slot_repository.list_slots().await
    }

    pub async fn add_slot(&self, slot: Slot) -> Result<Slot, String> {
        // Validation logic
        if slot.time < Local::now().naive_local() {
            return Err("Cannot add slots in the past".to_string());
        }
        
        self.slot_repository.add_slot(slot).await
    }

    pub async fn get_slot_by_id(&self, id: Uuid) -> Result<Option<Slot>, String> {
        self.slot_repository.get_slot_by_id(id).await
    }

    pub async fn update_slot(&self, slot: Slot) -> Result<Slot, String> {
        self.slot_repository.update_slot(slot).await
    }
}