pub mod controllers;
pub mod models;
pub mod repositories;
pub mod services;
pub mod shared;

// Re-export for public API
pub use controllers::DoctorAvailabilityController;
pub use models::Slot;
pub use repositories::{SlotRepository};
pub use services::DoctorAvailabilityService;