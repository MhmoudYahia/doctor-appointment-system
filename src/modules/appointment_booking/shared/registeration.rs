use actix_web::Scope;
use sqlx::PgPool;

use crate::modules::appointment_booking::internal::{
    api,
    application::{
        commands::book_appointment::BookAppointmentService,
        queries::{
            get_appointment_details::GetAppointmentDetailsQueryHandler,
            get_available_slots::GetAvailableSlotsQueryHandler,
        },
    },
    infrastructure::repos::{
        postgres_appointment_repo::PostgresAppointmentRepository,
        postgres_slot_repo::PostgresSlotRepository,
    },
};

pub fn register(db_pool: PgPool) -> Scope {
    // Create repositories
    let appointment_repository = PostgresAppointmentRepository::new(db_pool.clone());
    let slot_repository = PostgresSlotRepository::new(db_pool);

    // Create application services
    let book_appointment_service =
        BookAppointmentService::new(appointment_repository.clone(), slot_repository.clone());

    let get_available_slots_query = GetAvailableSlotsQueryHandler::new(slot_repository.clone());
    let get_appointment_details_query =
        GetAppointmentDetailsQueryHandler::new(appointment_repository);

    // Configure routes
    api::configure_routes(
        book_appointment_service,
        get_available_slots_query,
        get_appointment_details_query,
    )
}
