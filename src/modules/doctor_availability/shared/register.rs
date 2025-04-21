use actix_web::Scope;
use sqlx::PgPool;
use std::sync::Arc;

use crate::modules::doctor_availability::{
    controllers::DoctorAvailabilityController,
    repositories::PostgresSlotRepository,
    services::DoctorAvailabilityService,
};

pub fn register(db_pool: PgPool) -> Scope {
    // Create repository
    let slot_repository = Arc::new(PostgresSlotRepository::new(db_pool));
    
    // Create service
    let doctor_availability_service = Arc::new(DoctorAvailabilityService::new(slot_repository));
    
    // Return the scope with configuration
    Scope::new("doctor-availability").configure(move |cfg| {
        // Configure routes directly in the closure
        DoctorAvailabilityController::configure(cfg, doctor_availability_service);
    })
}