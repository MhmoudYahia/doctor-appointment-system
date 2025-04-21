use actix_web::Scope;
use sqlx::PgPool;

use crate::modules::doctor_appointment_management::internal::{
    core::{
        commands::{CancelAppointmentService, MarkAppointmentCompletedService},
        queries::GetUpcomingAppointmentsService,
    },
    shell::{
        api::configure_routes, repos::postgres_appointment_repo::PostgresAppointmentRepository,
        services::notification_service::LoggingNotificationService,
    },
};

pub fn register(db_pool: PgPool) -> Scope {
    // Create adapters
    let appointment_repository = PostgresAppointmentRepository::new(db_pool);
    let notification_service = LoggingNotificationService;

    // Create services
    let mark_completed_service = MarkAppointmentCompletedService::new(
        appointment_repository.clone(),
        notification_service.clone(),
    );

    let cancel_service =
        CancelAppointmentService::new(appointment_repository.clone(), notification_service);

    let get_upcoming_service = GetUpcomingAppointmentsService::new(appointment_repository);

    // Configure routes
    configure_routes(mark_completed_service, cancel_service, get_upcoming_service)
}
